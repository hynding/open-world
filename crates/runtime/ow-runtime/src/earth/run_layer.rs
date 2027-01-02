//! The player's own runs of a challenge over the world: the ghost they race, the run they
//! watch again, and the list to choose from.

use crate::play::runs::{Asked, RunMoment, Runs, RunsAsk};
use crate::play::{CameraRoom, PlayControls};
use crate::seats::sits_on;
use crate::settings::KeyMap;
use crate::{ClientContext, Device, Presenter};
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_platform::{InputEvent, Key};
use ow_port_render::RenderPort;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, NetId, PlayerStatus, Snapshot};

/// A ghost nearer to the player than this is not drawn, in metres: it would stand in them.
const NOT_WITHIN_M: f64 = 1.0;

/// The player's runs, as the viewer shows them.
pub(super) struct RunLayer {
    runs: Runs,
    ghost: Presenter,
    watched: Presenter,
    /// What of the run that is watched is seen now.
    seen: Option<RunMoment>,
    /// Whether the keys were for this in this frame.
    has_keys: bool,
}

impl Default for RunLayer {
    fn default() -> Self {
        Self {
            runs: Runs::default(),
            ghost: Presenter::of_ghosts(),
            watched: Presenter::new(),
            seen: None,
            has_keys: false,
        }
    }
}

/// The player's figure and whoever is on it with them.
fn own_figures(snapshot: &Snapshot, own: Option<NetId>) -> Vec<NetId> {
    let Some(own) = own else {
        return Vec::new();
    };
    let followed = snapshot.entities.iter().find(|entity| entity.id == own);
    let Some((
        on,
        Appearance::Figure {
            kind,
            size,
            ground_drop,
            ..
        },
    )) = followed.map(|entity| (&entity.transform, &entity.appearance))
    else {
        return vec![own];
    };
    let aboard = snapshot.entities.iter().filter(|entity| {
        entity.id != own
            && matches!(entity.appearance, Appearance::Figure { .. })
            && sits_on(&entity.transform, on, *kind, *size, *ground_drop)
    });
    std::iter::once(own)
        .chain(aboard.map(|entity| entity.id))
        .collect()
}

/// Which keys do what while a run is watched, for whoever plays with `device`. A touch screen
/// says so on its buttons.
fn hint(device: Device, keys: &KeyMap) -> String {
    let on = |key: Key| keys.key_for(key).words();
    match device {
        Device::Keyboard => format!(
            "{} stops it and goes on, {} and {} go back and ahead, {} leaves",
            on(Key::Space),
            on(Key::Q),
            on(Key::G),
            on(Key::U)
        ),
        Device::Gamepad => {
            "A stops it and goes on, LB and RB go back and ahead, B leaves".to_owned()
        }
        Device::Touch => String::new(),
    }
}

impl RunLayer {
    /// Opens the list of runs. `can_begin_again` is whether the player began the challenge and
    /// can begin it again. Returns false where there is no challenge that is timed.
    pub(super) fn open(&mut self, can_begin_again: bool) -> bool {
        self.runs.open(can_begin_again)
    }

    /// What was asked for in the list that is not about runs, once.
    pub(super) fn take_asked(&mut self) -> Option<RunsAsk> {
        self.runs.take_asked()
    }

    /// Follows the player's attempt and takes the keys that are for their runs. `busy` is
    /// whether the keys are for something else, and `can_begin_again` whether the player
    /// began the challenge and can begin it again. Returns something to tell the player.
    pub(super) fn step(
        &mut self,
        context: &mut ClientContext<'_>,
        busy: bool,
        can_begin_again: bool,
    ) -> Option<String> {
        self.has_keys = false;
        self.seen = None;
        let status = context.status?;
        let race = context.settings.race;
        let since_s = context.seconds_since_status(true);
        let snapshot = context.snapshot;
        self.runs
            .follow(status, snapshot, since_s, race, context.runs_store());
        let mut tell = self.runs.take_said().map(|said| {
            let key = context.settings.keys.key_for(Key::U).words();
            match context.device {
                _ if !said.finished => said.words,
                Device::Keyboard => format!("{} Press {key} to watch it.", said.words),
                Device::Touch => format!("{} Tap Runs to watch it.", said.words),
                Device::Gamepad => said.words,
            }
        });
        if let Some(problem) = self.runs.take_problem() {
            let words = format!("This run could not be kept: {problem}");
            context
                .ports
                .telemetry
                .log(Severity::Warning, "earth_viewer", &words);
            tell = Some(words);
        }

        let pressed = context.input.iter().filter_map(|event| match event {
            InputEvent::Key { key, pressed: true } => Some(*key),
            _ => None,
        });
        if self.runs.is_open() {
            self.has_keys = true;
            for key in pressed {
                self.runs.press(key, context.settings);
                if !self.runs.is_open() {
                    break;
                }
            }
        } else if let Some(watch) = &mut self.runs.watch {
            self.has_keys = true;
            let asked = watch.frame(context.input, context.steering, context.elapsed_seconds);
            if asked == Asked::Leave {
                self.runs.watch = None;
            }
        } else if !busy && status.panel.is_empty() && pressed.into_iter().any(|key| key == Key::U) {
            // Where there is no challenge the key is for finding one.
            self.has_keys = self.runs.open(can_begin_again);
        }
        for line in self.runs.take_news() {
            context.ports.telemetry.log(
                Severity::Info,
                "earth_viewer",
                &format!("challenge: {line}"),
            );
        }
        if self.runs.is_open() {
            context.show_list(&self.lines(context));
        } else if let Some(watch) = &self.runs.watch {
            self.seen = watch.moment();
            context.watch_run(own_figures(snapshot, status.follow));
        }
        tell
    }

    /// Forgets the attempt and what is watched, as the player leaves the world.
    pub(super) fn leave(&mut self) {
        self.runs = Runs::default();
        self.seen = None;
        self.has_keys = false;
    }

    /// Whether the keys were for the player's runs in this frame.
    pub(super) fn has_keys(&self) -> bool {
        self.has_keys
    }

    /// Whether the list of runs is open, or one of them is being watched.
    pub(super) fn is_up(&self) -> bool {
        self.runs.is_open() || self.runs.watch.is_some()
    }

    /// Whether a run is being watched.
    pub(super) fn is_watching(&self) -> bool {
        self.seen.is_some()
    }

    /// Whether a pointer button is held to look around in what is watched.
    pub(super) fn is_looking(&self) -> Option<bool> {
        let watch = self.runs.watch.as_ref()?;
        Some(watch.controls.is_looking())
    }

    /// The list of runs, when it is open.
    pub(super) fn list(&self, context: &ClientContext<'_>) -> Option<Vec<String>> {
        self.runs.is_open().then(|| self.lines(context))
    }

    fn lines(&self, context: &ClientContext<'_>) -> Vec<String> {
        let title = context
            .status
            .map_or("", |status| status.scenario_title.as_str());
        self.runs.lines(title, context.settings.race)
    }

    /// What the interface shows of the player while a run is watched.
    pub(super) fn told(&self, context: &ClientContext<'_>) -> Option<PlayerStatus> {
        let (watch, seen) = (self.runs.watch.as_ref()?, self.seen.as_ref()?);
        let hint = hint(context.device, &context.settings.keys);
        Some(watch.told(context.status?, seen, hint))
    }

    /// Where whoever is watched is, and which way the camera looks at them, as a compass
    /// heading in radians.
    pub(super) fn looked_at(&self) -> Option<(Geodetic, f64)> {
        let followed = self.seen.as_ref()?.followed()?;
        let watch = self.runs.watch.as_ref()?;
        let place = Geodetic::from_ecef(followed.transform.translation);
        Some((place, watch.controls.rig().heading_rad))
    }

    /// Where the camera stands to watch from, and its heading and pitch in radians.
    pub(super) fn view(&mut self, room: &CameraRoom<'_>) -> Option<(Geodetic, f64, f64)> {
        let seen = self.seen.as_ref()?;
        let followed = seen.followed()?;
        let controls: &mut PlayControls = &mut self.runs.watch.as_mut()?.controls;
        Some(controls.view(&followed.transform, seen.activity, room))
    }

    /// Draws the ghost, and whoever is watched, as seen from `eye` after `elapsed_s` seconds.
    pub(super) fn draw(&mut self, context: &mut ClientContext<'_>, eye: DVec3, elapsed_s: f64) {
        let own = context
            .status
            .and_then(|status| status.follow)
            .and_then(|own| {
                let entities = &context.snapshot.entities;
                entities.iter().find(|entity| entity.id == own)
            });
        let since_s = context.seconds_since_status(true);
        let ghost = self
            .runs
            .ghost(context.settings.race, since_s)
            .filter(|ghost| {
                let at = ghost.followed().map(|ghost| ghost.transform.translation);
                let own = own.map(|own| own.transform.translation);
                at.zip(own)
                    .is_none_or(|(at, own)| at.distance(own) > NOT_WITHIN_M)
            });
        let tick = context.snapshot.tick;
        let wind_rad = context
            .status
            .map_or(0.0, |status| status.weather.wind_from_rad());
        let render = context.ports.render.as_mut();
        let looks = (eye, elapsed_s, wind_rad, tick);
        let drawn = show(&mut self.ghost, ghost, looks, render)
            .and_then(|()| show(&mut self.watched, self.seen.clone(), looks, render));
        if let Err(error) = drawn {
            context.ports.telemetry.log(
                Severity::Error,
                "earth_viewer",
                &format!("a run is not drawn: {error}"),
            );
        }
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("challenge.ghost", self.ghost.drawn_count() as f64);
        telemetry.gauge("challenge.watched", self.watched.drawn_count() as f64);
    }
}

/// Draws a moment of a run, or nothing in its place.
fn show(
    presenter: &mut Presenter,
    moment: Option<RunMoment>,
    (eye, elapsed_s, wind_rad, tick): (DVec3, f64, f64, u64),
    render: &mut dyn RenderPort,
) -> Result<(), ow_port_render::RenderError> {
    if moment.is_none() && presenter.drawn_count() == 0 {
        return Ok(());
    }
    presenter.look_from(Some(eye), elapsed_s);
    presenter.blow_from(wind_rad);
    let entities = moment.map_or(Vec::new(), |moment| moment.entities);
    presenter.sync(&Snapshot { tick, entities }, render)
}
