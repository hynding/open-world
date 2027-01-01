//! What a player did in free play, as the beginning of a mission.
//!
//! While it is followed, the places they stayed at, what they got into and
//! out of, whom they talked to, and how the sky and the ground changed are
//! noted. Out of that comes a [`MissionDraft`] in which others do the same
//! under the same sky, for its maker to go on with.

use super::{MissionDraft, Spot};
use crate::draft::getting_in;
use crate::{Activity, Effect, Goal, Happening, PropKind, distance_m};
use ow_weather::WeatherKind;

/// Whoever keeps within so many metres for so many seconds has come somewhere.
const STAYS_WITHIN_M: f64 = 6.0;
const STAYS_FOR_S: f64 = 8.0;
/// How far apart two places are at the least, in metres.
const APART_M: f64 = 25.0;
/// How far somebody goes before the way is noted although they did not stop, in metres: on
/// their feet or in the water, and faster than that.
const VIA_SLOW_M: f64 = 250.0;
const VIA_FAST_M: f64 = 700.0;
/// The most that is kept of what somebody did.
const MOST_MOVES: usize = 30;
/// The most changes of the sky and the ground that are kept.
const MOST_CHANGES: usize = 20;
/// How near a place counts as reached on foot, at the wheel and in the air, in metres.
const ON_FOOT_M: f64 = 5.0;
const DRIVING_M: f64 = 12.0;
const ALOFT_M: f64 = 40.0;
/// How far in front of somebody whoever they talk to stands, in metres.
const TALKS_AT_M: f64 = 1.5;
/// How near a vehicle that was left is taken for it again, in metres.
const SAME_VEHICLE_M: f64 = 30.0;
/// How fast the ground moves in an earthquake that is felt, in metres per second, and how long
/// after the last one it is another, in seconds.
const SHAKES_M_S: f64 = 0.05;
const NEXT_QUAKE_S: f64 = 120.0;
/// How far the sea has to rise over where it was to be a surge, in metres, and in how many
/// seconds where it was follows it.
const SURGE_M: f64 = 0.5;
const SEA_FOLLOWS_S: f64 = 600.0;
/// How many metres a degree of latitude has.
const M_PER_DEG: f64 = 111_195.0;

/// What there is to see of a player at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TraceSample<'a> {
    /// How long it has been followed, in seconds.
    pub at_s: f64,
    /// Where they are.
    pub spot: Spot,
    /// What they are doing.
    pub activity: Activity,
    /// What they are in, if a mission can put one like it out.
    pub vehicle: Option<PropKind>,
    /// The weather.
    pub weather: WeatherKind,
    /// The hour of the local day, 0 to 24.
    pub hour: f64,
    /// Whether the power is on.
    pub power_on: bool,
    /// How fast the ground is moving, in metres per second.
    pub shaking_m_s: f64,
    /// How high the sea stands, in metres.
    pub sea_m: f64,
    /// Whom they are talking to, if they are.
    pub talks_to: Option<&'a str>,
}

/// One thing somebody did.
#[derive(Debug, Clone, PartialEq)]
enum Move {
    /// They came somewhere, or only passed by.
    Came {
        at: Spot,
        activity: Activity,
        stayed: bool,
    },
    GotIn(PropKind, Spot),
    GotOut,
    Talked(String, Spot),
}

/// What a player did since it began to be followed.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Trace {
    begins: Option<Spot>,
    moves: Vec<Move>,
    /// When each change of the sky or the ground came, in seconds, and what it was.
    changes: Vec<(f64, Effect)>,
    /// Where they have been staying, and since when.
    stays: Option<(Spot, f64)>,
    /// Where the last place is, and how far they have gone since.
    last_place: Option<Spot>,
    gone_m: f64,
    last: Option<(Spot, Activity)>,
    vehicle: Option<PropKind>,
    left: Vec<(PropKind, Spot)>,
    weather: Option<WeatherKind>,
    power_went_s: Option<f64>,
    last_quake_s: Option<f64>,
    sea_was_m: Option<f64>,
    /// The surge under way: which change it is.
    surge: Option<usize>,
    talks_to: Option<String>,
    at_s: f64,
}

fn apart_m(a: Spot, b: Spot) -> f64 {
    distance_m(
        (a.latitude_deg, a.longitude_deg),
        (b.latitude_deg, b.longitude_deg),
    )
}

/// Where somebody stands who is talked to from a place, looking back.
fn in_front(of: Spot) -> Spot {
    let (east, north) = of.heading_deg.to_radians().sin_cos();
    let m_per_deg_east = (M_PER_DEG * of.latitude_deg.to_radians().cos()).max(1.0);
    Spot {
        latitude_deg: of.latitude_deg + north * TALKS_AT_M / M_PER_DEG,
        longitude_deg: of.longitude_deg + east * TALKS_AT_M / m_per_deg_east,
        heading_deg: (of.heading_deg + 180.0).rem_euclid(360.0),
        height_m: of.height_m,
    }
}

impl Trace {
    /// Follows a player who has not done anything yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many things they have done that are kept.
    pub fn moves(&self) -> usize {
        self.moves.len()
    }

    /// How long they have been followed, in seconds.
    pub fn at_s(&self) -> f64 {
        self.at_s
    }

    fn came(&mut self, at: Spot, activity: Activity, stayed: bool) {
        self.moves.push(Move::Came {
            at,
            activity,
            stayed,
        });
        self.last_place = Some(at);
        self.gone_m = 0.0;
    }

    fn change(&mut self, at_s: f64, effect: Effect) {
        if self.changes.len() < MOST_CHANGES {
            self.changes.push((at_s, effect));
        }
    }

    /// Takes in how a player is at a moment.
    pub fn see(&mut self, seen: &TraceSample<'_>) {
        let dt_s = (seen.at_s - self.at_s).max(0.0);
        self.at_s = seen.at_s;
        if self.begins.is_none() {
            self.begins = Some(seen.spot);
            self.last_place = Some(seen.spot);
            self.change(seen.at_s, Effect::Hour((seen.hour * 10.0).round() / 10.0));
        }
        self.see_sky(seen, dt_s);
        self.see_vehicle(seen);
        self.see_talk(seen);
        self.see_way(seen);
        self.last = Some((seen.spot, seen.activity));
    }

    fn see_sky(&mut self, seen: &TraceSample<'_>, dt_s: f64) {
        if self.weather != Some(seen.weather) {
            self.weather = Some(seen.weather);
            self.change(seen.at_s, Effect::Weather(Some(seen.weather)));
        }
        match (self.power_went_s, seen.power_on) {
            (None, false) => self.power_went_s = Some(seen.at_s),
            (Some(from_s), true) => {
                self.power_went_s = None;
                let cut = Happening::PowerCut(0.0).of_size((seen.at_s - from_s).round());
                self.change(from_s, Effect::Happen(cut));
            }
            _ => {}
        }
        if seen.shaking_m_s > SHAKES_M_S {
            let is_another =
                (self.last_quake_s).is_none_or(|last_s| seen.at_s - last_s > NEXT_QUAKE_S);
            if is_another {
                self.change(seen.at_s, Effect::Happen(Happening::Quake(6.0)));
            }
            self.last_quake_s = Some(seen.at_s);
        }
        let was_m = self.sea_was_m.unwrap_or(seen.sea_m);
        let follows = (dt_s / SEA_FOLLOWS_S).min(1.0);
        self.sea_was_m = Some(was_m + (seen.sea_m - was_m) * follows);
        let rise_m = seen.sea_m - was_m;
        if rise_m < SURGE_M {
            self.surge = None;
            return;
        }
        let surge = Happening::Surge(0.0).of_size((rise_m * 2.0).round() / 2.0);
        match self.surge.and_then(|surge| self.changes.get_mut(surge)) {
            Some((_, Effect::Happen(Happening::Surge(most_m)))) => {
                *most_m = most_m.max(surge.size().unwrap_or(0.0));
            }
            _ => {
                self.surge = Some(self.changes.len());
                self.change(seen.at_s, Effect::Happen(surge));
            }
        }
    }

    fn see_vehicle(&mut self, seen: &TraceSample<'_>) {
        if seen.vehicle == self.vehicle {
            return;
        }
        if let Some(was) = self.vehicle {
            let at = self.last.map_or(seen.spot, |(at, _)| at);
            if self.last_place.is_none_or(|it| apart_m(it, at) > APART_M) {
                self.came(at, Activity::Driving, true);
            }
            self.moves.push(Move::GotOut);
            self.left.push((was, at));
        }
        if let Some(kind) = seen.vehicle {
            self.moves.push(Move::GotIn(kind, seen.spot));
            self.last_place = Some(seen.spot);
            self.gone_m = 0.0;
        }
        self.vehicle = seen.vehicle;
        self.stays = None;
    }

    fn see_talk(&mut self, seen: &TraceSample<'_>) {
        if self.talks_to.as_deref() == seen.talks_to {
            return;
        }
        self.talks_to = seen.talks_to.map(str::to_owned);
        if let Some(name) = seen.talks_to {
            self.moves
                .push(Move::Talked(name.to_owned(), in_front(seen.spot)));
            self.last_place = Some(seen.spot);
            self.gone_m = 0.0;
        }
    }

    fn see_way(&mut self, seen: &TraceSample<'_>) {
        if let Some((last, _)) = self.last {
            self.gone_m += apart_m(last, seen.spot);
        }
        let (stays_at, since_s) = match self.stays {
            Some((at, since_s)) if apart_m(at, seen.spot) <= STAYS_WITHIN_M => (at, since_s),
            _ => (seen.spot, seen.at_s),
        };
        self.stays = Some((stays_at, since_s));
        let away_m = self.last_place.map_or(0.0, |it| apart_m(it, seen.spot));
        if away_m < APART_M {
            return;
        }
        let via_m = match seen.activity {
            Activity::OnFoot | Activity::Swimming => VIA_SLOW_M,
            Activity::Driving | Activity::Airborne => VIA_FAST_M,
        };
        if seen.at_s - since_s >= STAYS_FOR_S {
            self.came(seen.spot, seen.activity, true);
        } else if self.gone_m >= via_m {
            self.came(seen.spot, seen.activity, false);
        }
    }

    /// What they did, thinned out to what a mission has room for: places they only passed go
    /// first, and then every second one they stayed at.
    fn thinned(&self) -> Vec<Move> {
        let mut moves = self.moves.clone();
        for passes_only in [true, false] {
            while moves.len() > MOST_MOVES {
                let mut count = 0;
                let before = moves.len();
                moves.retain(|it| match it {
                    Move::Came { stayed, .. } if !passes_only || !stayed => {
                        count += 1;
                        count % 2 == 0
                    }
                    _ => true,
                });
                if moves.len() == before {
                    break;
                }
            }
        }
        moves.truncate(MOST_MOVES);
        moves
    }

    /// A mission in which others do what the player did, or why there is none, in words for
    /// them.
    pub fn draft(&self, title: &str, author: &str) -> Result<MissionDraft, super::Refused> {
        let begins = self.begins.ok_or("There is nothing of it yet")?;
        let mut it = self.clone();
        // Where they end up is where it leads.
        if let Some((at, activity)) = self.last
            && self.last_place.is_none_or(|it| apart_m(it, at) > APART_M)
        {
            it.came(at, activity, true);
        }
        if let Some(from_s) = self.power_went_s {
            let cut = Happening::PowerCut(0.0).of_size((self.at_s - from_s).round());
            it.change(from_s, Effect::Happen(cut));
        }
        let moves = it.thinned();
        if moves.is_empty() {
            return Err("Go somewhere or do something first");
        }
        let mut draft = MissionDraft::new(title, author, begins.start());
        for one in moves {
            it.add_move(one, &mut draft)?;
        }
        for (at_s, effect) in &it.changes {
            let at_s = at_s.round().max(1.0);
            // What comes at one moment stands together.
            let same = draft
                .whens()
                .iter()
                .position(|when| when.goal == Goal::Wait(at_s));
            match same {
                Some(when) => {
                    draft.add_effect(super::Part::When(when), effect.clone())?;
                }
                None => {
                    draft.add_when(Goal::Wait(at_s), "", effect.clone())?;
                }
            }
        }
        Ok(draft)
    }

    fn add_move(&self, one: Move, draft: &mut MissionDraft) -> Result<(), super::Refused> {
        match one {
            Move::Came { at, activity, .. } => {
                let mut goal = at.reach(activity == Activity::OnFoot);
                if let Goal::Reach { within_m, .. } = &mut goal {
                    *within_m = match activity {
                        Activity::OnFoot | Activity::Swimming => ON_FOOT_M,
                        Activity::Driving => DRIVING_M,
                        Activity::Airborne => ALOFT_M,
                    };
                }
                draft.add_scene(goal, "")?;
            }
            Move::GotIn(kind, at) => {
                let is_left = |(was, left): &(PropKind, Spot)| {
                    *was == kind && apart_m(*left, at) < SAME_VEHICLE_M
                };
                let is_there = (draft.vehicles().iter()).any(|it| it.kind == kind)
                    && self.left.iter().any(is_left);
                // One more than there is room for is for the player to find.
                if !is_there {
                    let _ = draft.add_vehicle(kind, at);
                }
                let scene = draft.add_scene(Goal::Enter, "")?;
                draft.say_scene(scene, getting_in(kind));
            }
            Move::GotOut => {
                draft.add_scene(Goal::Exit, "")?;
            }
            Move::Talked(name, at) => {
                let known = draft.people().iter().position(|it| it.name == name);
                let person = match known {
                    Some(person) => person,
                    None => draft.add_person(&name, at)?,
                };
                draft.add_scene(Goal::Talk(person), "")?;
            }
        }
        Ok(())
    }
}
