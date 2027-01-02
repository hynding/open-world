//! The player's studio over the world: the pictures they keep, the moments kept of what has
//! just happened, and the film they cut from those.
//!
//! While a moment is seen again it is drawn in place of the world, which waits if it can.

use crate::devices::Shown;
use crate::play::films::album::{Album, MOST_SHOTS};
use crate::play::films::avi::{Avi, MOMENT_BYTES};
use crate::play::films::keeper::{Keeper, Standing};
use crate::play::films::minutes;
use crate::play::films::shot::{Angle, Operator, SHORTEST_SHOT_S, Shot, Sight};
use crate::play::films::take::{Seen, Take};
use crate::play::sound::{FILM_SOUND_HZ, FilmSound, Filmed, FixedSound, SoundScene, WorldSound};
use crate::play::{CameraRoom, digit};
use crate::{ClientContext, Device, KeyMap, Steering};
use ow_geo::Geodetic;
use ow_math::{DVec3, Vec3};
use ow_port_audio::AudioPort;
use ow_port_platform::{InputEvent, Key};
use ow_port_render::{Focus, PictureRequest, TextureData};
use ow_port_telemetry::Severity;
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use ow_session::{PHONE_CAMERA_LINE, PlayerActivity, PlayerStatus, Snapshot};
use ow_sound::Noise;
use std::collections::{HashSet, VecDeque};
use std::sync::Arc;

/// How many pixels the longer side of a picture has that is kept, and of a film's.
const PICTURE_PX: u32 = 960;
/// How many pictures a film has a second.
const PICTURES_A_SECOND: u32 = 24;
/// How many frames of a film may be on their way from the renderer at once.
const ON_THE_WAY: usize = 3;
/// How long the making of a film waits at the beginning of a shot for the place to be there,
/// in seconds, and how many frames at least, in which the interface goes away as well.
const PLACE_WAITED_S: f64 = 20.0;
const FRAMES_WAITED: u32 = 8;
/// How long it waits for a frame that does not come, in seconds.
const FRAME_WAITED_S: f64 = 20.0;
/// How far a key goes back and ahead, in seconds.
const SKIPS_S: f64 = 5.0;
/// The longest one frame moves what is watched on, in seconds.
const LONGEST_FRAME_S: f64 = 0.25;
/// How fast a held key turns the camera, in radians per second, and moves it, in lines of a
/// wheel per second.
const TURN_RAD_S: f64 = 0.9;
const NEARER_LINES_S: f64 = 8.0;
/// How many moments and shots one page of a list has.
const MOMENTS_A_PAGE: usize = 7;
const SHOTS_A_PAGE: usize = 4;
/// The most pixels the longer side of a picture has in the interface, and its distance from
/// the right edge and how far it is over the middle, in logical pixels.
const SHOWN_PX: u32 = 480;
const SHOWN_IN_PX: f32 = 24.0;
/// How long the words about the keys stay while a film is watched, in seconds.
const HINT_S: f64 = 6.0;
const HINT_PX: f32 = 16.0;
const HINT_UP_PX: f32 = 52.0;

/// What the player asks of the viewer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ask {
    /// To take the phone's camera in the hand; the one that looks at them, if so.
    Camera(bool),
}

/// Which list is open, if one is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Shut,
    Main,
    /// A picture, by its place among them.
    Picture(usize),
    /// The moments, from a place on.
    Moments(usize),
    /// Cutting a shot, or changing the one at a place in the film.
    Cutting(Option<usize>),
    /// The film, from a shot on.
    Film(usize),
    /// A shot of it.
    OneShot(usize),
    /// The film is watched.
    Watching,
    /// It is written to a file.
    Making,
}

/// What a line of a list does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Deed {
    Go(Page),
    Camera(bool),
    KeepMoment,
    GivePicture(u32),
    DropPicture(u32),
    OpenMoment(u32),
    BeginHere,
    EndHere,
    Angle,
    Pace,
    Blur,
    Lens,
    PutIn,
    DropMoment(u32),
    ChangeShot(usize),
    Earlier(usize),
    Later(usize),
    TakeOut(usize),
    MakeFile,
    NewFilm,
}

/// A moment that is drawn, and how it is seen.
#[derive(Debug, Clone)]
struct Now {
    seen: Seen,
    shot: Shot,
    /// How long it is after what was drawn before it, in seconds of the moment.
    drawn_s: f64,
    /// Whether a shot begins with it.
    begins: bool,
    /// Whether it is a frame of the film that is written.
    is_due: bool,
    /// What the server said was heard since what was drawn before it.
    noises: Vec<Noise>,
}

/// What is being watched.
#[derive(Debug, Default)]
struct Reel {
    shots: Vec<Shot>,
    nth: usize,
    /// How far into the shot it is, in seconds of the film; for a shot that is being cut, how
    /// far into the moment, in seconds of it.
    into_s: f64,
    stopped: bool,
    /// Whether the last shot has only just been left.
    changed: bool,
    /// Up to when in the moment it was heard, in seconds.
    heard_s: f64,
    operator: Operator,
    /// How long it has been watched, in seconds.
    watched_s: f64,
}

/// A film being written.
#[derive(Debug, Default)]
struct Making {
    film: Option<Avi>,
    asked: VecDeque<PictureRequest>,
    /// How many frames the shot has been waited for, and how long, in seconds.
    waited: (u32, f64),
    /// How long ago the last frame came, in seconds.
    silent_s: f64,
    /// Whether every frame was asked for.
    all_asked: bool,
    /// What is heard in it, where there are tapes to have it on, and whether that was looked
    /// for.
    sound: Option<FilmSound>,
    has_looked: bool,
    /// What is heard with each frame that is on its way.
    heard: VecDeque<Vec<u8>>,
}

/// How what is heard while a moment is seen is heard.
#[derive(Debug, Clone)]
pub(super) struct Listened {
    pub(super) film: Filmed,
    /// Where the camera is, in Earth-centred metres, if it is not with whoever is filmed.
    pub(super) ear: Option<DVec3>,
    /// What whoever is filmed does, if the camera sees with their eyes.
    pub(super) as_doing: Option<PlayerActivity>,
    pub(super) noises: Vec<Noise>,
    /// Whether it does not follow on what was heard before.
    pub(super) begins: bool,
    /// Whether it goes into a file and is not to be heard now.
    pub(super) is_made: bool,
}

/// Whether somebody who does this is in or on something with an engine that they drive.
fn runs(activity: PlayerActivity) -> bool {
    matches!(
        activity,
        PlayerActivity::Driving
            | PlayerActivity::Riding
            | PlayerActivity::Boating
            | PlayerActivity::JetSkiing
            | PlayerActivity::Flying
            | PlayerActivity::Submerged
    )
}

/// A picture as the interface shows it.
struct Held {
    number: u32,
    most_px: u32,
    size_px: (u32, u32),
    rgba: Arc<[u8]>,
}

/// The studio, as the viewer shows it.
#[derive(Default)]
pub(super) struct Studio {
    keeper: Keeper,
    album: Option<Album>,
    page: Page,
    /// The line that has to be chosen once more, for what cannot be undone.
    sure: Option<Deed>,
    reel: Reel,
    making: Making,
    /// The moment that is drawn in this frame, and the one that is in the next.
    now: Option<Now>,
    next: Option<Now>,
    /// Where the camera of the shot is.
    sight: Option<Sight>,
    /// Pictures of the player's own that are on their way, with their words and their names.
    awaited: Vec<(PictureRequest, String, String)>,
    held: Option<Held>,
    keys: HashSet<Key>,
    has_keys: bool,
    ask: Option<Ask>,
}

impl std::fmt::Debug for Studio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Studio").field("page", &self.page).finish()
    }
}

/// A picture's width and height in pixels, and its pixels.
type Fitted = ((u32, u32), Arc<[u8]>);

/// Makes a picture small enough for the interface, each pixel the mean of those it stands for.
fn fit(picture: &TextureData, most_px: u32) -> Option<Fitted> {
    let (wide, high) = (picture.width, picture.height);
    if wide == 0 || high == 0 || picture.pixels.len() != wide as usize * high as usize * 4 {
        return None;
    }
    let of = wide.max(high).div_ceil(most_px.max(1)).max(1);
    let (small_wide, small_high) = ((wide / of).max(1), (high / of).max(1));
    let mut out = Vec::with_capacity(small_wide as usize * small_high as usize * 4);
    for y in 0..small_high {
        for x in 0..small_wide {
            let mut sum = [0_u32; 4];
            let mut count = 0;
            for down in 0..of.min(high - y * of) {
                for right in 0..of.min(wide - x * of) {
                    let at =
                        ((y * of + down) as usize * wide as usize + (x * of + right) as usize) * 4;
                    let pixel = picture.pixels.get(at..at + 4)?;
                    for (sum, part) in sum.iter_mut().zip(pixel) {
                        *sum += u32::from(*part);
                    }
                    count += 1;
                }
            }
            out.extend(sum.map(|sum| (sum / count.max(1)) as u8));
        }
    }
    Some(((small_wide, small_high), out.into()))
}

/// Which keys do what while a shot is cut, for whoever plays with `device`.
fn cutting_hint(device: Device, on: &dyn Fn(Key) -> &'static str) -> String {
    match device {
        Device::Keyboard => format!(
            "{} stops it, {} and {} go back and ahead, {}, {}, {}, {}, {} and {} move the camera",
            on(Key::Space),
            on(Key::Q),
            on(Key::G),
            on(Key::W),
            on(Key::A),
            on(Key::S),
            on(Key::D),
            on(Key::R),
            on(Key::X)
        ),
        Device::Gamepad => "The sticks move the camera".to_owned(),
        Device::Touch => "Drag to move the camera".to_owned(),
    }
}

impl Studio {
    /// Opens it at its first list.
    pub(super) fn open(&mut self) {
        self.page = Page::Main;
        self.sure = None;
    }

    /// Whether it has the keys, in this frame.
    pub(super) fn has_keys(&self) -> bool {
        self.has_keys
    }

    /// Whether a list of it is open, or something is watched.
    pub(super) fn is_up(&self) -> bool {
        self.page != Page::Shut
    }

    /// Whether another moment than the present is drawn.
    pub(super) fn is_showing(&self) -> bool {
        self.now.is_some() || self.next.is_some()
    }

    /// Whether the interface is away: the film is watched or written.
    pub(super) fn is_bare(&self) -> bool {
        self.is_film() && self.now.is_some()
    }

    /// Whether a pointer button is held to turn the camera of a shot.
    pub(super) fn is_looking(&self) -> Option<bool> {
        (self.is_showing() && matches!(self.page, Page::Cutting(_)))
            .then(|| self.reel.operator.is_looking())
    }

    /// What was asked of the viewer, once.
    pub(super) fn take_ask(&mut self) -> Option<Ask> {
        self.ask.take()
    }

    /// Lets go of what was seen, as the player leaves the world. What they keep stays.
    pub(super) fn leave(&mut self) {
        self.keeper.clear();
        self.shut();
    }

    fn shut(&mut self) {
        self.page = Page::Shut;
        self.sure = None;
        self.reel = Reel::default();
        self.making = Making::default();
        self.now = None;
        self.next = None;
        self.sight = None;
        self.held = None;
        self.keys.clear();
    }

    fn album(&mut self) -> &mut Album {
        self.album.get_or_insert_with(Album::default)
    }

    /// How much is seen from top to bottom, in radians, while a shot is.
    pub(super) fn lens_rad(&self) -> Option<f64> {
        Some(self.now.as_ref()?.shot.lens.sees_rad())
    }

    /// What is sharp in what is seen, if not all of it is.
    pub(super) fn focus(&self) -> Option<Focus> {
        let now = (self.now.as_ref()).filter(|now| now.shot.angle != Angle::Eyes)?;
        now.shot.blur.focus(self.sight?.focus_m)
    }

    fn shot(&self) -> Option<&Shot> {
        self.reel.shots.get(self.reel.nth)
    }

    /// Asks for the next frame as a picture for the album. Returns what is wrong, in words for
    /// the player, if it cannot be kept.
    pub(super) fn picture(
        &mut self,
        context: &mut ClientContext<'_>,
        words: String,
        name: String,
    ) -> Result<(), String> {
        if !self.album().has_room_for_pictures() {
            return Err("There is no room for more pictures".to_owned());
        }
        let request = context.ports.render.copy_picture(PICTURE_PX);
        let request = request.map_err(|why| format!("No picture was taken: {why}"))?;
        self.awaited.push((request, words, name));
        Ok(())
    }

    /// Notes what there is to see, takes the keys that are for the studio and says what is
    /// drawn next. `busy` is whether the keys are for something else, `settled` whether the
    /// place that is drawn is there, and `here` says where and when the player is. Returns
    /// something to tell them.
    pub(super) fn step(
        &mut self,
        context: &mut ClientContext<'_>,
        busy: bool,
        settled: bool,
        here: &dyn Fn() -> String,
    ) -> Option<String> {
        self.has_keys = false;
        if self.album.is_none() {
            self.album = Some(Album::new(context.take_album_store()));
        }
        let mut told = self.collect(context);
        self.album().step();
        for line in self.album().take_news() {
            let line = format!("album: {line}");
            (context.ports.telemetry).log(Severity::Info, "earth_viewer", &line);
        }
        if let Some(problem) = self.album().take_problem() {
            (context.ports.telemetry).log(Severity::Warning, "earth_viewer", &problem);
            told = Some(problem);
        }
        let status = context.status?;
        // What was asked for in the last frame is drawn in this one.
        self.now = self.next.take().filter(|_| context.is_another_moment());
        if !context.is_another_moment()
            && !context.has_waited()
            && let (Some(own), Some(sea_s)) = (status.follow, context.play_seconds())
            && status.world_seconds > 0.0
        {
            let standing = Standing {
                own,
                activity: status.activity,
                world_s: status.world_seconds,
                sea_s,
                weather: status.weather,
            };
            let entities = &context.snapshot.entities;
            self.keeper.hear(context.elapsed_seconds, context.noises);
            self.keeper
                .note(context.elapsed_seconds, &standing, entities);
        }
        let pressed: Vec<Key> = context
            .input
            .iter()
            .filter_map(|event| match event {
                InputEvent::Key { key, pressed: true } => Some(*key),
                _ => None,
            })
            .collect();
        let is_phone = status.panel.iter().any(|line| line == PHONE_CAMERA_LINE);
        if self.page == Page::Shut {
            if is_phone && pressed.contains(&Key::Digit9) {
                // The key goes on to the phone, which puts its own list away with it.
                self.open();
            } else if !busy && status.panel.is_empty() && pressed.contains(&Key::F8) {
                return Some(self.keep_moment(here));
            }
            if self.page == Page::Shut {
                return told;
            }
        } else {
            self.has_keys = true;
            if self.page == Page::Making {
                if pressed.iter().any(|key| is_leave(*key)) {
                    told = Some("The film was not finished".to_owned());
                    self.back_to(Page::Film(0));
                }
            } else {
                let said = self.press(context, &pressed, here);
                told = said.or(told);
            }
        }
        if let Some(said) = self.show(context, status, settled) {
            told = Some(said);
        }
        if self.page != Page::Shut && !self.is_film() {
            context.show_list(&self.lines(context.device, &context.settings.keys));
        }
        told
    }

    /// Takes up the frames that have come back from the renderer.
    fn collect(&mut self, context: &mut ClientContext<'_>) -> Option<String> {
        let mut told = None;
        for picture in context.ports.render.copied_pictures() {
            let waits =
                |(request, ..): &(PictureRequest, String, String)| *request == picture.request;
            if let Some(at) = self.awaited.iter().position(waits) {
                let (_, words, name) = self.awaited.remove(at);
                self.album().keep_picture(&words, &name, picture.jpeg);
            } else if self.making.asked.front() == Some(&picture.request) {
                self.making.asked.pop_front();
                self.making.silent_s = 0.0;
                let heard = self.making.heard.pop_front().unwrap_or_default();
                let sound_hz = self.making.sound.is_some().then_some(FILM_SOUND_HZ);
                let size_px = (picture.width_px, picture.height_px);
                let film = (self.making.film)
                    .get_or_insert_with(|| Avi::new(size_px, PICTURES_A_SECOND, sound_hz));
                if film.size_px() != size_px {
                    told = Some("The film was not finished: the window changed".to_owned());
                    self.back_to(Page::Film(0));
                } else if !(film.add(&picture.jpeg) && film.add_sound(&heard)) {
                    // What there is so far is a film as well.
                    self.making.all_asked = true;
                    self.making.asked.clear();
                    self.making.heard.clear();
                }
            }
        }
        told
    }

    /// Keeps what has just happened.
    fn keep_moment(&mut self, here: &dyn Fn() -> String) -> String {
        if !self.album().has_room_for_moments() {
            return "There is no room for more moments".to_owned();
        }
        let Some(take) = self.keeper.keep() else {
            return "Nothing has happened yet to keep".to_owned();
        };
        let words = format!("The last {} are kept", minutes(take.seconds));
        self.album().keep_moment(&here(), take);
        words
    }

    /// Goes to another list; what was watched is over.
    fn back_to(&mut self, page: Page) {
        self.shut();
        self.page = page;
    }

    fn press(
        &mut self,
        context: &mut ClientContext<'_>,
        pressed: &[Key],
        here: &dyn Fn() -> String,
    ) -> Option<String> {
        self.turn(context);
        let mut told = None;
        for key in pressed {
            let showing = matches!(self.page, Page::Cutting(_) | Page::Watching);
            match key {
                Key::Space if showing => {
                    self.reel.stopped = !self.reel.stopped;
                    self.reel.watched_s = 0.0;
                }
                Key::Q | Key::Comma if showing => self.skip(-SKIPS_S),
                Key::G | Key::Period if showing => self.skip(SKIPS_S),
                key if is_leave(*key) => {
                    let before = match self.page {
                        Page::Main | Page::Shut => Page::Shut,
                        Page::Picture(_) | Page::Moments(_) | Page::Film(_) => Page::Main,
                        Page::Cutting(None) => Page::Moments(0),
                        Page::Cutting(Some(shot)) => Page::OneShot(shot),
                        Page::OneShot(_) | Page::Watching | Page::Making => Page::Film(0),
                    };
                    self.back_to(before);
                }
                key => {
                    let Some(number) = digit(*key).filter(|_| self.page != Page::Watching) else {
                        continue;
                    };
                    let deeds = self.deeds();
                    let place = usize::from(number).checked_sub(1);
                    if let Some((_, deed)) = place.and_then(|place| deeds.get(place)) {
                        let said = self.act(*deed, context, here);
                        told = said.or(told);
                    }
                }
            }
            if self.page == Page::Shut {
                break;
            }
        }
        told
    }

    /// Turns the camera of the shot that is being cut.
    fn turn(&mut self, context: &ClientContext<'_>) {
        let mut looks = Vec::new();
        for event in context.input {
            match *event {
                InputEvent::Key { key, pressed: true } => {
                    self.keys.insert(key);
                }
                InputEvent::Key { key, .. } => {
                    self.keys.remove(&key);
                }
                InputEvent::Focus { focused: false } => {
                    self.keys.clear();
                    looks.push(*event);
                }
                _ => looks.push(*event),
            }
        }
        if !matches!(self.page, Page::Cutting(_)) || !self.is_showing() {
            return;
        }
        let axis = |more, less| {
            f64::from(i8::from(self.keys.contains(&more)) - i8::from(self.keys.contains(&less)))
        };
        let seconds = context.real_seconds.clamp(0.0, LONGEST_FRAME_S);
        let given = context.steering;
        let nearer = axis(Key::R, Key::X) * NEARER_LINES_S * seconds;
        if nearer != 0.0 {
            looks.push(InputEvent::Scroll {
                dx: 0.0,
                dy: nearer as f32,
            });
        }
        let turned = |by: f64| by * TURN_RAD_S * seconds;
        let steering = Steering {
            turn_rad: given.turn_rad + turned(axis(Key::D, Key::A) + f64::from(given.right)),
            tilt_rad: given.tilt_rad + turned(axis(Key::W, Key::S) + f64::from(given.forward)),
            ..Steering::default()
        };
        let reel = &mut self.reel;
        if let Some(shot) = reel.shots.get_mut(reel.nth) {
            reel.operator.turn(shot, &looks, steering, seconds);
        }
    }

    /// Goes back or ahead in what is watched.
    fn skip(&mut self, by_s: f64) {
        let is_cutting = matches!(self.page, Page::Cutting(_));
        let reel = &mut self.reel;
        reel.watched_s = 0.0;
        reel.into_s += by_s;
        if !is_cutting && reel.into_s < 0.0 && reel.nth > 0 {
            reel.nth -= 1;
            reel.into_s = 0.0;
        }
        reel.into_s = reel.into_s.max(0.0);
        reel.changed = true;
    }

    /// The choices of the open list.
    fn deeds(&self) -> Vec<(String, Deed)> {
        let Some(album) = &self.album else {
            return Vec::new();
        };
        let line = |words: &str, deed: Deed| {
            let words = if self.sure == Some(deed) {
                "Choose again to throw it away for good".to_owned()
            } else {
                words.to_owned()
            };
            (words, deed)
        };
        match self.page {
            Page::Shut | Page::Watching | Page::Making => Vec::new(),
            Page::Main => {
                let kept_s = self.keeper.seconds();
                let pictures = album.pictures().len();
                vec![
                    line("Take a picture", Deed::Camera(false)),
                    line("Take a picture of yourself", Deed::Camera(true)),
                    line(
                        &format!("Pictures: {pictures}"),
                        Deed::Go(Page::Picture(pictures.saturating_sub(1))),
                    ),
                    line(
                        &format!("Keep what just happened: {}", minutes(kept_s)),
                        Deed::KeepMoment,
                    ),
                    line(
                        &format!("Moments: {}", album.moments().len()),
                        Deed::Go(Page::Moments(0)),
                    ),
                    line(
                        &format!("Film: {}", minutes(album.film_s())),
                        Deed::Go(Page::Film(0)),
                    ),
                ]
            }
            Page::Picture(at) => {
                let Some(picture) = album.pictures().get(at) else {
                    return Vec::new();
                };
                let last = album.pictures().len() - 1;
                let to = |next: usize| Deed::Go(Page::Picture(next));
                vec![
                    line("Next", to(if at < last { at + 1 } else { 0 })),
                    line("Before it", to(if at > 0 { at - 1 } else { last })),
                    line("Give me the file", Deed::GivePicture(picture.number)),
                    line("Throw it away", Deed::DropPicture(picture.number)),
                ]
            }
            Page::Moments(from) => {
                let moments = album.moments().iter().skip(from);
                let mut deeds: Vec<_> = moments
                    .take(MOMENTS_A_PAGE)
                    .map(|moment| {
                        let words = format!("{}: {}", minutes(moment.seconds), moment.words);
                        line(&words, Deed::OpenMoment(moment.number))
                    })
                    .collect();
                let next = from + MOMENTS_A_PAGE;
                if album.moments().len() > MOMENTS_A_PAGE {
                    let next = if next < album.moments().len() {
                        next
                    } else {
                        0
                    };
                    deeds.push(line("More", Deed::Go(Page::Moments(next))));
                }
                deeds
            }
            Page::Cutting(which) => {
                let Some(shot) = self.shot() else {
                    return Vec::new();
                };
                let mut deeds = vec![
                    line(
                        &format!("Begin here: {}", minutes(shot.from_s)),
                        Deed::BeginHere,
                    ),
                    line(
                        &format!("End here: {}", minutes(shot.until_s)),
                        Deed::EndHere,
                    ),
                    line(&format!("Camera: {}", shot.angle.words()), Deed::Angle),
                    line(&format!("Speed: {}", shot.pace.words()), Deed::Pace),
                    line(&format!("Blur: {}", shot.blur.words()), Deed::Blur),
                    line(&format!("Lens: {}", shot.lens.words()), Deed::Lens),
                ];
                if which.is_some() {
                    deeds.push(line("Put it back in the film", Deed::PutIn));
                } else {
                    deeds.push(line("Add it to the film", Deed::PutIn));
                    deeds.push(line(
                        "Throw this moment away",
                        Deed::DropMoment(shot.moment),
                    ));
                }
                deeds
            }
            Page::Film(from) => {
                let shots = album.shots();
                if shots.is_empty() {
                    return Vec::new();
                }
                let mut deeds: Vec<_> = (shots.iter().enumerate().skip(from))
                    .take(SHOTS_A_PAGE)
                    .map(|(at, shot)| {
                        let words = format!(
                            "Shot {}: {}, {}",
                            at + 1,
                            minutes(shot.seconds()),
                            shot.angle.words()
                        );
                        line(&words, Deed::Go(Page::OneShot(at)))
                    })
                    .collect();
                if shots.len() > SHOTS_A_PAGE {
                    let next = from + SHOTS_A_PAGE;
                    let next = if next < shots.len() { next } else { 0 };
                    deeds.push(line("More", Deed::Go(Page::Film(next))));
                }
                deeds.extend([
                    line("Watch it", Deed::Go(Page::Watching)),
                    line("Make a film file", Deed::MakeFile),
                    line("Begin a new film", Deed::NewFilm),
                ]);
                deeds
            }
            Page::OneShot(at) => vec![
                line("Change it", Deed::ChangeShot(at)),
                line("Put it earlier", Deed::Earlier(at)),
                line("Put it later", Deed::Later(at)),
                line("Take it out", Deed::TakeOut(at)),
            ],
        }
    }

    fn act(
        &mut self,
        deed: Deed,
        context: &mut ClientContext<'_>,
        here: &dyn Fn() -> String,
    ) -> Option<String> {
        let for_good = matches!(
            deed,
            Deed::DropPicture(_) | Deed::DropMoment(_) | Deed::NewFilm
        );
        if for_good && self.sure != Some(deed) {
            self.sure = Some(deed);
            return None;
        }
        self.sure = None;
        let at_s = self.reel.into_s;
        match deed {
            Deed::Go(Page::Watching) => {
                let shots = self.album().shots().to_vec();
                self.back_to(Page::Watching);
                self.reel.shots = shots;
            }
            Deed::Go(page) => self.page = page,
            Deed::Camera(front) => {
                if !self.album().has_room_for_pictures() {
                    return Some("There is no room for more pictures".to_owned());
                }
                self.shut();
                self.ask = Some(Ask::Camera(front));
            }
            Deed::KeepMoment => return Some(self.keep_moment(here)),
            Deed::GivePicture(number) => {
                let name = {
                    let pictures = self.album().pictures().iter();
                    let picture = pictures.clone().find(|it| it.number == number)?;
                    format!("{}.jpg", picture.name)
                };
                let Some(file) = self.album().file(number) else {
                    return Some("It is still being fetched".to_owned());
                };
                return Some(given(context, &name, &file, "picture"));
            }
            Deed::DropPicture(number) => {
                self.album().drop_picture(number);
                let left = self.album().pictures().len();
                if let Page::Picture(at) = self.page {
                    self.page = Page::Picture(at.min(left.saturating_sub(1)));
                }
            }
            Deed::OpenMoment(number) => {
                let moments = self.album().moments().iter();
                let seconds = moments.clone().find(|it| it.number == number)?.seconds;
                self.back_to(Page::Cutting(None));
                self.reel.shots = vec![Shot::whole(number, seconds)];
            }
            Deed::ChangeShot(at) => {
                let shot = self.album().shots().get(at)?.clone();
                self.back_to(Page::Cutting(Some(at)));
                self.reel.into_s = shot.from_s;
                self.reel.shots = vec![shot];
            }
            Deed::DropMoment(number) => {
                self.album().drop_moment(number);
                self.back_to(Page::Moments(0));
            }
            Deed::BeginHere | Deed::EndHere => {
                let moment = self.shot()?.moment;
                let end_s = self.album().take(moment)?.seconds;
                let shot = self.reel.shots.first_mut()?;
                if deed == Deed::BeginHere {
                    shot.from_s = at_s.min(end_s - SHORTEST_SHOT_S).max(0.0);
                    if shot.until_s < shot.from_s + SHORTEST_SHOT_S {
                        shot.until_s = end_s;
                    }
                } else {
                    shot.until_s = at_s.max(SHORTEST_SHOT_S).min(end_s);
                    if shot.from_s > shot.until_s - SHORTEST_SHOT_S {
                        shot.from_s = 0.0;
                    }
                }
            }
            Deed::Angle => {
                let stand = self.sight.map(|sight| sight.at.to_ecef());
                let shot = self.reel.shots.first_mut()?;
                shot.angle = shot.angle.next();
                if shot.angle == Angle::Stands {
                    // Where the camera is now.
                    shot.stand = stand;
                }
                if shot.angle == Angle::Eyes {
                    (shot.turn_rad, shot.pitch_rad) = (0.0, 0.0);
                }
                self.reel.changed = true;
            }
            Deed::Pace => {
                let shot = self.reel.shots.first_mut()?;
                shot.pace = shot.pace.next();
            }
            Deed::Blur => {
                let shot = self.reel.shots.first_mut()?;
                shot.blur = shot.blur.next();
            }
            Deed::Lens => {
                let shot = self.reel.shots.first_mut()?;
                shot.lens = shot.lens.next();
            }
            Deed::PutIn => return self.put_in(),
            Deed::Earlier(at) => {
                let to = at.checked_sub(1)?;
                self.album().cut(|shots| shots.swap(at, to));
                self.page = Page::OneShot(to);
            }
            Deed::Later(at) => {
                if at + 1 >= self.album().shots().len() {
                    return None;
                }
                self.album().cut(|shots| shots.swap(at, at + 1));
                self.page = Page::OneShot(at + 1);
            }
            Deed::TakeOut(at) => {
                self.album().cut(|shots| {
                    if at < shots.len() {
                        shots.remove(at);
                    }
                });
                self.page = Page::Film(0);
            }
            Deed::NewFilm => {
                self.album().cut(Vec::clear);
                self.page = Page::Film(0);
            }
            Deed::MakeFile => {
                if !context.has_files() {
                    return Some("There is nowhere to put a file".to_owned());
                }
                let shots = self.album().shots().to_vec();
                self.back_to(Page::Making);
                self.reel.shots = shots;
            }
        }
        None
    }

    /// Puts the shot that was cut in the film.
    fn put_in(&mut self) -> Option<String> {
        let shot = self.shot()?.clone();
        let Page::Cutting(which) = self.page else {
            return None;
        };
        if let Some(at) = which {
            self.album().cut(|shots| {
                if let Some(old) = shots.get_mut(at) {
                    *old = shot;
                }
            });
            self.back_to(Page::OneShot(at));
            return None;
        }
        if self.album().shots().len() >= MOST_SHOTS {
            return Some("There is no room for more shots".to_owned());
        }
        self.album().cut(|shots| shots.push(shot));
        let count = self.album().shots().len();
        Some(format!("It is shot {count} of the film"))
    }

    /// Goes on with what is watched and says what is drawn next. Returns something to tell the
    /// player.
    fn show(
        &mut self,
        context: &mut ClientContext<'_>,
        status: &PlayerStatus,
        settled: bool,
    ) -> Option<String> {
        if !matches!(self.page, Page::Cutting(_) | Page::Watching | Page::Making) {
            return None;
        }
        let shot = self.shot().cloned()?;
        let Some(take) = self.album().take(shot.moment) else {
            if self.album().is_lost(shot.moment) {
                self.back_to(Page::Moments(0));
            }
            return None;
        };
        let real_s = if context.real_seconds.is_finite() {
            context.real_seconds.clamp(0.0, LONGEST_FRAME_S)
        } else {
            0.0
        };
        self.reel.watched_s += real_s;
        let (at_s, drawn_s) = match self.page {
            Page::Cutting(_) => {
                let by_s = if self.reel.stopped {
                    0.0
                } else {
                    real_s * shot.pace.share()
                };
                self.reel.into_s += by_s;
                if self.reel.into_s > take.seconds {
                    self.reel.into_s = 0.0;
                    self.reel.changed = true;
                }
                (self.reel.into_s, by_s)
            }
            Page::Watching => {
                let film_s = if self.reel.stopped { 0.0 } else { real_s };
                if self.go_on(film_s) {
                    self.back_to(Page::Film(0));
                    return None;
                }
                let shot = self.shot()?;
                (shot.moment_s(self.reel.into_s), film_s * shot.pace.share())
            }
            _ => return self.make(context, status, (settled, real_s)),
        };
        // The next shot may be cut from another moment, which was not fetched yet.
        let moment = self.shot()?.moment;
        let take = self.album().take(moment)?;
        self.draw(context, status, &take, (at_s, drawn_s), false);
        None
    }

    /// Goes on in the film. Returns whether it is over.
    fn go_on(&mut self, film_s: f64) -> bool {
        self.reel.into_s += film_s;
        while let Some(shot) = self.shot() {
            let long_s = shot.seconds();
            if self.reel.into_s < long_s {
                return false;
            }
            self.reel.into_s -= long_s;
            self.reel.nth += 1;
            self.reel.changed = true;
            self.making.waited = (0, 0.0);
        }
        true
    }

    /// Goes on with the film's file: one frame of it for each that is drawn, as soon as the
    /// place is there, however long that takes.
    fn make(
        &mut self,
        context: &mut ClientContext<'_>,
        status: &PlayerStatus,
        (settled, real_s): (bool, f64),
    ) -> Option<String> {
        self.making.silent_s += real_s;
        if self.making.silent_s > FRAME_WAITED_S && !self.making.asked.is_empty() {
            self.back_to(Page::Film(0));
            return Some("The film was not finished: no pictures come".to_owned());
        }
        if self.making.all_asked && self.making.asked.is_empty() {
            let film = self.making.film.take();
            self.back_to(Page::Film(0));
            let film = film?;
            let (count, sound_s) = (film.pictures(), film.sound_s());
            let name = format!("open-world_{:.0}.avi", status.world_seconds);
            let said = given(context, &name, &film.finish(), "film");
            let line = format!("film: {count} pictures, {sound_s:.1} s of sound. {said}");
            (context.ports.telemetry).log(Severity::Info, "earth_viewer", &line);
            return Some(said);
        }
        let step_s = 1.0 / f64::from(PICTURES_A_SECOND);
        let (frames, waited_s) = self.making.waited;
        let is_there = frames >= FRAMES_WAITED && (settled || waited_s > PLACE_WAITED_S);
        let (mut drawn_s, mut is_due) = (0.0, false);
        if !is_there {
            self.making.waited = (frames + 1, waited_s + real_s);
        } else if !self.making.all_asked && self.making.asked.len() < ON_THE_WAY {
            // The first of a shot is its beginning, which has been drawn all the while.
            is_due = true;
            if frames > FRAMES_WAITED {
                drawn_s = step_s;
                if self.go_on(step_s) {
                    self.making.all_asked = true;
                    is_due = false;
                    self.reel.nth = self.reel.nth.saturating_sub(1);
                    self.reel.into_s = f64::MAX;
                    drawn_s = 0.0;
                } else if self.making.waited.0 == 0 {
                    // Another shot, whose place has to be there first.
                    is_due = false;
                }
            }
            if is_due {
                self.making.waited.0 = FRAMES_WAITED + 1;
            }
        }
        let shot = self.shot()?;
        let (moment, at_s) = (shot.moment, shot.moment_s(self.reel.into_s));
        let drawn_s = drawn_s * shot.pace.share();
        let Some(take) = self.album().take(moment) else {
            self.making.waited = (0, waited_s);
            return None;
        };
        self.draw(context, status, &take, (at_s, drawn_s), is_due);
        None
    }

    /// Has a moment drawn next.
    fn draw(
        &mut self,
        context: &mut ClientContext<'_>,
        status: &PlayerStatus,
        take: &Take,
        (at_s, drawn_s): (f64, f64),
        is_due: bool,
    ) {
        let (Some(seen), Some(shot)) = (take.at(at_s), self.shot().cloned()) else {
            return;
        };
        context.show_moment(Shown {
            snapshot: Snapshot {
                tick: context.snapshot.tick,
                entities: seen.entities.clone(),
            },
            status: PlayerStatus {
                follow: Some(seen.own),
                activity: seen.activity,
                world_seconds: seen.world_s,
                weather: seen.weather,
                panel: Vec::new(),
                prompt: String::new(),
                speed_m_s: 0.0,
                shaking_m_s: 0.0,
                throws: None,
                line: None,
                looks_through: false,
                ..status.clone()
            },
            sea_s: seen.sea_s,
            elapsed_s: drawn_s,
        });
        if self.is_film() {
            context.watch_run(Vec::new());
        }
        // Each noise is heard in one frame: that of the first time after it.
        let begins = std::mem::take(&mut self.reel.changed);
        let heard_s = std::mem::replace(&mut self.reel.heard_s, at_s);
        let from_s = if begins || drawn_s <= 0.0 {
            at_s
        } else {
            heard_s
        };
        self.next = Some(Now {
            noises: take.noises(from_s, at_s).collect(),
            seen,
            shot,
            drawn_s,
            begins,
            is_due,
        });
    }

    /// Whether the film is watched or written.
    fn is_film(&self) -> bool {
        matches!(self.page, Page::Watching | Page::Making)
    }

    /// Where whoever is filmed is.
    pub(super) fn looked_at(&self) -> Option<Geodetic> {
        let followed = self.now.as_ref()?.seen.followed()?;
        Some(Geodetic::from_ecef(followed.transform.translation))
    }

    /// Where the camera is for what is seen.
    pub(super) fn sight(&mut self, room: &CameraRoom<'_>) -> Option<Sight> {
        let reel = &mut self.reel;
        let now = self.now.as_ref()?;
        if now.begins {
            reel.operator.begin();
        }
        let film_s = now.drawn_s / now.shot.pace.share();
        let sight = reel.operator.sight(&now.shot, &now.seen, film_s, room);
        self.sight = sight.or(self.sight);
        self.sight
    }

    /// How what is seen now is heard, if a moment is.
    pub(super) fn listened(&self) -> Option<Listened> {
        let now = self.now.as_ref()?;
        // It is told of the frame before, in which a shot that begins now was not seen yet.
        let sight = self.sight.filter(|_| !now.begins);
        let is_made = self.page == Page::Making;
        let stands = now.drawn_s <= 0.0 && !now.is_due;
        Some(Listened {
            film: Filmed {
                pace: if stands {
                    0.0
                } else {
                    now.shot.pace.share() as f32
                },
                runs: runs(now.seen.activity),
            },
            ear: sight.map(|sight| sight.at.to_ecef()),
            as_doing: (now.shot.angle == Angle::Eyes).then_some(now.seen.activity),
            noises: now.noises.clone(),
            begins: now.begins,
            is_made,
        })
    }

    /// Has the film that is about to be written heard, if there are tapes. `live` is what the
    /// player hears the world with through `audio`.
    pub(super) fn open_tape(&mut self, audio: &mut dyn AudioPort, live: &WorldSound) {
        let is_new = self.page == Page::Making && !self.making.has_looked;
        if is_new {
            self.making.has_looked = true;
            self.making.sound = FilmSound::new(audio, live);
        }
    }

    /// Has the frame that is drawn now heard onto the film that is written, by an ear that
    /// moves at `velocity` metres per second.
    pub(super) fn record(&mut self, scene: &SoundScene<'_>, velocity: Vec3, fixed: &[FixedSound]) {
        let Some(now) = self.now.as_ref().filter(|_| self.page == Page::Making) else {
            return;
        };
        let making = &mut self.making;
        let Some(sound) = &mut making.sound else {
            return;
        };
        if now.begins {
            sound.cut();
        }
        if now.is_due {
            let moments = FILM_SOUND_HZ / PICTURES_A_SECOND;
            making
                .heard
                .push_back(sound.frame(scene, velocity, moments));
        } else {
            sound.get_ready(fixed);
        }
    }

    /// Asks for the frame that is drawn now, if it is one of the film that is written.
    pub(super) fn copy_frame(&mut self, context: &mut ClientContext<'_>) {
        if !self.now.as_ref().is_some_and(|now| now.is_due) {
            return;
        }
        match context.ports.render.copy_picture(PICTURE_PX) {
            Ok(request) => {
                self.making.asked.push_back(request);
                // Nothing is heard where whoever is filmed is not there yet.
                let moments = (FILM_SOUND_HZ / PICTURES_A_SECOND) as usize;
                let silence = || vec![0; moments * MOMENT_BYTES as usize];
                (self.making.heard).resize_with(self.making.asked.len(), silence);
            }
            Err(why) => {
                context.tell(format!("The film was not finished: {why}"));
                self.back_to(Page::Film(0));
            }
        }
    }

    /// The open list, if one is.
    pub(super) fn list(&self, context: &ClientContext<'_>) -> Option<Vec<String>> {
        (self.page != Page::Shut && !self.is_film())
            .then(|| self.lines(context.device, &context.settings.keys))
    }

    fn lines(&self, device: Device, keys: &KeyMap) -> Vec<String> {
        let album = self.album.as_ref();
        let deeds = self.deeds();
        let (heading, hint) = match self.page {
            Page::Picture(at) => (
                "Pictures",
                (album.and_then(|album| album.pictures().get(at))).map_or_else(
                    || "There are none yet".to_owned(),
                    |picture| picture.words.clone(),
                ),
            ),
            Page::Moments(_) => (
                "Moments",
                if deeds.is_empty() {
                    "There are none yet".to_owned()
                } else {
                    "Choose one to cut a shot from".to_owned()
                },
            ),
            Page::Cutting(_) => (
                "A shot",
                match (self.shot(), &self.now) {
                    (Some(shot), Some(_)) => {
                        let moments = album.map_or(&[][..], Album::moments).iter();
                        let long_s = moments
                            .clone()
                            .find(|it| it.number == shot.moment)
                            .map_or(0.0, |it| it.seconds);
                        format!(
                            "At {}, {} in all",
                            minutes(self.reel.into_s),
                            minutes(long_s)
                        )
                    }
                    _ => "It is still being fetched".to_owned(),
                },
            ),
            Page::Film(_) => (
                "Film",
                if deeds.is_empty() {
                    "Cut shots from your moments first".to_owned()
                } else {
                    "Choose by number".to_owned()
                },
            ),
            Page::OneShot(_) => ("A shot of the film", "Choose by number".to_owned()),
            _ => ("Pictures and films", "Choose by number".to_owned()),
        };
        let mut lines = vec![heading.to_owned(), hint];
        let numbered = deeds.iter().enumerate();
        lines.extend(numbered.map(|(at, (words, _))| format!("{} {words}", at + 1)));
        lines.push(if self.page == Page::Main {
            "0 Back to the game".to_owned()
        } else {
            "0 Back".to_owned()
        });
        if matches!(self.page, Page::Cutting(_)) {
            let hint = cutting_hint(device, &|key| keys.key_for(key).words());
            lines.insert(2, hint);
        }
        lines
    }

    /// What the studio shows beside its list: the picture that is looked at.
    pub(super) fn beside(&mut self, context: &ClientContext<'_>) -> Option<PlacedWidget> {
        let Page::Picture(at) = self.page else {
            self.held = None;
            return None;
        };
        let number = self.album().pictures().get(at)?.number;
        let wide_px = context.viewport.width_px as f32 / context.viewport.scale_factor.max(0.1);
        // The list keeps the other half of a small window.
        let most_px = SHOWN_PX.min((wide_px * 0.5) as u32);
        let is_held = |held: &Held| (held.number, held.most_px) == (number, most_px);
        if !self.held.as_ref().is_some_and(is_held) {
            let file = self.album().file(number)?;
            let picture = context.ports.codec.decode_image(&file, 4_096).ok()?;
            let (size_px, rgba) = fit(&picture, most_px)?;
            self.held = Some(Held {
                number,
                most_px,
                size_px,
                rgba,
            });
        }
        let held = self.held.as_ref()?;
        let half_px = wide_px * 0.5;
        let (wide_px, high_px) = held.size_px;
        // Under what stands at the top right, or over the buttons of a touch screen.
        let [across, down] = [wide_px as f32 + SHOWN_IN_PX, high_px as f32 * 0.5];
        Some(PlacedWidget {
            anchor: Anchor::Center,
            offset_px: [half_px - across, -down],
            widget: Widget::Image {
                width_px: wide_px,
                height_px: high_px,
                revision: u64::from(number) | u64::from(most_px) << 32 | 1 << 48,
                rgba: held.rgba.clone(),
            },
        })
    }

    /// The words over a film that is watched, for a while: which keys do what.
    pub(super) fn bare_widgets(&self, context: &ClientContext<'_>) -> Vec<PlacedWidget> {
        let is_said = self.reel.watched_s < HINT_S || self.reel.stopped;
        if self.page != Page::Watching || !is_said || context.device == Device::Touch {
            return Vec::new();
        }
        let on = |key: Key| context.settings.keys.key_for(key).words();
        let text = match context.device {
            Device::Gamepad => {
                "A stops it and goes on, LB and RB go back and ahead, B leaves".to_owned()
            }
            _ => format!(
                "{} stops it and goes on, {} and {} go back and ahead, {} leaves",
                on(Key::Space),
                on(Key::Q),
                on(Key::G),
                on(Key::U)
            ),
        };
        let wide_px = crate::play::text_width_px(&text, HINT_PX);
        vec![PlacedWidget {
            anchor: Anchor::BottomCenter,
            offset_px: [-wide_px * 0.5, -HINT_UP_PX],
            widget: Widget::Text {
                text,
                size_px: HINT_PX,
                color: [1.0; 4],
            },
        }]
    }
}

/// Whether a key goes back from what is open.
fn is_leave(key: Key) -> bool {
    matches!(key, Key::Escape | Key::C | Key::U | Key::Digit0)
}

/// Gives the player a file and says where it is, or what is wrong.
fn given(context: &mut ClientContext<'_>, name: &str, bytes: &[u8], what: &str) -> String {
    match context.give_file(name, bytes) {
        Ok(place) => format!("The {what} goes to {place}"),
        Err(why) => why,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Language;
    use ow_math::{DVec3, Transform, Vec3};
    use ow_session::{Appearance, Dents, NetId, PlayerActivity, ReplicatedEntity, StandIn};
    use ow_weather::Weather;

    fn take() -> Take {
        let mut keeper = Keeper::default();
        let standing = Standing {
            own: NetId(1),
            activity: PlayerActivity::OnFoot,
            world_s: 1.0e9,
            sea_s: 0.0,
            weather: Weather::fair(),
        };
        let at = Geodetic::from_degrees(34.0, -118.5, 10.0).to_ecef();
        for step in 0..100 {
            let own = ReplicatedEntity {
                id: NetId(1),
                transform: Transform::from_translation(at + DVec3::X * f64::from(step) * 0.1),
                appearance: Appearance::Figure {
                    kind: StandIn::Person,
                    size: Vec3::ONE,
                    color: [1.0; 4],
                    ground_drop: 0.0,
                    dents: Dents::NONE,
                },
                guise: None,
            };
            keeper.note(0.1, &standing, &[own]);
        }
        keeper.keep().unwrap()
    }

    fn studio() -> Studio {
        let mut album = Album::default();
        for number in 0..3 {
            album.keep_picture(&format!("{number} May, 12:00"), "pier", vec![1]);
        }
        let moment = album.keep_moment("1 May, 12:00", take()).unwrap();
        for _ in 0..MOST_SHOTS {
            album.cut(|shots| shots.push(Shot::whole(moment, 9.0)));
        }
        Studio {
            album: Some(album),
            ..Studio::default()
        }
    }

    /// Every list there is.
    fn pages(studio: &mut Studio) -> Vec<Vec<String>> {
        let mut all = Vec::new();
        let mut lines = |studio: &Studio, device| {
            all.push(studio.lines(device, &KeyMap::default()));
        };
        for page in [
            Page::Main,
            Page::Picture(1),
            Page::Moments(0),
            Page::Film(0),
            Page::Film(23),
            Page::OneShot(2),
        ] {
            studio.page = page;
            lines(studio, Device::Keyboard);
            for (_, deed) in studio.deeds() {
                studio.sure = Some(deed);
                lines(studio, Device::Keyboard);
            }
            studio.sure = None;
        }
        let shot = Shot::whole(4, 9.0);
        studio.reel.shots = vec![shot];
        for which in [None, Some(3)] {
            studio.page = Page::Cutting(which);
            for device in [Device::Keyboard, Device::Gamepad, Device::Touch] {
                lines(studio, device);
            }
        }
        for _ in 0..5 {
            let shot = &mut studio.reel.shots[0];
            shot.angle = shot.angle.next();
            shot.pace = shot.pace.next();
            shot.blur = shot.blur.next();
            shot.lens = shot.lens.next();
            studio.now = None;
            all.push(studio.lines(Device::Keyboard, &KeyMap::default()));
        }
        all
    }

    #[test]
    fn every_list_fits_and_is_in_every_book() {
        let mut studio = studio();
        for lines in pages(&mut studio) {
            assert!(lines.len() <= ow_session::MAX_PANEL_LINES, "{lines:?}");
            assert!(lines.len() >= 3);
            for language in [Language::Spanish, Language::Arabic] {
                for line in &lines {
                    // What a player's own things are called is made of numbers and names.
                    if !line.contains("May") {
                        assert_ne!(&language.line(line), line, "{language:?}");
                    }
                }
            }
        }
        for empty in [Page::Picture(0), Page::Moments(0), Page::Film(0)] {
            let mut studio = Studio {
                album: Some(Album::default()),
                ..Studio::default()
            };
            studio.page = empty;
            let lines = studio.lines(Device::Keyboard, &KeyMap::default());
            assert_eq!(lines.len(), 3, "{lines:?}");
            assert_ne!(Language::Spanish.line(&lines[1]), lines[1]);
        }
    }

    #[test]
    fn a_picture_is_made_to_fit_the_interface() {
        let picture = TextureData {
            width: 961,
            height: 500,
            format: ow_port_render::TextureFormat::Rgba8Srgb,
            pixels: [10, 20, 30, 255].repeat(961 * 500),
            repeat: false,
        };
        let ((wide, high), rgba) = fit(&picture, SHOWN_PX).unwrap();
        assert!(wide <= SHOWN_PX && high > 100);
        assert_eq!(rgba.len() as u32, wide * high * 4);
        assert_eq!(rgba[..4], [10, 20, 30, 255]);
        let broken = TextureData {
            pixels: vec![0; 4],
            ..picture
        };
        assert!(fit(&broken, SHOWN_PX).is_none());
    }
}
