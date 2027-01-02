//! Receiving somebody who has just come: the list the game opens with, the first steps while
//! they are taken, and what there is to do in the world.

use crate::client::{ClientContext, DoorStands};
use crate::doable::way_word;
use crate::earth::{ShopSign, flat_distance_m, seek};
use crate::first_steps::{FirstStep, Seen, Watch};
use crate::settings::{Offers, Stands, Todo};
use ow_geo::Geodetic;
use ow_scenario::Scenario;
use ow_session::{PlayerActivity, PlayerStatus};
use std::collections::BTreeSet;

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
/// Whoever is within this of something, in metres, need not be led there.
const THERE_M: f64 = 40.0;

/// What sort of thing something to do is, by which the list of them is cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutingKind {
    /// Somebody who needs the player, which begins a mission.
    Person,
    /// Something to ride, drive, sail or fly.
    Vehicle,
    /// The shore and what is in the sea.
    Shore,
    /// Anything else to see, to play or to try.
    #[default]
    Sight,
}

impl OutingKind {
    /// Every kind, in the order they are listed.
    pub const ALL: &[Self] = &[Self::Person, Self::Vehicle, Self::Shore, Self::Sight];

    /// What things of the kind are called together.
    pub fn words(self) -> &'static str {
        match self {
            Self::Person => "People who need you",
            Self::Vehicle => "To ride, drive, sail and fly",
            Self::Shore => "The shore and the sea",
            Self::Sight => "Games and sights",
        }
    }
}

/// Something to do in the world, and where.
#[derive(Debug, Clone, PartialEq)]
pub struct Outing {
    /// What it is, in a few words.
    pub words: String,
    /// Where it is.
    pub at: Geodetic,
    /// What sort of thing it is.
    pub kind: OutingKind,
}

impl Outing {
    /// Something of no kind in particular.
    pub fn new(words: &str, at: Geodetic) -> Self {
        Self {
            words: words.to_owned(),
            at,
            kind: OutingKind::default(),
        }
    }
}

/// A part of a larger world, such as a quarter of a city or a town beside it.
#[derive(Debug, Clone, PartialEq)]
pub struct District {
    /// What it is called.
    pub name: String,
    /// Its middle.
    pub middle: Geodetic,
    /// How far it reaches from there, in metres.
    pub reach_m: f64,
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
    /// What else there is to do.
    pub outings: Vec<Outing>,
    /// Places that can be found from wherever the player is, such as hospitals and stations.
    /// Shops and halls are found by the map around the player.
    pub places: Vec<ShopSign>,
    /// The parts of the world that have things to do of their own. A world of one place has
    /// none.
    pub districts: Vec<District>,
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

    /// Everything there is to do.
    pub(super) fn all(&self) -> impl Iterator<Item = &Outing> {
        self.fairground
            .iter()
            .chain(&self.shore)
            .chain(&self.shop)
            .chain(&self.outings)
    }

    /// The part of the world a place is in, by its number: the one whose middle is the nearest
    /// for how far it reaches, where two overlap.
    fn district_of(&self, at: Geodetic) -> Option<usize> {
        let share = |district: &District| {
            flat_distance_m(at, district.middle) / district.reach_m.max(f64::MIN_POSITIVE)
        };
        let shares = self.districts.iter().map(share).enumerate();
        shares
            .filter(|(_, share)| *share <= 1.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(number, _)| number)
    }

    /// What there is to do in each part of the world but the one a place is in, the nearest part
    /// first, with how far off its middle is in metres. Parts with nothing are left out.
    fn elsewhere(&self, here: Geodetic) -> Vec<(&District, f64, Vec<&Outing>)> {
        let own = self.district_of(here);
        let mut found: Vec<Vec<&Outing>> = vec![Vec::new(); self.districts.len()];
        for outing in self.all() {
            let district = self.district_of(outing.at);
            if let Some(there) = district.and_then(|number| found.get_mut(number))
                && there.iter().all(|other| other.words != outing.words)
            {
                there.push(outing);
            }
        }
        let parts = self.districts.iter().zip(found).enumerate();
        let mut parts: Vec<_> = parts
            .filter(|(number, (_, there))| Some(*number) != own && !there.is_empty())
            .map(|(_, (district, there))| (district, flat_distance_m(here, district.middle), there))
            .collect();
        parts.sort_by(|a, b| a.1.total_cmp(&b.1));
        parts
    }

    /// What there is to do from a place, the nearest first, each with how far off it is in
    /// metres. Of the things that are called the same, the nearest is enough.
    fn near(&self, here: Geodetic) -> Vec<(&Outing, f64)> {
        let all = self.all();
        let mut all: Vec<(&Outing, f64)> = all
            .map(|outing| (outing, flat_distance_m(here, outing.at)))
            .filter(|(_, far_m)| *far_m > THERE_M)
            .collect();
        all.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut told = BTreeSet::new();
        all.retain(|(outing, _)| told.insert(outing.words.as_str()));
        all
    }

    /// Everything that can be found by its name wherever the player is.
    pub(super) fn by_name(&self) -> impl Iterator<Item = ShopSign> {
        let outings = self.all().map(|outing| ShopSign {
            name: outing.words.clone(),
            at: outing.at,
            sort: None,
        });
        outings.chain(self.places.iter().cloned())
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
    /// The part of the world the player was in last, and those they were told of.
    district: Option<usize>,
    told_of: BTreeSet<usize>,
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

    /// Offers places to be led to, under what they are called together, and keeps what each
    /// number in the list means.
    fn offer(&mut self, words: String, places: impl Iterator<Item = (Outing, String)>) -> Offers {
        let places = places.map(|(outing, line)| {
            self.offered.push(outing);
            (self.offered.len() - 1, line)
        });
        Offers {
            words,
            places: places.collect(),
        }
    }

    /// What was found by a name that was typed, for a list: each place with its line.
    pub(super) fn found(&mut self, places: impl Iterator<Item = (Outing, String)>) -> Todo {
        self.offered.clear();
        let found = self.offer("What was found".to_owned(), places);
        Todo {
            found: vec![found],
            ..Todo::default()
        }
    }

    /// What there is to do near a place and which places there are, for the lists of them.
    /// `signs` are the shops and halls around, and `led_to` is where the player is led now.
    pub(super) fn todo<'a>(
        &mut self,
        context: &ClientContext<'_>,
        newcomers: &'a Newcomers,
        here: Option<Geodetic>,
        signs: impl Iterator<Item = &'a ShopSign>,
        led_to: Option<String>,
    ) -> Todo {
        self.offered.clear();
        let near = here.map_or(Vec::new(), |here| newcomers.near(here));
        let line = |(outing, far_m): &(&Outing, f64)| {
            let line = format!("{}: {}", outing.words, far(*far_m));
            ((*outing).clone(), line)
        };
        let mut kinds = Vec::new();
        for kind in OutingKind::ALL.iter().copied() {
            let of_kind = near.iter().filter(|(outing, _)| outing.kind == kind);
            kinds.push(self.offer(kind.words().to_owned(), of_kind.map(line)));
        }
        kinds.retain(|kind| !kind.places.is_empty());
        let mut parts = Vec::new();
        for (district, far_m, there) in here.map_or(Vec::new(), |here| newcomers.elsewhere(here)) {
            let words = format!("{}: {}", district.name, far(far_m));
            let there = there.into_iter();
            parts.push(self.offer(words, there.map(|it| (it.clone(), it.words.clone()))));
        }
        let mut places = Vec::new();
        if let Some(here) = here {
            for (words, there) in seek::by_sort(signs.chain(&newcomers.places), here) {
                let lines = there.iter().map(|(outing, far_m)| line(&(outing, *far_m)));
                places.push(self.offer(words.to_owned(), lines));
            }
        }
        Todo {
            steps: if context.settings.first_steps.is_on() {
                Stands::On
            } else {
                Stands::Off
            },
            practice: newcomers.practice_stands(context),
            kinds,
            parts,
            places,
            found: Vec::new(),
            topics: Vec::new(),
            led_to,
        }
    }

    /// What somebody is told who comes into a part of the world for the first time since they
    /// began to play: what it is called, and how much there is to do. Nothing of the part they
    /// began in.
    pub(super) fn arrives(&mut self, newcomers: &Newcomers, here: Geodetic) -> Option<String> {
        let district = newcomers.district_of(here)?;
        if self.district.replace(district) == Some(district) || !self.told_of.insert(district) {
            return None;
        }
        if self.told_of.len() == 1 {
            return None;
        }
        let name = &newcomers.districts.get(district)?.name;
        let there = newcomers.outings.iter();
        let there = there.filter(|outing| newcomers.district_of(outing.at) == Some(district));
        let words: BTreeSet<&str> = there.map(|outing| outing.words.as_str()).collect();
        (!words.is_empty()).then(|| format!("{name}. Things to do here: {}", words.len()))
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
pub(super) fn far(metres: f64) -> String {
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
        Outing::new(words, Geodetic::from_degrees(latitude_deg, -118.5, 0.0))
    }

    #[test]
    fn what_there_is_to_do_is_told_the_nearest_first_and_once() {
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
            "Rides",
            "Chess",
            "Shops",
            "Rings",
            "Aeroplane",
            "Horses",
        ];
        assert_eq!(words, expected);
        let told = (far(near[0].1), far(near[1].1));
        assert_eq!(told, ("110 m".to_owned(), "2.2 km".to_owned()));
    }

    /// Two parts of a world that overlap, 11 km apart, and what there is to do in them.
    fn two_parts() -> Newcomers {
        let district = |name: &str, latitude_deg: f64| District {
            name: name.to_owned(),
            middle: outing("", latitude_deg).at,
            reach_m: 7_000.0,
        };
        Newcomers {
            outings: vec![
                outing("Chess", 34.01),
                outing("Chess", 34.1),
                outing("Chess", 34.11),
                outing("Horses", 34.12),
                outing("Far from both", 35.0),
            ],
            districts: vec![district("Harbour", 34.0), district("Hills", 34.1)],
            ..Newcomers::default()
        }
    }

    #[test]
    fn other_parts_of_the_world_have_what_there_is_to_do_there() {
        let newcomers = two_parts();
        let here = Geodetic::from_degrees(34.0, -118.5, 0.0);
        let parts = newcomers.elsewhere(here);
        assert_eq!(parts.len(), 1);
        let (district, far_m, there) = &parts[0];
        assert_eq!(district.name, "Hills");
        assert!((11_000.0..11_200.0).contains(far_m));
        let words: Vec<&str> = there.iter().map(|one| one.words.as_str()).collect();
        assert_eq!(words, ["Chess", "Horses"]);
        // From outside of both there are two, the nearest first.
        let parts = newcomers.elsewhere(Geodetic::from_degrees(34.3, -118.5, 0.0));
        let names: Vec<&str> = parts.iter().map(|part| part.0.name.as_str()).collect();
        assert_eq!(names, ["Hills", "Harbour"]);
    }

    #[test]
    fn whoever_comes_to_another_part_is_told_once() {
        let newcomers = two_parts();
        let at = |latitude_deg| Geodetic::from_degrees(latitude_deg, -118.5, 0.0);
        let mut welcome = Welcome::default();
        assert_eq!(welcome.arrives(&newcomers, at(34.0)), None);
        assert_eq!(welcome.arrives(&newcomers, at(34.04)), None);
        let told = welcome.arrives(&newcomers, at(34.06));
        assert_eq!(told.as_deref(), Some("Hills. Things to do here: 2"));
        assert_eq!(welcome.arrives(&newcomers, at(34.06)), None);
        assert_eq!(welcome.arrives(&newcomers, at(34.0)), None);
        assert_eq!(welcome.arrives(&newcomers, at(34.1)), None);
    }
}
