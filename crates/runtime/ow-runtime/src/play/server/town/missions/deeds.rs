//! What a mission asks for that only the world can tell: whether somebody who is followed sees
//! the players, what a picture is of, how far an object is mended or broken, and how many cars
//! go through under somebody who directs them.

use super::{Does, Offer, REACH_HEIGHT_M, TOLD_FOR_S, Town, apart, apart_within, offset};
use crate::play::server::offered::{Sight, THING_M};
use crate::play::server::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_destruction::Material;
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, Vec3, hypot, wrap_angle};
use ow_port_net::PeerId;
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_props::Prop;
use ow_scenario::{Goal, Runner, Scenario, Subject};
use ow_session::{Appearance, PlayerInput, PrimitiveShape, StandIn};
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet};

/// How high the eyes of somebody who stands are, in metres.
const EYES_M: f64 = 1.6;
/// How far to either side somebody sees who looks straight ahead, in radians, and how near
/// they notice whoever is beside or behind them, in metres.
const SEES_ASIDE_RAD: f64 = 1.0;
const HEARS_WITHIN_M: f64 = 2.5;
/// How long somebody who is followed stands and looks round, in seconds, and how fast they
/// turn, in radians per second.
const LOOKS_FOR_S: f64 = 2.8;
const LOOKS_TURN_RAD_S: f64 = 4.0;
/// How long they walk on before they look round again, as shares of the usual time, one after
/// another.
const LOOKS_AFTER: [f64; 5] = [1.0, 0.7, 1.35, 0.85, 1.1];
/// How often it is looked who sees whom, in ticks.
const SEES_EVERY_TICKS: u64 = 6;
/// How wide a picture is, as a share of how high.
const PICTURE_WIDE: f64 = 1.6;
/// How much of a picture's height what it is of has to take at the least, as a share.
const PICTURE_LEAST: f64 = 0.045;
/// How large somebody is in a picture, and how high their middle is, in metres.
const SOMEBODY_M: (f64, f64) = (1.7, 1.0);
/// How far from the middle of what a picture is of something may stand in the line to it and
/// be taken for it, in metres, beside half its size.
const PART_OF_IT_M: f64 = 2.0;
/// How near a player has to stand to an object to mend it, beside half its size, in metres.
const MENDS_WITHIN_M: f64 = 1.8;
/// How often somebody who mends or breaks something is heard, in seconds.
const HEARD_EVERY_S: f64 = 1.0;
/// How near to an object whoever breaks it stands, beside half its size, in metres.
const BREAKS_WITHIN_M: f64 = 0.9;
/// How far from the middle of a junction somebody may stand to direct its traffic, and how far
/// from where a mission says that is, in metres.
const DIRECTS_WITHIN_M: f64 = 6.0;
const JUNCTION_WITHIN_M: f64 = 45.0;
/// How far somebody leans who stands where they were put, when they are broken, in radians.
const BROKEN_LEANS_RAD: f64 = 0.2;
/// How dark something broken is, as a share of its colour.
const BROKEN_DARK: f32 = 0.45;
/// The colour of an object of a mission. What has one of its own in the library keeps it.
const OBJECT_COLOR: [f32; 4] = [0.72, 0.72, 0.68, 1.0];
/// How near players an object is put up, and how far from all of them it is taken down, in
/// metres.
const OBJECT_WITHIN_M: (f64, f64) = (260.0, 340.0);

/// What somebody on a mission has their hands full with.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(in crate::play::server) enum Hands {
    /// Nothing.
    #[default]
    Free,
    /// An object they mend, by its number in the mission, and how long ago that was heard, in
    /// seconds.
    Mends(usize, f64),
    /// The traffic.
    Directs,
}

/// An object of a mission that stands in the world.
#[derive(Debug, Clone, Copy)]
pub(super) struct Put {
    entity: Entity,
    body: Option<BodyId>,
    /// Whether it is shown broken.
    broken: bool,
}

/// How somebody who may notice that they are followed looks about.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Wary {
    /// How long it is until they look round, in seconds; below 0, how long they have.
    in_s: f64,
    /// How often they have.
    times: usize,
    /// The compass direction they look then, in radians.
    back_rad: f64,
    /// Whether they have one of the players in sight.
    pub(super) sees: bool,
}

/// What an object looks like, and how large it is, in metres.
fn model_of(scenario: &Scenario, object: usize) -> Option<(Prop, Vec3)> {
    let object = scenario.plot.objects.get(object)?;
    let model = Prop::from_word(&object.model).unwrap_or(Prop::Crate);
    Some((model, model.size_m()))
}

/// How far from its middle an object reaches over the ground, in metres.
fn reach_m(size: Vec3) -> f64 {
    f64::from(size.x.max(size.z)) * 0.5
}

/// Where a latitude and a longitude in degrees are, at a height above the ellipsoid in metres.
fn at_degrees(at: (f64, f64), height_m: f64) -> Geodetic {
    Geodetic::from_degrees(at.0, at.1, height_m)
}

/// How what a picture is of stands in it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Framed {
    Well,
    Small,
    Outside,
}

/// How something of a size in metres is in a picture that is taken from `eyes` toward
/// `looks`, a compass direction and an angle above the horizon in radians, and that shows
/// `lens_rad` from top to bottom.
fn framed(
    eyes: Geodetic,
    looks: (f64, f64),
    lens_rad: f64,
    middle: Geodetic,
    size_m: f64,
) -> Framed {
    let local = LocalFrame::at(eyes).to_local(middle.to_ecef());
    let (east, up, north) = (local.x, local.y, -local.z);
    let level_m = hypot(east, north);
    let far_m = hypot(level_m, up).max(0.1);
    let aside_rad = wrap_angle(east.atan2(north) - looks.0).abs();
    let above_rad = (up.atan2(level_m) - looks.1).abs();
    let half_rad = (size_m * 0.5).atan2(far_m);
    let (tall, wide) = (lens_rad * 0.5, lens_rad * 0.5 * PICTURE_WIDE);
    // Its middle has to be in the picture, or the picture within it.
    let is_in = aside_rad <= wide.max(half_rad) && above_rad <= tall.max(half_rad);
    if !is_in {
        Framed::Outside
    } else if half_rad * 2.0 / lens_rad.max(1e-3) < PICTURE_LEAST {
        Framed::Small
    } else {
        Framed::Well
    }
}

impl Put {
    /// What is shown of it.
    pub(super) fn entity(&self) -> Entity {
        self.entity
    }
}

impl Wary {
    /// Whether they stand and look round now, after another `dt` seconds in which they
    /// `walk` a way, as a compass direction in radians. They do so every so many seconds.
    fn looks_round(&mut self, dt: f64, goes_rad: f64, every_s: f64) -> bool {
        self.in_s -= dt;
        if self.in_s > 0.0 {
            self.back_rad = goes_rad + std::f64::consts::PI;
            return false;
        }
        if self.in_s < -LOOKS_FOR_S {
            let share = LOOKS_AFTER.get(self.times % LOOKS_AFTER.len());
            self.in_s = every_s.max(1.0) * share.copied().unwrap_or(1.0);
            self.times += 1;
            return false;
        }
        true
    }
}

impl Town {
    /// Has nobody be blamed for stopping these, by their numbers.
    fn lets_stop(&mut self, whom: BTreeSet<u64>) {
        self.fair_game = whom;
    }
}

impl PlayServer {
    /// What there is to do in the mission of `offer`, if somebody has taken it on.
    pub(super) fn run_by<'a>(&'a self, offer: &Offer) -> Option<(PeerId, &'a Runner)> {
        let lead = offer.by?;
        let on = self.players.get(&lead)?.jobs.begun()?;
        Some((lead, &on.runner))
    }

    pub(super) fn runner_of(&mut self, lead: PeerId) -> Option<&mut Runner> {
        let on = self.players.get_mut(&lead)?.jobs.on.as_mut()?;
        on.begun.then_some(&mut on.runner)
    }

    /// The middle of what a picture can be of, and how large it is, in metres.
    fn subject_at(&self, offer: &Offer, subject: Subject) -> Option<(Geodetic, f64)> {
        let plot = &offer.scenario.plot;
        match subject {
            Subject::Sight(sight) => {
                let sight = plot.sights.get(sight)?;
                let at = at_degrees((sight.latitude_deg, sight.longitude_deg), 0.0);
                let ground_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
                let up_m = ground_m + sight.up_m;
                let at = Geodetic::new(at.latitude_rad, at.longitude_rad, up_m);
                Some((at, sight.size_m))
            }
            Subject::Member(member) => {
                let role = offer.cast.get(member)?;
                let person = self.town.people.iter().find(|it| it.id == role.id)?;
                let at = person.place;
                let (size_m, up_m) = SOMEBODY_M;
                let at = Geodetic::new(at.latitude_rad, at.longitude_rad, at.height_m + up_m);
                Some((at, size_m))
            }
            Subject::Object(object) => {
                let it = plot.objects.get(object)?;
                let (_, size) = model_of(&offer.scenario, object)?;
                let at = at_degrees((it.latitude_deg, it.longitude_deg), 0.0);
                let near_m = it.deck_m.unwrap_or(f64::MAX / 4.0);
                let foot_m = (self.ground).surface_m(at.latitude_rad, at.longitude_rad, near_m)?;
                let foot_m = it.deck_m.map_or(foot_m, |deck_m| deck_m.max(foot_m));
                let up_m = foot_m + f64::from(size.y) * 0.5;
                let at = Geodetic::new(at.latitude_rad, at.longitude_rad, up_m);
                Some((at, f64::from(size.x.max(size.y).max(size.z))))
            }
        }
    }

    /// Whether nothing but what it is of stands between a picture and its middle.
    fn is_free_to(
        &self,
        eyes: Geodetic,
        middle: Geodetic,
        size_m: f64,
        physics: &dyn PhysicsPort,
    ) -> bool {
        let from = eyes.to_ecef();
        let way = middle.to_ecef() - from;
        let far_m = way.length();
        let free_m = far_m - size_m * 0.5 - PART_OF_IT_M;
        if free_m <= 0.5 {
            return true;
        }
        let hit = physics.raycast(from, (way / far_m).as_vec3(), free_m, None);
        hit.is_none_or(|hit| !self.ground.is_fixed(hit.body))
    }

    /// A player takes a picture with their phone: if the mission they are on asks for one of
    /// something that is in it, that counts, and they are told.
    pub(in crate::play::server) fn take_picture(
        &mut self,
        peer: PeerId,
        input: &PlayerInput,
        context: &mut ServerContext<'_>,
    ) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let Some(on) = self.on_mission(player) else {
            return;
        };
        let Some(offer) = self.missions.offers.get(on.index) else {
            return;
        };
        let place = player.place;
        let eyes = Geodetic::new(
            place.latitude_rad,
            place.longitude_rad,
            place.height_m + EYES_M,
        );
        let looks = (f64::from(input.heading_rad), f64::from(input.pitch_rad));
        let lens_rad = f64::from(input.lens_rad);
        let mut found = Vec::new();
        let mut why = None;
        for goal in on.runner.asked() {
            let Goal::Photo(subject) = goal else {
                continue;
            };
            let Some((middle, size_m)) = self.subject_at(offer, subject) else {
                continue;
            };
            let name = offer.scenario.name_of(subject).unwrap_or_default();
            let physics = context.ports.physics.as_ref();
            match framed(eyes, looks, lens_rad, middle, size_m) {
                Framed::Outside => {}
                Framed::Small => {
                    why = Some(format!("Too small in the picture: {name}. Go nearer."));
                }
                Framed::Well if !self.is_free_to(eyes, middle, size_m, physics) => {
                    why = Some(format!("Something is in the way of this: {name}."));
                }
                Framed::Well => found.push((subject, name.to_owned())),
            }
        }
        let lead = self.lead_of(peer);
        let who = self.who_on(lead, peer);
        let words = match found.first() {
            Some((_, name)) => Some(format!("That is a picture of {name}.")),
            None => why,
        };
        if let Some(runner) = self.runner_of(lead) {
            for (subject, _) in found {
                runner.picture(subject, who);
            }
        }
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let (Some(words), Some(player)) = (words, self.players.get_mut(&peer)) {
            player.said = Some((words, until_s));
        }
    }

    /// Which of those on a mission somebody is: 0 for whoever took it on.
    pub(super) fn who_on(&self, lead: PeerId, peer: PeerId) -> usize {
        let all = self.on_together(lead);
        all.iter().position(|it| *it == peer).unwrap_or(0)
    }

    /// The object a player stands by that the mission they are on has them mend.
    fn to_mend(&self, player: &Player) -> Option<usize> {
        let on = self.on_mission(player)?;
        let offer = self.missions.offers.get(on.index)?;
        on.runner.asked().into_iter().find_map(|goal| {
            let Goal::Repair(object) = goal else {
                return None;
            };
            let it = offer.scenario.plot.objects.get(object)?;
            let (_, size) = model_of(&offer.scenario, object)?;
            let at = at_degrees(
                (it.latitude_deg, it.longitude_deg),
                it.deck_m.unwrap_or(player.place.height_m),
            );
            let within_m = reach_m(size) + MENDS_WITHIN_M;
            let (_, up_m) = apart_within(player.place, at, within_m)?;
            (up_m.abs() <= REACH_HEIGHT_M && on.runner.whole(object) < 1.0).then_some(object)
        })
    }

    /// The item it takes to mend an object that a player has not got with them.
    fn lacks_to_mend<'a>(&'a self, player: &'a Player, object: usize) -> Option<&'a str> {
        let on = self.on_mission(player)?;
        let needs = &on.runner.scenario().plot.objects.get(object)?.needs;
        let item = needs.as_deref()?;
        (player.inventory.count(item) == 0).then(|| {
            let known = self.town.catalogue.get(item);
            known.map_or(item, |known| known.name.as_str())
        })
    }

    /// The use control by something to mend: a player begins, or leaves it.
    pub(super) fn use_object(&mut self, peer: PeerId) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let Some(object) = self.to_mend(player) else {
            return false;
        };
        if self.lacks_to_mend(player, object).is_some() {
            return true;
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.jobs.hands = match player.jobs.hands {
                Hands::Mends(..) => Hands::Free,
                _ => Hands::Mends(object, 0.0),
            };
        }
        true
    }

    /// What the use control would do by something to mend, and how the traffic is directed.
    pub(super) fn deed_prompt(&self, player: &Player) -> Option<String> {
        if player.jobs.hands == Hands::Directs {
            let words = "Cars before and behind you wait. Turn to let them go.";
            return Some(words.to_owned());
        }
        let object = self.to_mend(player)?;
        let on = self.on_mission(player)?;
        let name = &on.runner.scenario().plot.objects.get(object)?.name;
        if let Some(item) = self.lacks_to_mend(player, object) {
            return Some(format!("You need this to mend {name}: {item}"));
        }
        if let Hands::Mends(..) = player.jobs.hands {
            let done = (on.runner.whole(object) * 100.0).floor();
            return Some(format!("Mending {name}: {done:.0}%"));
        }
        Some(format!("Press E to mend {name}"))
    }

    /// What those words are about.
    pub(super) fn deed_sight(&self, player: &Player) -> Option<Sight> {
        let object = self.to_mend(player)?;
        let offer = self.missions.offers.get(self.on_mission(player)?.index)?;
        let it = offer.scenario.plot.objects.get(object)?;
        let foot = at_degrees(
            (it.latitude_deg, it.longitude_deg),
            it.deck_m.unwrap_or(player.place.height_m),
        );
        Some(Sight::spot(foot, 0.0, THING_M))
    }

    /// How a player holds themselves for what they have their hands full with.
    pub(in crate::play::server) fn figure_at_work(player: &Player) -> Option<StandIn> {
        match player.jobs.hands {
            Hands::Free => None,
            Hands::Mends(..) => Some(StandIn::Kneeling),
            Hands::Directs => Some(StandIn::Directing),
        }
    }

    /// One tick of everything here, before the missions are told how their world stands.
    pub(super) fn step_deeds(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.direct_traffic(dt);
        self.mend_objects(dt);
        let mut blameless = self.step_raids(dt, context.world);
        blameless.extend(self.step_escorts(dt, context));
        self.town.lets_stop(blameless);
        self.look_about(dt, context);
        self.put_up_objects(context);
    }

    /// Has the traffic at the junctions that missions ask about go as whoever stands there
    /// says, and counts the cars.
    fn direct_traffic(&mut self, dt: f64) {
        let through = self.traffic.take_through();
        let mut asked: Vec<(u64, Option<(f64, DVec3)>)> = Vec::new();
        let mut counted: Vec<(PeerId, (f64, f64), u32, usize)> = Vec::new();
        let mut directing: Vec<(PeerId, f64)> = Vec::new();
        for offer in &self.missions.offers {
            let Some((lead, runner)) = self.run_by(offer) else {
                continue;
            };
            for goal in runner.asked() {
                let Goal::Direct {
                    latitude_deg,
                    longitude_deg,
                    ..
                } = goal
                else {
                    continue;
                };
                let all = self.on_together(lead);
                let nearest = all.iter().filter_map(|peer| {
                    let player = self.players.get(peer)?;
                    let at = at_degrees((latitude_deg, longitude_deg), player.place.height_m);
                    Some((at, apart(player.place, at).0))
                });
                let nearest = nearest.min_by(|one, other| one.1.total_cmp(&other.1));
                let Some((at, _)) = nearest else {
                    continue;
                };
                let junction = self.traffic.junction_near(at.to_ecef(), JUNCTION_WITHIN_M);
                // Where no road is known yet, or none meet, nothing can be directed.
                let Some((junction, middle)) = junction else {
                    continue;
                };
                let director = all.iter().enumerate().find_map(|(who, peer)| {
                    let player = self.players.get(peer)?;
                    let stands = Self::has_hands_free(player)
                        && apart(player.place, middle).0 <= DIRECTS_WITHIN_M;
                    stands.then_some((who, *peer, player.looks_rad, player.place.to_ecef()))
                });
                // Cars go as the first says who stands there, and count for every group there.
                let directs = director.map(|(_, _, looks_rad, at)| (looks_rad, at));
                match asked.iter_mut().find(|(it, _)| *it == junction) {
                    Some((_, first)) => *first = first.or(directs),
                    None => asked.push((junction, directs)),
                }
                if let Some((who, peer, looks_rad, _)) = director {
                    directing.push((peer, looks_rad));
                    let cars = through.iter().find(|(it, _)| *it == junction);
                    if let Some((_, cars)) = cars {
                        counted.push((lead, (latitude_deg, longitude_deg), *cars, who));
                    }
                }
            }
        }
        for at in self.traffic.direct_at(&asked, dt) {
            self.noise.make(NoiseKind::WhistlePips, at, 0.0);
        }
        for (peer, player) in &mut self.players {
            let directs = directing.iter().find(|(it, _)| it == peer);
            match directs {
                Some((_, looks_rad)) => {
                    player.jobs.hands = Hands::Directs;
                    player.character.facing_rad = *looks_rad;
                }
                None if player.jobs.hands == Hands::Directs => player.jobs.hands = Hands::Free,
                None => {}
            }
        }
        for (lead, at, cars, who) in counted {
            if let Some(runner) = self.runner_of(lead) {
                runner.directed(at, cars, who);
            }
        }
    }

    /// Has those who mend something go on, as long as they stand by it.
    fn mend_objects(&mut self, dt: f64) {
        let takes_s = self.missions.rules.mends_in_s.max(0.1);
        let at_it: Vec<(PeerId, usize, f64)> = (self.players.iter())
            .filter_map(|(peer, player)| match player.jobs.hands {
                Hands::Mends(object, heard_s) => Some((*peer, object, heard_s)),
                _ => None,
            })
            .collect();
        for (peer, object, heard_s) in at_it {
            let goes_on = self.players.get(&peer).is_some_and(|player| {
                Self::has_hands_free(player)
                    && self.to_mend(player) == Some(object)
                    && self.lacks_to_mend(player, object).is_none()
            });
            let lead = self.lead_of(peer);
            let who = self.who_on(lead, peer);
            if goes_on && let Some(runner) = self.runner_of(lead) {
                runner.mend(object, dt / takes_s, who);
            }
            let heard_s = heard_s + dt;
            let is_heard = heard_s >= HEARD_EVERY_S;
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            player.jobs.hands = match goes_on {
                true if is_heard => Hands::Mends(object, 0.0),
                true => Hands::Mends(object, heard_s),
                false => Hands::Free,
            };
            if goes_on && is_heard {
                self.noise
                    .make(NoiseKind::Ratchet, player.place.to_ecef(), 0.0);
            }
        }
    }

    /// Has those of a cast who are after an object break it once they are there, and give up
    /// when somebody knocks them down. Returns the numbers of those whom it is no offence to
    /// stop.
    fn step_raids(&mut self, dt: f64, world: &mut World) -> BTreeSet<u64> {
        let breaks_in_s = self.missions.rules.breaks_in_s.max(0.1);
        let mut blameless = BTreeSet::new();
        for index in 0..self.missions.offers.len() {
            let Some(offer) = self.missions.offers.get(index) else {
                continue;
            };
            let Some((lead, _)) = self.run_by(offer) else {
                continue;
            };
            for member in 0..offer.cast.len() {
                let Some(offer) = self.missions.offers.get(index) else {
                    continue;
                };
                let Some(role) = offer.cast.get(member) else {
                    continue;
                };
                let Does::Raids(object) = role.does else {
                    continue;
                };
                let id = role.id;
                blameless.insert(id);
                let place = offer.scenario.plot.objects.get(object);
                let place = place.map(|it| (it.latitude_deg, it.longitude_deg));
                let reach = model_of(&offer.scenario, object).map_or(0.0, |it| reach_m(it.1));
                let (Some(place), Some(person)) = (place, self.town.somebody(id)) else {
                    continue;
                };
                if person.composure.is_down() || person.composure.is_held() {
                    // That is enough for them: they go as soon as they can stand.
                    person.is_let_go();
                    if let Some(role) = (self.missions.offers.get_mut(index))
                        .and_then(|offer| offer.cast.get_mut(member))
                    {
                        role.does = Does::Stands;
                        role.spot = None;
                    }
                    if let Some(runner) = self.runner_of(lead) {
                        runner.rout(member);
                    }
                    continue;
                }
                let at = at_degrees(place, person.place.height_m);
                let is_there = apart(person.place, at).0 <= reach + BREAKS_WITHIN_M;
                if !is_there {
                    continue;
                }
                person.turn_toward(at, LOOKS_TURN_RAD_S * dt, world);
                let from = person.place.to_ecef();
                let role = (self.missions.offers.get_mut(index))
                    .and_then(|offer| offer.cast.get_mut(member));
                let strikes = role.is_some_and(|role| {
                    role.strikes_s += dt;
                    let strikes = role.strikes_s >= HEARD_EVERY_S;
                    if strikes {
                        role.strikes_s = 0.0;
                    }
                    strikes
                });
                if strikes {
                    let blow = NoiseKind::Struck(Material::Wood, Material::Steel);
                    self.noise.make(blow, from, 60.0);
                }
                if let Some(runner) = self.runner_of(lead) {
                    runner.damage(object, dt / breaks_in_s);
                }
            }
        }
        blameless
    }

    /// Has those whom a mission asks about be wary of who follows them: they look round now and
    /// then, and it is noted whether they see one of the players.
    fn look_about(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.missions.rules;
        let looks_now = context.clock.tick().0.is_multiple_of(SEES_EVERY_TICKS);
        let within_m = if self.is_dark(context) {
            rules.notices_in_the_dark_m
        } else {
            rules.notices_within_m
        };
        for index in 0..self.missions.offers.len() {
            let Some(offer) = self.missions.offers.get(index) else {
                continue;
            };
            let Some((lead, runner)) = self.run_by(offer) else {
                continue;
            };
            let asked = runner.asked();
            for member in 0..offer.cast.len() {
                let is_wary = asked
                    .iter()
                    .any(|goal| matches!(goal, Goal::Seen { member: whom, .. } if *whom == member));
                let Some(offer) = self.missions.offers.get(index) else {
                    continue;
                };
                let Some(role) = offer.cast.get(member) else {
                    continue;
                };
                let person = self.town.people.iter().find(|it| it.id == role.id);
                let person = person.filter(|it| is_wary && !it.composure.is_down());
                let Some(person) = person else {
                    self.note_wary(index, member, Wary::default());
                    continue;
                };
                let mut wary = role.wary;
                if matches!(role.does, Does::Goes(_)) {
                    wary.looks_round(dt, person.heading_rad, rules.looks_round_every_s);
                } else {
                    wary.in_s = rules.looks_round_every_s;
                }
                if looks_now {
                    let physics = context.ports.physics.as_ref();
                    let (at, looks_rad) = (person.place, person.heading_rad);
                    let eyes =
                        Geodetic::new(at.latitude_rad, at.longitude_rad, at.height_m + EYES_M);
                    wary.sees = self.on_together(lead).iter().any(|peer| {
                        let Some(player) = self.players.get(peer) else {
                            return false;
                        };
                        let Some((away_m, _)) = apart_within(at, player.place, within_m) else {
                            return false;
                        };
                        let to = LocalFrame::at(at).to_local(player.place.to_ecef());
                        let aside = wrap_angle(to.x.atan2(-to.z) - looks_rad).abs();
                        (aside <= SEES_ASIDE_RAD || away_m <= HEARS_WITHIN_M)
                            && self.sees(eyes, player, physics)
                    });
                }
                self.note_wary(index, member, wary);
            }
        }
    }

    fn note_wary(&mut self, index: usize, member: usize, wary: Wary) {
        let offer = self.missions.offers.get_mut(index);
        if let Some(role) = offer.and_then(|offer| offer.cast.get_mut(member)) {
            role.wary = wary;
        }
    }

    /// Puts up the objects of the missions near those who are on them, has each look whole or
    /// broken, and takes them down again.
    fn put_up_objects(&mut self, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        for index in 0..self.missions.offers.len() {
            for object in 0..self
                .missions
                .offers
                .get(index)
                .map_or(0, |it| it.objects.len())
            {
                let Some(offer) = self.missions.offers.get(index) else {
                    continue;
                };
                let put = offer.objects.get(object).copied().flatten();
                let it = offer.scenario.plot.objects.get(object);
                let (Some(it), Some((model, size))) = (it, model_of(&offer.scenario, object))
                else {
                    continue;
                };
                let at = at_degrees((it.latitude_deg, it.longitude_deg), 0.0);
                let away_m = (watchers.iter())
                    .map(|watcher| apart(Geodetic::from_ecef(*watcher), at).0)
                    .fold(f64::MAX, f64::min);
                let run = self.run_by(offer).map(|(_, runner)| runner.whole(object));
                let broken = run.is_some_and(|whole| whole <= 0.0)
                    // What is being mended looks it until that is done.
                    || put.is_some_and(|put| put.broken) && run.is_some_and(|whole| whole < 1.0);
                let heading_rad = it.heading_deg.to_radians();
                let deck_m = it.deck_m;
                match put {
                    Some(put)
                        if run.is_none() || away_m > OBJECT_WITHIN_M.1 || put.broken != broken =>
                    {
                        let is_mended = put.broken && run.is_some() && !broken;
                        if is_mended
                            && model == Prop::StandbyGenerator
                            && let Some(at) = context.world.get::<Transform>(put.entity)
                        {
                            let at = at.translation;
                            self.noise.make(NoiseKind::Starter, at, 0.0);
                        }
                        take_down(put, context);
                        self.note_put(index, object, None);
                    }
                    None if run.is_some() && away_m <= OBJECT_WITHIN_M.0 => {
                        let physics = context.ports.physics.as_ref();
                        let Some(foot) = self.footing(at, deck_m, &mut 0, physics) else {
                            continue;
                        };
                        let put = put_up(model, size, (foot, heading_rad), broken, context);
                        self.note_put(index, object, Some(put));
                    }
                    _ => {}
                }
            }
        }
    }

    fn note_put(&mut self, index: usize, object: usize, put: Option<Put>) {
        let offer = self.missions.offers.get_mut(index);
        if let Some(slot) = offer.and_then(|offer| offer.objects.get_mut(object)) {
            *slot = put;
        }
    }

    /// Takes down all that a mission has put up.
    pub(super) fn clear_objects(&mut self, index: usize, context: &mut ServerContext<'_>) {
        if let Some(offer) = self.missions.offers.get_mut(index) {
            for put in offer.objects.iter_mut().filter_map(Option::take) {
                take_down(put, context);
            }
        }
    }

    /// Where everybody goes who is after an object of a mission, by their number.
    pub(super) fn raided(&self) -> BTreeMap<u64, Raided> {
        let mut raided = BTreeMap::new();
        for offer in &self.missions.offers {
            for role in &offer.cast {
                let Does::Raids(object) = role.does else {
                    continue;
                };
                let it = offer.scenario.plot.objects.get(object);
                let model = model_of(&offer.scenario, object);
                if let (Some(it), Some((_, size))) = (it, model) {
                    let place = Raided {
                        at: (it.latitude_deg, it.longitude_deg),
                        reach_m: reach_m(size),
                    };
                    raided.insert(role.id, place);
                }
            }
        }
        raided
    }
}

/// An object that somebody is after.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Raided {
    /// Where it stands, as a latitude and a longitude in degrees.
    at: (f64, f64),
    /// How far from its middle it reaches, in metres.
    reach_m: f64,
}

impl Raided {
    /// Where somebody goes who comes from a place, on their own side of it; `None` once they
    /// are there.
    pub(super) fn stand_from(&self, from: Geodetic) -> Option<Geodetic> {
        let at = at_degrees(self.at, from.height_m);
        let (away_m, _) = apart(from, at);
        if away_m <= self.reach_m + BREAKS_WITHIN_M * 0.9 {
            return None;
        }
        let stands_m = self.reach_m + BREAKS_WITHIN_M * 0.6;
        let frame = LocalFrame::at(at);
        let local = frame.to_local(from.to_ecef());
        let share = stands_m / away_m.max(1e-3);
        let (east, north) = (local.x * share, -local.z * share);
        Some(offset(&frame, east, north, from.height_m))
    }
}

impl super::Role {
    /// Whether they stand and look round now, and the compass direction they look, in radians.
    pub(super) fn looks_back(&self) -> Option<f64> {
        (self.wary.in_s < 0.0 && matches!(self.does, Does::Goes(_))).then_some(self.wary.back_rad)
    }
}

fn take_down(put: Put, context: &mut ServerContext<'_>) {
    context.world.despawn(put.entity);
    if let Some(body) = put.body {
        let _ = context.ports.physics.remove_body(body);
    }
}

/// Puts up an object with its foot at a place, facing a compass direction in radians.
fn put_up(
    model: Prop,
    size: Vec3,
    (foot, heading_rad): (Geodetic, f64),
    broken: bool,
    context: &mut ServerContext<'_>,
) -> Put {
    let half_m = f64::from(size.y) * 0.5;
    let middle = Geodetic::new(
        foot.latitude_rad,
        foot.longitude_rad,
        foot.height_m + half_m,
    );
    let frame = LocalFrame::at(middle);
    let leans = if broken { BROKEN_LEANS_RAD } else { 0.0 };
    let turned = frame.orientation()
        * DQuat::from_rotation_y(-heading_rad)
        * DQuat::from_axis_angle(DVec3::Z, leans);
    let transform = Transform::from_translation(frame.origin).with_rotation(turned.as_quat());
    let mut color = OBJECT_COLOR;
    if broken {
        for part in color.iter_mut().take(3) {
            *part *= BROKEN_DARK;
        }
    }
    let look = Appearance::Primitive {
        shape: PrimitiveShape::Prop(model),
        size,
        color,
    };
    let physics = context.ports.physics.as_mut();
    let body = (physics.capabilities().collisions)
        .then(|| {
            let body = physics
                .create_body(BodyDesc::new(BodyKind::Static, transform))
                .ok()?;
            let half_extents_m = size * 0.5;
            let _ = physics.add_collider(body, ColliderDesc::new(Shape::Cuboid { half_extents_m }));
            Some(body)
        })
        .flatten();
    let (entity, _) = spawn_replicated(context.world, transform, look);
    Put {
        entity,
        body,
        broken,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(east_m: f64, north_m: f64, up_m: f64) -> Geodetic {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 0.0));
        offset(&frame, east_m, north_m, up_m)
    }

    #[test]
    fn a_picture_is_of_what_is_large_enough_in_it() {
        let eyes = at(0.0, 0.0, 1.6);
        let arch = at(0.0, 60.0, 9.0);
        let look =
            |heading_rad: f64, lens_rad: f64| framed(eyes, (heading_rad, 0.1), lens_rad, arch, 8.0);
        assert_eq!(look(0.0, 0.96), Framed::Well);
        assert_eq!(look(0.6, 0.96), Framed::Well);
        assert_eq!(look(1.0, 0.96), Framed::Outside);
        assert_eq!(look(0.3, 0.2), Framed::Outside);
        // Something small far off has to be drawn closer.
        let gull = at(0.0, 60.0, 9.0);
        let gull = |lens_rad: f64| framed(eyes, (0.0, 0.1), lens_rad, gull, 1.0);
        assert_eq!(gull(0.96), Framed::Small);
        assert_eq!(gull(0.25), Framed::Well);
        // Whoever stands before a wall has nothing else in the picture.
        let wall = framed(eyes, (0.9, 0.0), 0.5, at(0.0, 5.0, 6.0), 30.0);
        assert_eq!(wall, Framed::Well);
    }

    #[test]
    fn who_is_followed_looks_round_now_and_then() {
        let mut wary = Wary {
            in_s: 10.0,
            ..Wary::default()
        };
        let mut looked = 0;
        for _ in 0..600 {
            looked += usize::from(wary.looks_round(0.1, 0.5, 10.0));
        }
        // About three seconds of every thirteen.
        assert!((90..180).contains(&looked), "{looked}");
        assert!((wary.back_rad - 0.5 - std::f64::consts::PI).abs() < 1e-9);
    }
}
