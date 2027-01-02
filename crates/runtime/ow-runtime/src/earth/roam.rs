//! Looking at the world from outside, while nobody plays: what the pointer and the
//! keys do then, and what is said about the view.

use crate::earth::almanac::{self, Turned};
use crate::earth::explore::{Explore, Sight};
use crate::earth::finder::{Finder, Found, look_at};
use crate::earth::labels::LETTER_WIDTH;
use crate::earth::{AtlasLayer, BuiltLayer, CameraPose, FlyCamera, Pins, ShopSign, SkyLayer};
use crate::{Alphabet, ClientContext, DoorStands, Entry, Spelling};
use ow_built::{Road, RoadKind, RoadPoint};
use ow_geo::{GeoRect, Geodetic, MEAN_RADIUS_M};
use ow_math::{DVec3, wrap_angle};
use ow_port_platform::Viewport;
use ow_port_platform::{InputEvent, Key};
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use ow_sky::WorldTime;
use ow_viewer::{MapStyle, ground_at, orbited};
use ow_weather::{CivilDate, Climate, WeatherKind, WeatherModel, WeatherRules, civil_date};
use std::f64::consts::PI;

/// The weathers that can be gone through, one after another. None is the weather of the
/// day, which the climate gives.
const WEATHERS: [Option<WeatherKind>; 7] = [
    None,
    Some(WeatherKind::Clear),
    Some(WeatherKind::PartlyCloudy),
    Some(WeatherKind::Overcast),
    Some(WeatherKind::Fog),
    Some(WeatherKind::Rain),
    Some(WeatherKind::Storm),
];
const HOUR_S: f64 = 3_600.0;
const DAY_S: f64 = 24.0 * HOUR_S;
/// How long something said stays up, in seconds.
const SAID_S: f64 = 6.0;
/// How long the first hint stays up, in seconds.
const HINT_S: f64 = 25.0;
/// How often it is worked out what the view is of, in seconds.
const LOOK_EVERY_S: f64 = 0.4;
/// Whoever is lower over the ground than this and looks ahead steps in where they are, and
/// not at what they look at, in metres and radians.
const ENTERS_HERE_BELOW_M: f64 = 80.0;
const LOOKS_AHEAD_RAD: f64 = -0.6;
/// The lowest ground somebody can be put on, in metres above the ellipsoid: over what the
/// highest tide covers.
const DRY_FROM_M: f64 = 1.6;
/// How far off and how high the view of somebody stepping in or out is, in metres.
const ENTERS_FROM_M: f64 = 45.0;
const LEAVES_TO_M: f64 = 420.0;
/// The size of the line about the view, and how far it is from the corner, in logical
/// pixels.
const LINE_PX: f32 = 14.0;
const MARGIN_PX: f32 = 12.0;
const LINE_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 0.92];
/// The usual height of text, in logical pixels.
const TEXT_PX: f32 = 18.0;
/// How far over the bottom edge what is said is, in logical pixels.
const SAID_ABOVE_PX: f32 = 64.0;

/// How far off the street is that somebody is put beside, at the most, and how far within the
/// back of its pavement they stand, in metres.
const STREET_WITHIN_M: f64 = 150.0;
const WITHIN_PAVING_M: f64 = 0.8;

/// The place beside the street nearest to `at`, and the compass direction along it that is
/// nearest to `heading_rad`, in radians. The side is the one `at` is on.
fn beside_street<'a>(
    roads: impl Iterator<Item = &'a Road>,
    at: Geodetic,
    heading_rad: f64,
) -> Option<(Geodetic, f64)> {
    let north_m = MEAN_RADIUS_M;
    let east_m = MEAN_RADIUS_M * at.latitude_rad.cos();
    let flat = |point: &RoadPoint| {
        let east = (point.point.longitude_deg.to_radians() - at.longitude_rad) * east_m;
        let north = (point.point.latitude_deg.to_radians() - at.latitude_rad) * north_m;
        (east, north)
    };
    let mut best: Option<(f64, (f64, f64), f64)> = None;
    let is_street = |road: &&Road| {
        matches!(
            road.kind,
            RoadKind::Major | RoadKind::Minor | RoadKind::Residential
        )
    };
    for road in roads.filter(is_street) {
        for ends in road.points.windows(2) {
            let [from, to] = ends else { continue };
            let (from, to) = (flat(from), flat(to));
            let along = (to.0 - from.0, to.1 - from.1);
            let long_m = along.0.hypot(along.1);
            if long_m < 0.1 {
                continue;
            }
            let along = (along.0 / long_m, along.1 / long_m);
            let done = (-from.0 * along.0 - from.1 * along.1).clamp(0.0, long_m);
            let on = (from.0 + along.0 * done, from.1 + along.1 * done);
            let away_m = on.0.hypot(on.1);
            if away_m > STREET_WITHIN_M || best.is_some_and(|best| best.0 <= away_m) {
                continue;
            }
            // To the right of the way it runs, or to the left when `at` is there.
            let side = if on.1 * along.0 - on.0 * along.1 < 0.0 {
                -1.0
            } else {
                1.0
            };
            let aside = side * (road.reaches_m() - WITHIN_PAVING_M);
            let stand = (on.0 + along.1 * aside, on.1 - along.0 * aside);
            let runs = along.0.atan2(along.1);
            let heading = if (runs - heading_rad).cos() < 0.0 {
                runs + PI
            } else {
                runs
            };
            best = Some((away_m, stand, wrap_angle(heading)));
        }
    }
    best.map(|(_, (east, north), heading)| {
        let place = Geodetic::new(
            at.latitude_rad + north / north_m,
            at.longitude_rad + east / east_m,
            at.height_m,
        );
        (place, heading)
    })
}

/// How high the lines along the lower edge are together, in logical pixels.
const CREDITS_PX: f32 = 40.0;

/// The first line shown.
const HINT: &str =
    "Drag to move, wheel to come nearer, Enter to step into the world, H for all keys";
/// About how wide a line is, in logical pixels.
fn width_px(line: &str, size_px: f32) -> f32 {
    line.chars().count() as f32 * size_px * LETTER_WIDTH
}

/// The keys, as a list.
const KEYS: [&str; 15] = [
    "Looking at the world",
    "Any key closes the list",
    "Drag: move the ground    Second button or Shift and drag: go round it",
    "Wheel: nearer and farther    Double click: fly nearer",
    "W A S D: fly    E and Q: up and down    Arrows: look",
    "T: find a place and fly to it",
    "Enter: step into the world here",
    "N: north up    R: look straight down",
    "M: map with pins    B: satellite, street or terrain map",
    "Comma and full stop: an hour earlier or later",
    "Square brackets: a month earlier or later",
    "C: another weather    Slash: the first moment and weather again",
    "Y: all of that as a list",
    "L: names and borders    K: put a pin in    P: pins and heights",
    "O: settings    H: this list    Escape: menu",
];

/// The parts of the viewer that looking round moves.
pub struct World<'a> {
    /// The camera.
    pub camera: &'a mut FlyCamera,
    /// The sky, with its time and weather.
    pub sky: &'a mut SkyLayer,
    /// The names of the world.
    pub atlas: &'a AtlasLayer,
    /// The pins in the map.
    pub pins: &'a Pins,
    /// The shops near by.
    pub shops: Vec<&'a ShopSign>,
    /// What is built near by.
    pub built: Option<&'a BuiltLayer>,
}

/// What came of a frame of looking round.
#[derive(Debug, Default)]
pub struct Roamed {
    /// The input that is left for the camera.
    pub left: Vec<InputEvent>,
    /// Where the player steps into the world, if they do.
    pub enters: Option<Entry>,
}

/// Looks at the world from outside.
pub struct Roam {
    explore: Explore,
    finder: Option<Finder>,
    keys_shown: bool,
    /// The lines of the list of the season and the weather, while it is open.
    almanac: Option<Vec<String>>,
    style: MapStyle,
    /// What the weather is like where the world is.
    climate: Climate,
    /// Which of [`WEATHERS`] there is.
    weather: usize,
    start_time: WorldTime,
    /// Something to say, and for how many more seconds.
    said: (String, f64),
    /// What the view is of, and how long ago that was worked out, in seconds.
    seen: (String, f64),
}

/// The weather of a moment, of a kind that is held or of the day, for an eye in Earth-centred
/// metres.
fn weather_at(
    climate: &Climate,
    time: WorldTime,
    kind: Option<WeatherKind>,
    eye: DVec3,
) -> ow_weather::Weather {
    let mut model = WeatherModel::new(climate.clone(), 0, WeatherRules::default());
    model.hold(kind);
    let place = Geodetic::from_ecef(eye);
    let site = model.site(place.latitude_rad, place.longitude_rad, place.height_m);
    model.at(time, site)
}

/// The moment at a longitude in words, by the sun there.
fn moment_words(time: WorldTime, longitude_deg: f64) -> String {
    let local = time.unix_seconds + longitude_deg / 360.0 * DAY_S;
    let date = civil_date((local / DAY_S).floor() as i64);
    let minutes = (local.rem_euclid(DAY_S) / 60.0).floor() as u32;
    format!(
        "{:02}:{:02} by the sun, {}-{:02}-{:02}",
        minutes / 60,
        minutes % 60,
        date.year,
        date.month,
        date.day
    )
}

/// The date and the hours since midnight at a longitude, by the sun there.
fn local_date(time: WorldTime, longitude_deg: f64) -> (CivilDate, f64) {
    let local = time.unix_seconds + longitude_deg / 360.0 * DAY_S;
    let date = civil_date((local / DAY_S).floor() as i64);
    (date, local.rem_euclid(DAY_S) / HOUR_S)
}

/// A height or a distance in words.
fn far(distance_m: f64) -> String {
    if distance_m < 1_000.0 {
        format!("{distance_m:.0} m")
    } else if distance_m < 100_000.0 {
        format!("{:.1} km", distance_m / 1_000.0)
    } else {
        format!("{:.0} km", distance_m / 1_000.0)
    }
}

impl Roam {
    /// Looking round from `time` on, on a map of a kind, at a world with a climate.
    pub fn new(time: WorldTime, style: MapStyle, climate: Climate) -> Self {
        Self {
            explore: Explore::default(),
            finder: None,
            keys_shown: false,
            almanac: None,
            style,
            climate,
            weather: 0,
            start_time: time,
            said: (HINT.to_owned(), HINT_S),
            seen: (String::new(), f64::INFINITY),
        }
    }

    /// The kind of map the ground is drawn as.
    pub fn style(&self) -> MapStyle {
        self.style
    }

    /// Keeps the first hint for when whoever reads a list has done so.
    pub fn hold_hint(&mut self) {
        if self.said.0 == HINT {
            self.said.1 = HINT_S;
        }
    }

    /// Whether the keys are for a list or a name now.
    pub fn is_busy(&self) -> bool {
        self.finder.is_some() || self.keys_shown || self.almanac.is_some()
    }

    /// Whether the camera is on its way somewhere by itself.
    pub fn is_flying(&self) -> bool {
        self.explore.is_flying()
    }

    /// Opens the search for a place.
    pub fn find(&mut self) {
        self.keys_shown = false;
        self.finder = Some(Finder::default());
    }

    /// The camera goes on with its flight, with no say from the player.
    pub fn go_on(&mut self, elapsed_s: f64, camera: &mut FlyCamera, sight: &Sight<'_>) {
        self.explore.step(&[], elapsed_s, camera, sight);
    }

    /// Flies up from where somebody stepped out of the world.
    pub fn step_out(
        &mut self,
        from: CameraPose,
        at: Geodetic,
        sky: &mut SkyLayer,
        sight: &Sight<'_>,
    ) {
        self.finder = None;
        self.keys_shown = false;
        self.almanac = None;
        // The moment stays as it was in the world, and the weather is again the one chosen
        // out here, so that a mist down there does not hide the ground from above.
        let kind = self.held_weather();
        sky.set_weather(kind.map(|_| weather_at(&self.climate, sky.time(), kind, at.to_ecef())));
        let to = look_at(at, LEAVES_TO_M, from.heading_rad, sight);
        self.explore.fly(from, to, sight.ground_m);
        self.say("You look at the world from outside. Enter steps in again");
    }

    fn say(&mut self, words: &str) {
        self.said = (words.to_owned(), SAID_S);
    }

    /// One frame of looking round. `busy` is whether the keys are for something else.
    pub fn step(
        &mut self,
        context: &mut ClientContext<'_>,
        world: World<'_>,
        sight: &Sight<'_>,
        busy: bool,
    ) -> Roamed {
        let World {
            camera,
            sky,
            atlas,
            pins,
            shops,
            built,
        } = world;
        let mut roamed = Roamed::default();
        let elapsed_s = context.elapsed_seconds;
        self.said.1 = (self.said.1 - elapsed_s.max(0.0)).max(0.0);
        self.seen.1 += elapsed_s.max(0.0);
        let was_flying = self.explore.is_flying();
        let mut input = Vec::with_capacity(context.input.len());
        for event in context.input {
            let InputEvent::Key { key, pressed: true } = *event else {
                input.push(*event);
                continue;
            };
            if busy {
                continue;
            }
            if let Some(finder) = &mut self.finder {
                match finder.press(key) {
                    Found::Nothing => {
                        if !matches!(key, Key::ArrowUp | Key::ArrowDown) {
                            finder.choose_first();
                        }
                        let eye = camera.pose().position;
                        finder.look(eye, atlas, pins, shops.iter().copied());
                    }
                    Found::Closed => self.finder = None,
                    Found::Goal(goal) => {
                        self.finder = None;
                        let to = goal.view(sight);
                        self.explore.fly(camera.pose(), to, sight.ground_m);
                        self.say(&format!("Flying to {}", goal.name));
                        context.ports.telemetry.log(
                            ow_port_telemetry::Severity::Info,
                            "earth_viewer",
                            &format!("map: flying to {}", goal.name),
                        );
                    }
                }
                continue;
            }
            if std::mem::take(&mut self.keys_shown) {
                continue;
            }
            if self.almanac.is_some() {
                let (_, hours) = local_date(sky.time(), camera.pose().position.longitude_deg());
                match almanac::press(key, hours) {
                    Some(Turned::Close) => self.almanac = None,
                    Some(turned) => self.turn_to(turned, sky, camera),
                    None => {}
                }
                continue;
            }
            match key {
                Key::Y => self.almanac = Some(Vec::new()),
                Key::T => self.find(),
                Key::H => self.keys_shown = true,
                Key::N | Key::R => self.turn(key == Key::N, camera, sight),
                Key::B => {
                    self.style = self.style.next();
                    self.say(&format!("Map: {}", self.style.name()));
                }
                Key::Comma => self.pass(sky, -HOUR_S, camera),
                Key::Period => self.pass(sky, HOUR_S, camera),
                Key::BracketLeft => self.turn_to(Turned::Months(-1), sky, camera),
                Key::BracketRight => self.turn_to(Turned::Months(1), sky, camera),
                Key::Slash => self.turn_to(Turned::First, sky, camera),
                Key::C => self.turn_to(Turned::Weather, sky, camera),
                Key::Enter => {
                    roamed.enters = self.enter(context.door(), sky, camera, (atlas, built), sight)
                }
                // It led out of the world just now, and that flight goes on.
                Key::Z => {}
                _ => input.push(*event),
            }
        }
        if let Some(finder) = &self.finder {
            context.spell(Spelling::Finding, Alphabet::LatinAlone);
            // While a name is spelled its letters do not fly the camera.
            context.show_list(&finder.lines());
        } else if self.almanac.is_some() {
            let pose = camera.pose().position;
            let longitude_deg = pose.longitude_deg();
            let lines = almanac::lines(
                &moment_words(sky.time(), longitude_deg),
                local_date(sky.time(), longitude_deg),
                pose.latitude_rad < 0.0,
                self.weather_words(),
            );
            context.show_list(&lines);
            self.almanac = Some(lines);
        } else if self.keys_shown {
            context.show_list(&KEYS.map(str::to_owned));
        }
        roamed.left = self.explore.step(&input, elapsed_s, camera, sight);
        if was_flying || self.explore.is_flying() {
            // The camera's own keys and wheel wait until it is there.
            roamed
                .left
                .retain(|event| !matches!(event, InputEvent::Scroll { .. }));
        }
        // The weather is that of where the eye has come to: over low cloud it is clear.
        if let Some(kind) = self.held_weather() {
            sky.set_weather(Some(weather_at(
                &self.climate,
                sky.time(),
                Some(kind),
                camera.eye(),
            )));
        }
        if self.seen.1 > LOOK_EVERY_S {
            self.seen = (Self::about(camera, atlas, sight), 0.0);
        }
        roamed
    }

    /// The weather that is held, if one is.
    fn held_weather(&self) -> Option<WeatherKind> {
        WEATHERS.get(self.weather).copied().flatten()
    }

    fn weather_words(&self) -> &'static str {
        self.held_weather()
            .map_or("as it comes", WeatherKind::words)
    }

    /// The list of the season and the weather, while it is open.
    pub fn almanac(&self) -> Option<Vec<String>> {
        self.almanac.clone().filter(|lines| !lines.is_empty())
    }

    /// Goes to another moment or another weather.
    fn turn_to(&mut self, turned: Turned, sky: &mut SkyLayer, camera: &FlyCamera) {
        match turned {
            Turned::Months(months) => {
                let (date, _) = local_date(sky.time(), camera.pose().position.longitude_deg());
                let days = almanac::months_on(date, months);
                self.pass(sky, days as f64 * DAY_S, camera);
            }
            Turned::Seconds(seconds) => self.pass(sky, seconds, camera),
            Turned::Weather => {
                self.weather = (self.weather + 1) % WEATHERS.len();
                if self.held_weather().is_none() {
                    sky.set_weather(None);
                }
                self.say(&format!("Weather: {}", self.weather_words()));
            }
            Turned::First => {
                sky.set_time(self.start_time);
                sky.set_weather(None);
                self.weather = 0;
                self.say("The moment and the weather are as they were");
            }
            Turned::Close => self.almanac = None,
        }
    }

    /// Moves the clock by so many seconds.
    fn pass(&mut self, sky: &mut SkyLayer, seconds: f64, camera: &FlyCamera) {
        let time = sky.time().plus_seconds(seconds);
        sky.set_time(time);
        let kind = self.held_weather();
        if kind.is_some() {
            sky.set_weather(Some(weather_at(&self.climate, time, kind, camera.eye())));
        }
        self.say(&moment_words(time, camera.pose().position.longitude_deg()));
    }

    /// The place on the ground in the middle of the view.
    fn middle(camera: &FlyCamera, sight: &Sight<'_>) -> Option<Geodetic> {
        ground_at(camera.eye(), camera.pose().forward(), sight.ground_m)
    }

    /// Turns the view until north is up, or until it looks straight down.
    fn turn(&mut self, north: bool, camera: &FlyCamera, sight: &Sight<'_>) {
        if sight.is_map {
            return;
        }
        let pose = camera.pose();
        let to = match Self::middle(camera, sight) {
            Some(middle) if north => orbited(&pose, middle, -pose.heading_rad, 0.0),
            Some(middle) => orbited(&pose, middle, 0.0, -std::f64::consts::PI),
            None => CameraPose {
                heading_rad: if north { 0.0 } else { pose.heading_rad },
                pitch_rad: if north { pose.pitch_rad } else { -1.5 },
                ..pose
            },
        };
        self.explore.fly(pose, to, sight.ground_m);
    }

    /// Where the player steps in, if they can where they look.
    fn enter(
        &mut self,
        door: DoorStands,
        sky: &SkyLayer,
        camera: &FlyCamera,
        (atlas, built): (&AtlasLayer, Option<&BuiltLayer>),
        sight: &Sight<'_>,
    ) -> Option<Entry> {
        if door != DoorStands::Outside {
            return None;
        }
        let pose = camera.pose();
        let (latitude, longitude) = (pose.position.latitude_rad, pose.position.longitude_rad);
        let under_m = (sight.ground_m)(latitude, longitude).unwrap_or(0.0);
        let is_here = pose.position.height_m - under_m < ENTERS_HERE_BELOW_M
            && pose.pitch_rad > LOOKS_AHEAD_RAD;
        let at = if is_here {
            Some(Geodetic::new(latitude, longitude, under_m))
        } else {
            Self::middle(camera, sight)
        };
        let Some(at) = at else {
            self.say("Look at the ground where you want to step in");
            return None;
        };
        if atlas.area_at(at).is_none() {
            let areas = atlas.atlas().map_or(&[][..], |atlas| &atlas.areas);
            let names: Vec<&str> = areas.iter().map(|area| area.name.as_str()).collect();
            self.say(&if names.is_empty() {
                "Nothing of this world is built in full".to_owned()
            } else {
                format!(
                    "You can step in where the blue line runs: {}",
                    names.join(", ")
                )
            });
            return None;
        }
        if at.height_m < DRY_FROM_M {
            self.say("That is water. Look at dry land to step in");
            return None;
        }
        // Beside the nearest street, and not in a yard or on a roof.
        let street = built.filter(|_| !is_here).and_then(|built| {
            let around = GeoRect::around(at, STREET_WITHIN_M);
            beside_street(built.roads_around(around), at, pose.heading_rad)
        });
        let (at, heading_rad) = street.unwrap_or((at, pose.heading_rad));
        Some(self.enter_at(at, heading_rad, sky, camera, sight))
    }

    /// Goes to where the player steps in, facing a compass direction in radians.
    pub fn enter_at(
        &mut self,
        at: Geodetic,
        heading_rad: f64,
        sky: &SkyLayer,
        camera: &FlyCamera,
        sight: &Sight<'_>,
    ) -> Entry {
        let to = look_at(at, ENTERS_FROM_M, heading_rad, sight);
        self.explore.fly(camera.pose(), to, sight.ground_m);
        self.say("Stepping into the world");
        Entry {
            as_left: false,
            latitude_rad: at.latitude_rad,
            longitude_rad: at.longitude_rad,
            heading_rad,
            world_seconds: sky.time().unix_seconds,
            weather: self.held_weather(),
        }
    }

    /// What the view is of, in words.
    fn about(camera: &FlyCamera, atlas: &AtlasLayer, sight: &Sight<'_>) -> String {
        let eye = camera.pose().position;
        let under_m = (sight.ground_m)(eye.latitude_rad, eye.longitude_rad).unwrap_or(0.0);
        let up = format!("Eye {} up", far((eye.height_m - under_m.max(0.0)).max(0.0)));
        let Some(at) = Self::middle(camera, sight) else {
            return up;
        };
        let side = |deg: f64, plus: char, minus: char| {
            format!("{:.4} {}", deg.abs(), if deg < 0.0 { minus } else { plus })
        };
        let mut parts = Vec::new();
        parts.extend(atlas.whereabouts(at));
        parts.push(format!(
            "{} {}",
            side(at.latitude_deg(), 'N', 'S'),
            side(at.longitude_deg(), 'E', 'W')
        ));
        if at.height_m > 0.0 {
            parts.push(format!("Ground {}", far(at.height_m)));
        }
        parts.push(up);
        parts.join("   ")
    }

    /// The list that is open, if one is.
    pub fn list(&self) -> Option<Vec<String>> {
        match &self.finder {
            Some(finder) => Some(finder.lines()),
            None => self.keys_shown.then(|| KEYS.map(str::to_owned).to_vec()),
        }
    }

    /// Where lines of its own are on a screen, as their left, top, right and bottom edges in
    /// logical pixels, so that names keep out of their way.
    pub fn covered(&self, viewport: Viewport) -> Vec<[f32; 4]> {
        let scale = viewport.scale_factor.max(0.1);
        let wide = viewport.width_px as f32 / scale;
        let high = viewport.height_px as f32 / scale;
        // What the map is made from is told along the lower edge.
        let mut covered = vec![[0.0, high - CREDITS_PX, wide, high]];
        if !self.seen.0.is_empty() {
            let left = wide - 2.0 * MARGIN_PX - width_px(&self.seen.0, LINE_PX);
            covered.push([left, 0.0, wide, MARGIN_PX + 1.5 * LINE_PX]);
        }
        if self.said.1 > 0.0 {
            let half = width_px(&self.said.0, TEXT_PX) / 2.0;
            let bottom = high - SAID_ABOVE_PX;
            let top = bottom - 1.5 * TEXT_PX;
            covered.push([wide / 2.0 - half, top, wide / 2.0 + half, bottom]);
        }
        covered
    }

    /// What is said over the view.
    pub fn widgets(&self, is_plain: bool) -> Vec<PlacedWidget> {
        let text = |anchor, offset_px, text: &str, size_px| PlacedWidget {
            anchor,
            offset_px,
            widget: Widget::Text {
                text: text.to_owned(),
                size_px,
                color: LINE_COLOR,
            },
        };
        let mut widgets = Vec::new();
        let waits = is_plain && self.said.0 == HINT;
        if self.said.1 > 0.0 && !self.is_busy() && !waits {
            widgets.push(text(
                Anchor::BottomCenter,
                [-width_px(&self.said.0, TEXT_PX) / 2.0, -SAID_ABOVE_PX],
                &self.said.0,
                TEXT_PX,
            ));
        }
        if !self.seen.0.is_empty() && !is_plain {
            widgets.push(text(
                Anchor::TopRight,
                [-MARGIN_PX, MARGIN_PX],
                &self.seen.0,
                LINE_PX,
            ));
        }
        widgets
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_is_told_by_the_sun_of_the_place() {
        let time = WorldTime::from_utc(2024, 9, 4, 20, 30, 0.0);
        assert_eq!(moment_words(time, -118.5), "12:36 by the sun, 2024-09-04");
        assert_eq!(moment_words(time, 139.7), "05:48 by the sun, 2024-09-05");
    }

    #[test]
    fn rain_is_wet_and_the_weather_of_the_day_follows_the_climate() {
        let time = WorldTime::from_utc(2024, 9, 4, 20, 30, 0.0);
        let pier = Geodetic::from_degrees(34.0086, -118.4986, 5.0).to_ecef();
        let climate = Climate::sample();
        assert!(weather_at(&climate, time, Some(WeatherKind::Rain), pier).rain_mm_h > 0.5);
        assert_eq!(weather_at(&climate, time, None, pier).rain_mm_h, 0.0);
    }

    #[test]
    fn whoever_steps_in_stands_at_the_side_of_the_nearest_street() {
        let at = Geodetic::from_degrees(34.0, -118.5, 20.0);
        // A street that runs east, 40 m to the south, and a path that is nearer.
        let road = |south_m: f64, kind: RoadKind| Road {
            points: [-118.501, -118.499]
                .map(|longitude_deg| RoadPoint {
                    point: ow_built::GeoPoint {
                        latitude_deg: 34.0 - (south_m / MEAN_RADIUS_M).to_degrees(),
                        longitude_deg,
                    },
                    height_m: 20.0,
                })
                .to_vec(),
            width_m: 10.0,
            kind,
            one_way: false,
            trains: ow_built::Trains::None,
            bridges: Vec::new(),
            ..Road::default()
        };
        let roads = [road(40.0, RoadKind::Residential), road(5.0, RoadKind::Path)];
        let (stand, heading) = beside_street(roads.iter(), at, -1.0).unwrap();
        let south_m = (at.latitude_rad - stand.latitude_rad) * MEAN_RADIUS_M;
        assert!(
            (south_m - (40.0 - roads[0].reaches_m() + WITHIN_PAVING_M)).abs() < 0.1,
            "{south_m}"
        );
        assert!((stand.longitude_deg() + 118.5).abs() < 1e-6);
        assert!((heading + PI / 2.0).abs() < 1e-6, "west, as they looked");
        let far = [road(400.0, RoadKind::Residential)];
        assert!(beside_street(far.iter(), at, 0.0).is_none());
    }

    #[test]
    fn heights_are_told_as_finely_as_they_matter() {
        assert_eq!(far(37.2), "37 m");
        assert_eq!(far(1_260.0), "1.3 km");
        assert_eq!(far(12_345_678.0), "12346 km");
    }
}
