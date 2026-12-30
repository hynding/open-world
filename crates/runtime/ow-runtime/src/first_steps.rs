//! The first steps of a new player: one thing at a time to try, each done by doing it.
//!
//! They are the player's own and not the game's. What somebody has learnt is kept with their
//! settings and goes with them into any world, on any server. Nothing waits for them: a step
//! that is done before it was asked for is done, and one that is no use here can be left out.

use crate::devices::Device;
use crate::doable::named;
use ow_port_platform::Key;
use ow_session::{PlayerActivity, PlayerStatus};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// How long a step that was just done stays on the screen before the next, in seconds.
const DONE_SHOWN_S: f64 = 1.5;
/// Faster than this on foot is running, in metres per second: walking there is no faster.
const RUNS_FROM_M_S: f32 = 4.3;
/// What the lists on a phone begin with.
const PHONE: &str = "Phone,";

/// Something to try.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum FirstStep {
    /// Looking around.
    Look,
    /// Walking.
    Walk,
    /// Running.
    Run,
    /// Jumping.
    Jump,
    /// Driving something along.
    Drive,
    /// Getting out of it.
    GetOut,
    /// Opening the menu.
    Menu,
    /// Opening the map.
    Map,
    /// Taking a picture.
    Picture,
    /// Swimming.
    Swim,
    /// Going on a fairground ride.
    Fairground,
    /// Flying with something on one's back.
    Fly,
    /// Buying something over a counter.
    Buy,
    /// Taking the phone out.
    Phone,
}

impl FirstStep {
    /// Every step, in the order they are asked for: what everything else needs, then what
    /// the beach and the pier have, then the town.
    pub(crate) const ALL: [Self; 14] = [
        Self::Look,
        Self::Walk,
        Self::Run,
        Self::Jump,
        Self::Drive,
        Self::GetOut,
        Self::Menu,
        Self::Map,
        Self::Picture,
        Self::Swim,
        Self::Fairground,
        Self::Fly,
        Self::Buy,
        Self::Phone,
    ];

    /// The word it is kept by.
    fn word(self) -> &'static str {
        match self {
            Self::Look => "look",
            Self::Walk => "walk",
            Self::Run => "run",
            Self::Jump => "jump",
            Self::Drive => "drive",
            Self::GetOut => "get_out",
            Self::Menu => "menu",
            Self::Map => "map",
            Self::Picture => "picture",
            Self::Swim => "swim",
            Self::Fairground => "fairground",
            Self::Fly => "fly",
            Self::Buy => "buy",
            Self::Phone => "phone",
        }
    }

    /// How much of it is enough: radians for looking, metres for getting along, seconds for
    /// what is kept up, and once for the rest.
    fn enough(self) -> f64 {
        match self {
            Self::Look => 1.2,
            Self::Walk => 10.0,
            Self::Run | Self::Fairground => 2.0,
            Self::Swim => 6.0,
            Self::Fly => 3.0,
            Self::Drive => 120.0,
            _ => 1.0,
        }
    }

    /// What the player is asked to do, with what they do it with. `name` is what their
    /// device calls the control behind a key. On a touch screen the side to walk with is the
    /// left, and the right for the left hand (`left_handed`); the other is to look with.
    pub(crate) fn words(
        self,
        activity: PlayerActivity,
        device: Device,
        left_handed: bool,
        name: &dyn Fn(Key) -> Option<String>,
    ) -> String {
        // A button on a screen may say what is to be done by itself.
        let with = |words: &str, keys: &[Key]| match named(keys, name) {
            Some(control) if control != words => format!("{words}: {control}"),
            _ => words.to_owned(),
        };
        match self {
            Self::Look => match device {
                Device::Keyboard => "Click, then look around with the mouse",
                Device::Gamepad => "Look around with the right stick",
                Device::Touch if left_handed => "Drag on the left side to look around",
                Device::Touch => "Drag on the right side to look around",
            }
            .to_owned(),
            Self::Walk if device == Device::Touch && left_handed => {
                "Drag on the right side to walk".to_owned()
            }
            Self::Walk if device == Device::Touch => "Drag on the left side to walk".to_owned(),
            Self::Run if device == Device::Touch => "Drag farther there to run".to_owned(),
            Self::Walk => with("Walk a little way", &[Key::W, Key::A, Key::S, Key::D]),
            Self::Run => with("Hold this as you walk to run", &[Key::ShiftLeft]),
            Self::Jump => with("Jump", &[Key::Space]),
            Self::Drive if drives(activity) => format!(
                "{}. {}",
                with("Go and brake", &[Key::W, Key::S]),
                with("Steer", &[Key::A, Key::D])
            ),
            Self::Drive => with("Go up to a car or a motorcycle and get in", &[Key::E]),
            Self::GetOut if drives(activity) => with("Stop and get out", &[Key::E]),
            Self::GetOut => "Get in and out of something once more".to_owned(),
            Self::Menu => with("Open the menu, which leads to everything", &[Key::Escape]),
            Self::Map => with("Open the map, and close it again", &[Key::M]),
            Self::Picture => with("Take a picture of what you see", &[Key::P]),
            Self::Swim => "Go down to the sea and swim".to_owned(),
            Self::Fairground => with("Go on a ride at the pier. At its foot", &[Key::E]),
            Self::Fly if activity == PlayerActivity::Jetpack => {
                with("Hold this to go up", &[Key::Space])
            }
            Self::Fly => with("Put on your jetpack", &[Key::F]),
            Self::Buy => with("Buy something in a shop. At the counter", &[Key::E]),
            Self::Phone => with("Take out your phone, with jobs, cabs and news", &[Key::N]),
        }
    }
}

/// Whether somebody is at the wheel or the handlebars of something on a road.
fn drives(activity: PlayerActivity) -> bool {
    matches!(activity, PlayerActivity::Driving | PlayerActivity::Riding)
}

/// How far a player has come with them, kept with their settings.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FirstSteps {
    /// Whether they are being asked for.
    is_on: bool,
    /// Whether the player has said if they want them.
    is_answered: bool,
    /// Those that are done or were left out.
    done: BTreeSet<FirstStep>,
}

impl FirstSteps {
    /// Whether they are being asked for.
    pub fn is_on(&self) -> bool {
        self.is_on
    }

    /// Whether the player has said if they want them.
    pub fn is_answered(&self) -> bool {
        self.is_answered
    }

    /// Goes on with them, or from the first again when all were done.
    pub(crate) fn begin(&mut self) {
        if self.first_open().is_none() {
            self.done.clear();
        }
        self.is_on = true;
        self.is_answered = true;
    }

    /// Asks for no more of them.
    pub(crate) fn stop(&mut self) {
        self.is_on = false;
        self.is_answered = true;
    }

    fn first_open(&self) -> Option<FirstStep> {
        FirstStep::ALL
            .into_iter()
            .find(|step| !self.done.contains(step))
    }

    /// The step that is asked for now.
    pub(crate) fn now(&self) -> Option<FirstStep> {
        self.first_open().filter(|_| self.is_on)
    }

    /// Takes a step as done. After the last there are none to ask for.
    pub(crate) fn finish(&mut self, step: FirstStep) {
        self.done.insert(step);
        if self.first_open().is_none() {
            self.is_on = false;
        }
    }

    /// Writes them among settings, a name and a value to a line.
    pub(crate) fn write(&self, text: &mut String) {
        if self.is_answered {
            let _ = writeln!(text, "first_steps {}", u32::from(self.is_on));
        }
        for step in &self.done {
            let _ = writeln!(text, "first_step {}", step.word());
        }
    }

    /// Reads a line written by [`FirstSteps::write`]. Returns whether it was one.
    pub(crate) fn read(&mut self, name: &str, value: &str) -> bool {
        let value = value.trim();
        match name {
            "first_steps" => {
                self.is_on = value == "1";
                self.is_answered = true;
            }
            "first_step" => {
                let step = FirstStep::ALL.into_iter().find(|step| step.word() == value);
                self.done.extend(step);
            }
            _ => return false,
        }
        true
    }
}

/// What a player is seen to do in one frame.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Seen<'a> {
    /// The seconds since the frame before.
    pub(crate) elapsed_s: f64,
    /// What the server says of them.
    pub(crate) status: &'a PlayerStatus,
    /// The compass direction they look in, in radians.
    pub(crate) looks_rad: f64,
    /// Whether the menu is open.
    pub(crate) menu_open: bool,
    /// Whether the map is.
    pub(crate) map_open: bool,
    /// Whether they are taking pictures.
    pub(crate) pictures: bool,
}

/// What of the frame before is held against the next.
#[derive(Debug, Clone, Copy)]
struct Before {
    looks_rad: f64,
    landings: u32,
    money_cents: i64,
    list_open: bool,
    drove: bool,
}

/// The step that is on the screen.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Shown {
    /// What the player is asked to do.
    pub(crate) step: FirstStep,
    /// How much of it is done, 0 to 1.
    pub(crate) progress: f32,
    /// Which it is, counted from 1.
    pub(crate) number: u16,
}

/// Watches somebody take their first steps.
#[derive(Debug, Default)]
pub(crate) struct Watch {
    before: Option<Before>,
    /// How much of each step was done, in the order of [`FirstStep::ALL`].
    came: [f64; FirstStep::ALL.len()],
    /// The step that was just done, and for how many more seconds it is shown.
    just_done: Option<(FirstStep, f64)>,
}

impl Watch {
    /// Takes in what the player does, and which steps that was. Returns the step they were
    /// asked for, if they have just done it.
    pub(crate) fn look(&mut self, seen: &Seen<'_>, steps: &mut FirstSteps) -> Option<FirstStep> {
        let elapsed_s = seen.elapsed_s.max(0.0);
        self.just_done = self
            .just_done
            .map(|(step, left_s)| (step, left_s - elapsed_s))
            .filter(|(_, left_s)| *left_s > 0.0);
        let asked = steps.now()?;
        let status = seen.status;
        if status.activity == PlayerActivity::Waiting {
            self.before = None;
            return None;
        }
        let now = Before {
            looks_rad: seen.looks_rad,
            landings: status.landings,
            money_cents: status.money_cents,
            list_open: !status.panel.is_empty(),
            drove: drives(status.activity),
        };
        let before = self.before.replace(now)?;
        for (step, came) in FirstStep::ALL.into_iter().zip(&mut self.came) {
            *came += done_of(step, seen, &before);
        }
        for (step, came) in FirstStep::ALL.into_iter().zip(&self.came) {
            if *came >= step.enough() {
                steps.finish(step);
            }
        }
        (steps.now() != Some(asked)).then(|| {
            self.just_done = Some((asked, DONE_SHOWN_S));
            asked
        })
    }

    /// What is to be shown, if anything is.
    pub(crate) fn shown(&self, steps: &FirstSteps) -> Option<Shown> {
        let (step, is_done) = match self.just_done {
            Some((step, _)) => (step, true),
            None => (steps.now()?, false),
        };
        let place = FirstStep::ALL.iter().position(|one| *one == step)?;
        let progress = if is_done {
            1.0
        } else {
            (self.came.get(place)? / step.enough()).clamp(0.0, 1.0) as f32
        };
        Some(Shown {
            step,
            progress,
            number: place as u16 + 1,
        })
    }

    /// Forgets what was seen, for somebody who begins with the steps anew.
    pub(crate) fn begin(&mut self) {
        *self = Self::default();
    }
}

/// How much of a step a frame was.
fn done_of(step: FirstStep, seen: &Seen<'_>, before: &Before) -> f64 {
    let status = seen.status;
    let (activity, elapsed_s) = (status.activity, seen.elapsed_s.max(0.0));
    let on_foot = activity == PlayerActivity::OnFoot;
    let went_m = f64::from(status.speed_m_s.abs()) * elapsed_s;
    let once = |is_done: bool| f64::from(u8::from(is_done));
    match step {
        FirstStep::Look if on_foot => {
            let turned = (seen.looks_rad - before.looks_rad).rem_euclid(std::f64::consts::TAU);
            turned.min(std::f64::consts::TAU - turned)
        }
        FirstStep::Walk if on_foot => went_m,
        FirstStep::Run if on_foot && status.speed_m_s > RUNS_FROM_M_S => elapsed_s,
        FirstStep::Jump => once(on_foot && status.landings != before.landings),
        FirstStep::Drive if drives(activity) => went_m,
        FirstStep::GetOut => once(on_foot && before.drove),
        FirstStep::Menu => once(seen.menu_open),
        FirstStep::Map => once(seen.map_open),
        FirstStep::Picture => once(seen.pictures),
        FirstStep::Swim
            if matches!(
                activity,
                PlayerActivity::Swimming | PlayerActivity::Diving | PlayerActivity::Surfing
            ) =>
        {
            went_m
        }
        FirstStep::Fairground
            if matches!(
                activity,
                PlayerActivity::OnWheel | PlayerActivity::OnCarousel | PlayerActivity::OnTrain
            ) =>
        {
            elapsed_s
        }
        FirstStep::Fly if activity.airborne() => elapsed_s,
        FirstStep::Buy => once(before.list_open && status.money_cents < before.money_cents),
        FirstStep::Phone => once(
            status
                .panel
                .first()
                .is_some_and(|heading| heading.starts_with(PHONE)),
        ),
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(activity: PlayerActivity, speed_m_s: f32) -> PlayerStatus {
        PlayerStatus {
            activity,
            speed_m_s,
            ..PlayerStatus::default()
        }
    }

    fn seen(status: &PlayerStatus) -> Seen<'_> {
        Seen {
            elapsed_s: 0.1,
            status,
            looks_rad: 0.0,
            menu_open: false,
            map_open: false,
            pictures: false,
        }
    }

    /// Has somebody do the same for so many tenths of a second, and gives the steps asked
    /// for that this was.
    fn goes_on(
        watch: &mut Watch,
        steps: &mut FirstSteps,
        status: &PlayerStatus,
        tenths: usize,
    ) -> Vec<FirstStep> {
        (0..tenths)
            .filter_map(|_| watch.look(&seen(status), steps))
            .collect()
    }

    #[test]
    fn steps_are_done_by_doing_them_in_any_order() {
        let (mut watch, mut steps) = (Watch::default(), FirstSteps::default());
        let on_foot = status(PlayerActivity::OnFoot, 0.0);
        // Nobody is asked for anything until they want to be.
        assert_eq!(watch.shown(&steps), None);
        assert_eq!(goes_on(&mut watch, &mut steps, &on_foot, 3), []);
        steps.begin();
        assert_eq!(steps.now(), Some(FirstStep::Look));
        // They walk first, which counts as well.
        let walks = status(PlayerActivity::OnFoot, 3.6);
        assert_eq!(goes_on(&mut watch, &mut steps, &walks, 40), []);
        for tenth in 0..30 {
            let looks = Seen {
                looks_rad: f64::from(tenth) * 0.1,
                ..seen(&on_foot)
            };
            watch.look(&looks, &mut steps);
        }
        assert_eq!(steps.now(), Some(FirstStep::Run));
        // Walking is not running.
        assert_eq!(goes_on(&mut watch, &mut steps, &walks, 40), []);
        let runs = status(PlayerActivity::OnFoot, 7.0);
        assert_eq!(goes_on(&mut watch, &mut steps, &runs, 40), [FirstStep::Run]);
        let jumped = PlayerStatus {
            landings: 1,
            ..on_foot.clone()
        };
        assert_eq!(
            goes_on(&mut watch, &mut steps, &jumped, 5),
            [FirstStep::Jump]
        );
        let drives = status(PlayerActivity::Riding, 12.0);
        assert_eq!(
            goes_on(&mut watch, &mut steps, &drives, 110),
            [FirstStep::Drive]
        );
        assert_eq!(
            goes_on(&mut watch, &mut steps, &on_foot, 2),
            [FirstStep::GetOut]
        );
        assert_eq!(steps.now(), Some(FirstStep::Menu));
    }

    #[test]
    fn a_step_that_is_done_stays_a_moment_and_the_last_ends_them() {
        let (mut watch, mut steps) = (Watch::default(), FirstSteps::default());
        for step in FirstStep::ALL {
            steps.finish(step);
        }
        assert_eq!((steps.is_on(), steps.now()), (false, None));
        // Whoever wants them again gets them all again.
        steps.begin();
        for step in &FirstStep::ALL[..13] {
            steps.finish(*step);
        }
        let on_foot = status(PlayerActivity::OnFoot, 0.0);
        goes_on(&mut watch, &mut steps, &on_foot, 2);
        let phone = PlayerStatus {
            panel: vec!["Phone, 12:36".to_owned(), String::new()],
            ..on_foot.clone()
        };
        assert_eq!(
            watch.look(&seen(&phone), &mut steps),
            Some(FirstStep::Phone)
        );
        let shown = watch.shown(&steps).unwrap();
        assert_eq!(
            (shown.step, shown.progress, shown.number),
            (FirstStep::Phone, 1.0, 14)
        );
        goes_on(&mut watch, &mut steps, &on_foot, 20);
        assert_eq!(watch.shown(&steps), None);
        assert!(!steps.is_on());
    }

    #[test]
    fn buying_is_paying_with_a_list_open() {
        let (mut watch, mut steps) = (Watch::default(), FirstSteps::default());
        steps.begin();
        let pays = |watch: &mut Watch, steps: &mut FirstSteps, panel: &[&str]| {
            for money_cents in [500, 400] {
                let status = PlayerStatus {
                    money_cents,
                    panel: panel.iter().map(|line| (*line).to_owned()).collect(),
                    ..status(PlayerActivity::OnFoot, 0.0)
                };
                watch.look(&seen(&status), steps);
            }
            steps.done.contains(&FirstStep::Buy)
        };
        assert!(!pays(&mut watch, &mut steps, &[]));
        assert!(pays(&mut watch, &mut steps, &["Shop", "Hats"]));
    }

    #[test]
    fn what_was_done_is_kept_and_strange_words_are_not() {
        let mut steps = FirstSteps::default();
        let mut text = String::new();
        steps.write(&mut text);
        assert_eq!(text, "", "nothing was asked yet");
        steps.begin();
        steps.finish(FirstStep::Walk);
        steps.finish(FirstStep::GetOut);
        steps.write(&mut text);
        let mut read = FirstSteps::default();
        for line in text.lines().chain(["first_step dance"]) {
            let (name, value) = line.split_once(' ').unwrap();
            assert!(read.read(name, value));
        }
        assert_eq!(read, steps);
        assert!(!read.read("contrast", "1"));
    }

    #[test]
    fn each_step_names_the_control_the_player_has() {
        let keys = |key: Key| Some(key.words().to_owned());
        let nothing = |_: Key| None;
        for step in FirstStep::ALL {
            for activity in [PlayerActivity::OnFoot, PlayerActivity::Driving] {
                for device in [Device::Keyboard, Device::Gamepad, Device::Touch] {
                    let words = step.words(activity, device, false, &nothing);
                    assert!(!words.is_empty() && !words.ends_with([':', '.']), "{words}");
                }
            }
        }
        let on_foot =
            FirstStep::Drive.words(PlayerActivity::OnFoot, Device::Keyboard, false, &keys);
        assert_eq!(on_foot, "Go up to a car or a motorcycle and get in: E");
        let driving =
            FirstStep::Drive.words(PlayerActivity::Driving, Device::Keyboard, false, &keys);
        assert_eq!(driving, "Go and brake: W and S. Steer: A and D");
    }
}
