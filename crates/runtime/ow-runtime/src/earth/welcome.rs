//! Receiving somebody who has just come: the list the game opens with, the first steps while
//! they are taken, and what there is to do in the world.

use crate::client::{ClientContext, DoorStands};
use crate::doable::way_word;
use crate::earth::flat_distance_m;
use crate::first_steps::{FirstStep, Seen, Watch};
use crate::settings::{OUTINGS_FIRST, Stands, Todo};
use ow_geo::Geodetic;
use ow_scenario::Scenario;
use ow_session::{PlayerActivity, PlayerStatus};

/// What the task of a player is called while they take their first steps.
pub(crate) const FIRST_STEPS: &str = "First steps";
/// How long somebody stands in a world they joined before they are asked if they want to be
/// shown round, in seconds.
const ASKED_AFTER_S: f64 = 2.0;
/// No way is shown to what is farther off than this, in metres: it is no walk.
const LEADS_WITHIN_M: f64 = 3_000.0;
/// The sea needs no way shown to it from within this, in metres: whoever stands on the beach
/// sees it, and the paths there go round.
const SEA_IN_SIGHT_M: f64 = 250.0;
/// The shop that is known to be easily walked into is gone to from within this, in metres,
/// and the nearest one from farther off.
const SHOP_WITHIN_M: f64 = 1_200.0;
/// How many of the things nearest by there are to do are offered first, and how many of
/// those farther off, so that somebody at the beach hears of the horses in the hills too.
const FARTHER: usize = 1;
const NEAREST: usize = OUTINGS_FIRST - FARTHER;
/// Whoever is within this of something, in metres, need not be led there.
const THERE_M: f64 = 40.0;

/// Something to do in the world, and where.
#[derive(Debug, Clone, PartialEq)]
pub struct Outing {
    /// What it is, in a few words.
    pub words: String,
    /// Where it is.
    pub at: Geodetic,
}

/// How new players are received.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Newcomers {
    /// Whether the session opens with the ways to begin, for whoever asked for nothing in
    /// particular when they started it.
    pub welcome: bool,
    /// Where somebody new steps into the world, and the compass direction they face there,
    /// in radians.
    pub start: Option<(Geodetic, f64)>,
    /// Where there are fairground rides, with what the place is called.
    pub fairground: Option<Outing>,
    /// Where one goes into the sea, with what the place is called.
    pub shore: Option<Outing>,
    /// A shop that is easily walked into, with what the place is called.
    pub shop: Option<Outing>,
    /// What else there is to do. Those that are worth going a long way for come first.
    pub outings: Vec<Outing>,
    /// The place where nothing counts and everything can be tried, as the text of its
    /// scenario, if the world has one.
    pub practice: Option<String>,
}

impl Newcomers {
    /// Whether the player is at the place to practise in, or `None` where there is none.
    pub(super) fn practice_stands(&self, context: &ClientContext<'_>) -> Option<Stands> {
        let place = Scenario::parse(self.practice.as_deref()?).ok()?;
        let attempt = context.status.and_then(|status| status.attempt.as_ref());
        Some(match attempt {
            Some(attempt) if attempt.chosen && attempt.id == place.id => Stands::On,
            _ => Stands::Off,
        })
    }

    /// What there is to do from a place: what is nearest, then some of what is farther off, then
    /// all the others, each with how far off it is in metres.
    fn near(&self, here: Geodetic) -> Vec<(&Outing, f64)> {
        let mut near: Vec<(&Outing, f64)> = self
            .fairground
            .iter()
            .chain(&self.shore)
            .chain(&self.shop)
            .chain(&self.outings)
            .map(|outing| (outing, flat_distance_m(here, outing.at)))
            .filter(|(_, far_m)| *far_m > THERE_M)
            .collect();
        // Of the things that are called the same, the nearest is enough.
        let all = near.clone();
        near.retain(|(outing, far_m)| {
            let nearer = |other: &(&Outing, f64)| other.0.words == outing.words && other.1 < *far_m;
            !all.iter().any(nearer)
        });
        let as_given = near.clone();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        let rest = near.split_off(NEAREST.min(near.len()));
        // The rides, the sea and the shops are what somebody new is led to anyway.
        let is_far = |one: &(&Outing, f64)| rest.contains(one) && self.outings.contains(one.0);
        near.extend(as_given.into_iter().filter(is_far).take(FARTHER));
        let others: Vec<_> = rest.into_iter().filter(|one| !near.contains(one)).collect();
        near.extend(others);
        near
    }
}

/// Receives the player, and watches their first steps.
#[derive(Debug, Default)]
pub(super) struct Welcome {
    watch: Watch,
    /// Whether the session has had its first frame.
    has_begun: bool,
    /// Whether the list of ways to begin was shown.
    is_shown: bool,
    /// How long the player has stood in a world they joined, in seconds.
    stood_s: f64,
    /// The step a way was last shown for, and what the place is called.
    led_for: Option<(FirstStep, String)>,
    /// What the player is offered to do, as the list has it.
    offered: Vec<Outing>,
}

impl Welcome {
    /// Whether it is time to show the ways to begin, which is once.
    pub(super) fn is_due(&mut self, context: &ClientContext<'_>, newcomers: &Newcomers) -> bool {
        if self.is_shown || !newcomers.welcome {
            return false;
        }
        let is_due = match context.status {
            // Somebody joined a world that others play in.
            Some(status) if context.door() == DoorStands::Shut => {
                let stands = status.activity == PlayerActivity::OnFoot && status.panel.is_empty();
                self.stood_s = if stands {
                    self.stood_s + context.real_seconds.max(0.0)
                } else {
                    0.0
                };
                self.stood_s > ASKED_AFTER_S && !context.settings.first_steps.is_answered()
            }
            // What was saved is known after the first frame.
            _ => {
                context.door() == DoorStands::Outside
                    && std::mem::replace(&mut self.has_begun, true)
            }
        };
        self.is_shown = is_due;
        is_due
    }

    /// What there is to do near a place, for a list.
    pub(super) fn todo(
        &mut self,
        context: &ClientContext<'_>,
        newcomers: &Newcomers,
        here: Option<Geodetic>,
    ) -> Todo {
        let practice = newcomers.practice_stands(context);
        let near = here.map_or(Vec::new(), |here| newcomers.near(here));
        self.offered = near.iter().map(|(outing, _)| (*outing).clone()).collect();
        Todo {
            steps: if context.settings.first_steps.is_on() {
                Stands::On
            } else {
                Stands::Off
            },
            practice,
            outings: near
                .into_iter()
                .map(|(outing, far_m)| format!("{}: {}", outing.words, far(far_m)))
                .collect(),
        }
    }

    /// One of the things that were offered, by its place in the list.
    pub(super) fn offered(&self, place: usize) -> Option<Outing> {
        self.offered.get(place).cloned()
    }

    /// Begins with the first steps, or goes on with them.
    pub(super) fn begin(&mut self, context: &mut ClientContext<'_>) {
        context.settings.first_steps.begin();
        self.watch.begin();
        self.led_for = None;
    }

    /// Leaves the step out that is asked for now.
    pub(super) fn leave_out(&mut self, context: &mut ClientContext<'_>) {
        if let Some(step) = context.settings.first_steps.now() {
            context.settings.first_steps.finish(step);
        }
    }

    /// Whether the player is taking first steps, which are to be shown: nothing else is
    /// asked of them.
    pub(super) fn is_guiding(&self, context: &ClientContext<'_>) -> bool {
        context
            .status
            .is_some_and(|status| status.scenario_text.is_empty() && status.scenario_step.1 == 0)
            && self.watch.shown(&context.settings.first_steps).is_some()
    }

    /// Whether the step that is asked for says how what the player is at goes, so that they
    /// need no hint for it.
    pub(super) fn shows_how(&self, context: &ClientContext<'_>, activity: PlayerActivity) -> bool {
        match activity {
            PlayerActivity::OnFoot => true,
            PlayerActivity::Driving | PlayerActivity::Riding => matches!(
                context.settings.first_steps.now(),
                Some(FirstStep::Drive | FirstStep::GetOut)
            ),
            _ => false,
        }
    }

    /// Takes in what the player does. Returns whether these were their last steps.
    pub(super) fn step(
        &mut self,
        context: &mut ClientContext<'_>,
        (looks_rad, menu_open, map_open, pictures): (f64, bool, bool, bool),
    ) -> bool {
        let Some(status) = context.status else {
            return false;
        };
        let steps = &mut context.settings.first_steps;
        let was_on = steps.is_on();
        let seen = Seen {
            elapsed_s: context.elapsed_seconds,
            status,
            looks_rad,
            menu_open,
            map_open,
            pictures,
        };
        let done = self.watch.look(&seen, steps);
        let is_last = was_on && !steps.is_on() && done.is_some();
        // Whoever has done it needs no hint for it.
        let known = match done {
            Some(FirstStep::Jump) => Some(PlayerActivity::OnFoot),
            Some(FirstStep::Drive) => Some(status.activity),
            _ => None,
        };
        if let Some(activity) = known {
            context.settings.hints_seen.insert(way_word(activity));
        }
        if let Some(done) = done {
            context.ports.telemetry.log(
                ow_port_telemetry::Severity::Info,
                "earth_viewer",
                &format!("play: first step done: {done:?}"),
            );
        }
        is_last
    }

    /// The place a way is to be shown to, once for each step that has one. `shop` finds
    /// the nearest shop.
    pub(super) fn leads_to(
        &mut self,
        context: &ClientContext<'_>,
        newcomers: &Newcomers,
        here: Geodetic,
        shop: &dyn Fn() -> Option<Outing>,
    ) -> Option<Outing> {
        if !self.is_guiding(context) {
            return None;
        }
        let step = context.settings.first_steps.now()?;
        if self.led_for.as_ref().is_some_and(|(led, _)| *led == step) {
            return None;
        }
        // The shops around may not be there yet: then they are asked for again.
        let place = match step {
            FirstStep::Swim => newcomers.shore.clone(),
            FirstStep::Fairground => newcomers.fairground.clone(),
            FirstStep::Buy => newcomers
                .shop
                .clone()
                .filter(|known| flat_distance_m(here, known.at) < SHOP_WITHIN_M)
                .or_else(shop),
            _ => None,
        }?;
        let from_m = if step == FirstStep::Swim {
            SEA_IN_SIGHT_M
        } else {
            THERE_M
        };
        let place = Some(place)
            .filter(|place| (from_m..LEADS_WITHIN_M).contains(&flat_distance_m(here, place.at)));
        let name = place
            .as_ref()
            .map_or(String::new(), |place| place.words.clone());
        self.led_for = Some((step, name));
        place
    }

    /// Whether a way that was shown for a step leads nowhere any more: the step is done.
    pub(super) fn is_past(&self, name: &str, context: &ClientContext<'_>) -> bool {
        self.led_for.as_ref().is_some_and(|(step, place)| {
            place == name && context.settings.first_steps.now() != Some(*step)
        })
    }

    /// What the player is told of themselves with the step they are at as their task, if
    /// they are taking first steps.
    pub(super) fn told(&self, context: &ClientContext<'_>) -> Option<PlayerStatus> {
        if !self.is_guiding(context) {
            return None;
        }
        let shown = self.watch.shown(&context.settings.first_steps)?;
        let status = context.status?;
        Some(PlayerStatus {
            scenario_title: FIRST_STEPS.to_owned(),
            scenario_text: shown.step.words(
                status.activity,
                context.device,
                context.settings.touch.left_handed,
                &|key| context.name_of(key),
            ),
            scenario_progress: shown.progress,
            scenario_step: (shown.number, FirstStep::ALL.len() as u16),
            ..status.clone()
        })
    }
}

/// How far off something is, in words.
fn far(metres: f64) -> String {
    if metres < 950.0 {
        format!("{:.0} m", (metres / 10.0).round() * 10.0)
    } else {
        format!("{:.1} km", metres / 1_000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outing(words: &str, latitude_deg: f64) -> Outing {
        Outing {
            words: words.to_owned(),
            at: Geodetic::from_degrees(latitude_deg, -118.5, 0.0),
        }
    }

    #[test]
    fn what_there_is_to_do_is_told_the_nearest_first_and_some_that_is_far() {
        let newcomers = Newcomers {
            fairground: Some(outing("Rides", 34.02)),
            shore: Some(outing("The sea", 34.001)),
            outings: [
                "Horses",
                "Aeroplane",
                "Shops",
                "Chess",
                "Rings",
                "Chess",
                "Here",
            ]
            .into_iter()
            .zip([34.5, 34.4, 34.04, 34.03, 34.05, 34.2, 34.0])
            .map(|(words, latitude_deg)| outing(words, latitude_deg))
            .collect(),
            ..Newcomers::default()
        };
        let near = newcomers.near(Geodetic::from_degrees(34.0, -118.5, 0.0));
        let words: Vec<&str> = near.iter().map(|(one, _)| one.words.as_str()).collect();
        let expected = [
            "The sea",
            "Horses",
            "Rides",
            "Chess",
            "Shops",
            "Rings",
            "Aeroplane",
        ];
        assert_eq!(words, expected);
        let told = (far(near[0].1), far(near[2].1));
        assert_eq!(told, ("110 m".to_owned(), "2.2 km".to_owned()));
    }
}
