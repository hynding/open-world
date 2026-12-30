//! The people near enough to see walk, drawn limb by limb.

use super::coarse::Fineness;
use super::mesh::{Cloth, Looks, MADE_FOR_M, Part};
use super::pose::{
    Frames, Mount, PADDLES_M, PADDLES_RAD, PEDALS_TURN_M, Pose, SHIMMIES_M, STROKES_M, stride_m,
};
use super::worn::Costume;
use ow_built::Escalator;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_render::RenderPort;
use ow_port_render::{InstanceDesc, InstanceHandle, MaterialHandle, MeshHandle, RenderError};
use ow_session::{NetId, StandIn};
use std::collections::{BTreeMap, HashMap};
use std::f32::consts::TAU;

/// How near someone comes to be drawn limb by limb, and how far they go to
/// be drawn as one piece again, in metres.
const NEAR_M: (f64, f64) = (45.0, 50.0);
/// The most people drawn limb by limb at once.
const PEOPLE_AT_MOST: usize = 48;
/// How quickly how fast someone looks to go follows how fast they go, and
/// how quickly they change from one way of standing to another, per second.
const SPEED_FOLLOWS_PER_S: f32 = 9.0;
const SETTLES_PER_S: f32 = 7.0;
/// Someone who is this much further on at the next frame has been put there,
/// in metres.
const PUT_THERE_M: f64 = 3.0;
/// How far from the slope of an escalator the feet of someone it carries may be, in
/// metres.
const ON_ESCALATOR_M: f64 = 0.4;
/// Slower than this someone stands, in metres per second.
const STANDS_M_S: f32 = 0.08;
/// How often someone with a guitar strikes its strings, per second.
const STRUMS_PER_S: f32 = 1.6;
/// How often someone who dances sways to one side and back in a second.
const SWAYS_PER_S: f32 = 1.1;
/// How often someone who calls for help waves, in times a second.
const WAVES_PER_S: f32 = 0.9;
/// How often the hand of someone who tells something opens, in times a second.
const TELLS_PER_S: f32 = 0.45;
/// How far apart two who talk stand at most and at least, in metres, and how long each has the
/// word, in seconds.
const TALK_WITHIN_M: (f64, f64) = (0.6, 1.9);
const HAS_THE_WORD_S: f64 = 4.5;
/// How straight each of them faces the other one, as the cosine of an angle.
const FACES_COS: f64 = 0.9;
/// How long somebody takes to roll over, in seconds.
const ROLLS_S: f32 = 0.7;
/// Slower than this nobody leans into a turn, in metres per second.
const LEANS_FROM_M_S: f32 = 1.8;
/// The share of what would hold them that runners lean into a turn and into speeding
/// up, and the most they lean for either, in radians.
const LEANS_SHARE: (f32, f32) = (0.55, 0.45);
const LEANS_MOST_RAD: (f32, f32) = (0.2, 0.16);
/// How quickly they come to lean, per second.
const LEANS_PER_S: f32 = 7.0;
const GRAVITY_M_S2: f32 = 9.81;
/// A joint that turned less than this has not moved, in radians.
const STILL_RAD: f32 = 0.004;

/// Someone to draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Body {
    /// Where they are and which way they face, their feet at `drop_m` below.
    pub(crate) at: Transform,
    /// How they hold themselves.
    pub(crate) kind: StandIn,
    /// How tall they are, in metres.
    pub(crate) height_m: f32,
    /// How far under their place their feet are, in metres.
    pub(crate) drop_m: f32,
    /// The colour of their shirt.
    pub(crate) shirt: [f32; 4],
    /// Whether they have something in their right hand.
    pub(crate) carries: bool,
    /// Whether they hold that hand up before the shoulder.
    pub(crate) raises: bool,
    /// Whether they hold their umbrella over them.
    pub(crate) umbrella: bool,
    /// What they steer by its bars, if they sit on such a thing.
    pub(crate) mount: Option<Mount>,
}

struct Drawn {
    parts: Vec<InstanceHandle>,
    fineness: Fineness,
    body: Body,
    pose: Pose,
    /// How they stood when they last changed how they hold themselves, and
    /// how much of the change is done.
    left: Pose,
    settled: f32,
    /// How far through a stride they are, in radians.
    turns_rad: f32,
    /// Whether they are telling somebody something, and how far through a gesture they are, in
    /// radians.
    tells: bool,
    told_rad: f32,
    /// How fast they look to go, in metres per second, backwards if below 0.
    speed_m_s: f32,
    /// How far they lean on ahead and to the right for how they move, in radians.
    sways_rad: (f32, f32),
}

/// The people drawn limb by limb.
#[derive(Default)]
pub(crate) struct People {
    drawn: BTreeMap<NetId, Drawn>,
    meshes: HashMap<(Part, Fineness), MeshHandle>,
    /// Where they are looked at from. Nobody is near while nobody looks.
    eye: Option<DVec3>,
    /// How long this frame is, in seconds.
    dt: f32,
    /// How long people have been looked at, in seconds: who has the word follows from it.
    seconds: f64,
    /// The escalators near, and how each carries whoever stands on it, in metres per
    /// second.
    escalators: Vec<(Escalator, DVec3)>,
    /// Whether they are ghosts, who cast no shadow.
    are_ghosts: bool,
}

impl People {
    /// People who are ghosts, and cast no shadow.
    pub(crate) fn of_ghosts() -> Self {
        Self {
            are_ghosts: true,
            ..Self::default()
        }
    }

    /// Says where the world is looked at from, and how many seconds after
    /// the last time that is.
    pub(crate) fn look(&mut self, eye: Option<DVec3>, dt_seconds: f64) {
        self.eye = eye;
        self.dt = dt_seconds.clamp(0.0, 0.25) as f32;
        self.seconds += f64::from(self.dt);
    }

    /// Says which escalators there are, and how each carries whoever stands on it, in
    /// metres per second.
    pub(crate) fn carry_on(&mut self, escalators: Vec<(Escalator, DVec3)>) {
        self.escalators = escalators;
    }

    /// Whether somebody who stands talks with somebody who stands before them, and has the word.
    fn has_the_word(&self, id: NetId, body: &Body) -> bool {
        let stands = |id: &NetId| {
            let drawn = self.drawn.get(id);
            drawn.is_some_and(|drawn| drawn.speed_m_s.abs() < STANDS_M_S)
        };
        if body.kind != StandIn::Person || !stands(&id) {
            return false;
        }
        let ahead = |at: &Transform| at.rotation.rotate(-Vec3::Z).as_dvec3();
        let other = self.drawn.iter().find(|(other_id, other)| {
            let to = other.body.at.translation - body.at.translation;
            let away_m = to.length();
            **other_id != id
                && (TALK_WITHIN_M.0..TALK_WITHIN_M.1).contains(&away_m)
                && other.body.kind == StandIn::Person
                && stands(other_id)
                && ahead(&body.at).dot(to) > FACES_COS * away_m
                && ahead(&other.body.at).dot(to) < -FACES_COS * away_m
        });
        other.is_some_and(|(other_id, _)| {
            // No two pairs take turns at the same moment.
            let pair = id.0.wrapping_add(other_id.0) % 7;
            let turn = (self.seconds / HAS_THE_WORD_S + f64::from(pair as u32) * 0.31) as u64;
            turn.is_multiple_of(2) == (id < *other_id)
        })
    }

    /// How someone is carried by what they stand on, in metres per second.
    fn carried_m_s(&self, body: &Body) -> DVec3 {
        let up = body.at.rotation.rotate(Vec3::Y).as_dvec3();
        let feet = body.at.translation - up * f64::from(body.drop_m);
        let under = |(escalator, _): &&(Escalator, DVec3)| {
            let over_m = escalator.over_m(feet);
            over_m.is_some_and(|over_m| over_m.abs() < ON_ESCALATOR_M)
        };
        let on = self.escalators.iter().find(under);
        on.map_or(DVec3::ZERO, |(_, m_s)| *m_s)
    }

    /// Whether someone at a place is near enough to be drawn limb by limb.
    pub(crate) fn is_near(&self, id: NetId, at: DVec3) -> bool {
        let Some(eye) = self.eye else {
            return false;
        };
        let known = self.drawn.contains_key(&id);
        let reach_m = if known { NEAR_M.1 } else { NEAR_M.0 };
        (known || self.drawn.len() < PEOPLE_AT_MOST) && eye.distance(at) < reach_m
    }

    /// How fine to draw somebody at a place in one piece who was drawn as fine as `was`.
    pub(crate) fn fineness(&self, at: DVec3, was: Option<Fineness>) -> Fineness {
        Fineness::seen(self.eye, at, was)
    }

    /// How many are drawn limb by limb.
    pub(crate) fn count(&self) -> usize {
        self.drawn.len()
    }

    /// Everybody drawn limb by limb.
    pub(crate) fn ids(&self) -> Vec<NetId> {
        self.drawn.keys().copied().collect()
    }

    /// Stops drawing someone limb by limb.
    pub(crate) fn remove(
        &mut self,
        id: NetId,
        render: &mut dyn RenderPort,
    ) -> Result<(), RenderError> {
        for part in self.drawn.remove(&id).into_iter().flat_map(|d| d.parts) {
            render.despawn_instance(part)?;
        }
        Ok(())
    }

    /// Draws someone. `material` gives the material of a colour.
    pub(crate) fn show(
        &mut self,
        id: NetId,
        body: Body,
        render: &mut dyn RenderPort,
        mut material: impl FnMut([f32; 4], &mut dyn RenderPort) -> Result<MaterialHandle, RenderError>,
    ) -> Result<(), RenderError> {
        let plays = |body: &Body| body.kind == StandIn::Strumming;
        let paddles = |body: &Body| body.kind == StandIn::Paddling;
        let looks = Looks::of(id.0)
            .in_helmet(body.mount.is_some())
            .with_guitar(plays(&body))
            .with_paddle(paddles(&body))
            .with_phone(body.kind == StandIn::Filming)
            .in_costume(Costume::of(body.kind))
            .under_umbrella(body.umbrella)
            .dressed_in(body.shirt);
        let holds = |body: &Body| {
            (
                plays(body),
                paddles(body),
                body.kind == StandIn::Filming,
                Costume::of(body.kind),
                body.umbrella,
            )
        };
        let wears = |body: &Body| (body.shirt, body.mount.is_some(), holds(body));
        let was = self.drawn.get(&id).map(|drawn| drawn.fineness);
        let fineness = Fineness::seen(self.eye, body.at.translation, was);
        let dressed = self
            .drawn
            .get(&id)
            .map(|drawn| (wears(&drawn.body), drawn.fineness));
        if dressed.is_some_and(|dressed| dressed != (wears(&body), fineness)) {
            // Another shirt is another material, a helmet, a guitar or an umbrella another
            // part, and whoever comes near has finer ones: they are drawn afresh, in the pose
            // they were in.
            let Some(mut drawn) = self.drawn.remove(&id) else {
                return Ok(());
            };
            for part in drawn.parts.drain(..) {
                render.despawn_instance(part)?;
            }
            drawn.parts =
                self.spawn(&body, (looks, fineness), &drawn.pose, render, &mut material)?;
            drawn.body.shirt = body.shirt;
            drawn.fineness = fineness;
            self.drawn.insert(id, drawn);
        }
        let dt = self.dt;
        let carried = self.carried_m_s(&body) * f64::from(dt);
        let tells = self.has_the_word(id, &body);
        if let Some(drawn) = self.drawn.get_mut(&id) {
            if drawn.goes(&body, dt, carried, tells) {
                let places = places(&body, looks, &drawn.pose);
                for (part, place) in drawn.parts.iter().zip(places) {
                    render.set_instance_transform(*part, place)?;
                }
            }
            return Ok(());
        }
        let pose = standing(&body, 0.0, 0.0);
        let parts = self.spawn(&body, (looks, fineness), &pose, render, &mut material)?;
        self.drawn.insert(
            id,
            Drawn {
                parts,
                fineness,
                body,
                pose,
                left: pose,
                settled: 1.0,
                // Nobody walks in step with whoever is beside them.
                turns_rad: (id.0 % 7) as f32,
                speed_m_s: 0.0,
                sways_rad: (0.0, 0.0),
                tells: false,
                told_rad: 0.0,
            },
        );
        Ok(())
    }

    fn spawn(
        &mut self,
        body: &Body,
        (looks, fineness): (Looks, Fineness),
        pose: &Pose,
        render: &mut dyn RenderPort,
        material: &mut impl FnMut([f32; 4], &mut dyn RenderPort) -> Result<MaterialHandle, RenderError>,
    ) -> Result<Vec<InstanceHandle>, RenderError> {
        let mut parts = Vec::new();
        for ((part, _), place) in Part::all(looks).zip(places(body, looks, pose)) {
            let mesh = match self.meshes.get(&(part, fineness)) {
                Some(mesh) => *mesh,
                None => {
                    let mesh = render.create_mesh(fineness.of(part).as_ref().clone())?;
                    self.meshes.insert((part, fineness), mesh);
                    mesh
                }
            };
            let cloth: Cloth = part.cloth();
            let material = material(looks.color(cloth, body.shirt), render)?;
            parts.push(render.spawn_instance(InstanceDesc {
                casts_shadows: !self.are_ghosts,
                ..InstanceDesc::new(mesh, material, place)
            })?);
        }
        Ok(parts)
    }
}

/// Where each part of someone goes, in the order of [`Part::all`].
fn places(body: &Body, looks: Looks, pose: &Pose) -> impl Iterator<Item = Transform> {
    let frames = Frames::of(pose);
    let scale = body.height_m / MADE_FOR_M;
    let (at, drop) = (body.at, Vec3::new(0.0, body.drop_m, 0.0));
    Part::all(looks).map(move |(_, joint)| {
        let (from, turned) = frames.at(joint);
        Transform {
            translation: at.translation + at.rotation.rotate(from * scale - drop).as_dvec3(),
            rotation: (at.rotation * turned).normalize(),
            scale: Vec3::splat(scale),
        }
    })
}

/// How someone holds themselves who goes at a speed and is so far through a
/// stride.
fn standing(body: &Body, speed_m_s: f32, turns_rad: f32) -> Pose {
    let walks = if speed_m_s.abs() < STANDS_M_S {
        Pose::standing()
    } else {
        Pose::walking(speed_m_s, turns_rad)
    };
    match body.kind {
        StandIn::Person if body.umbrella || body.raises => walks.under_umbrella(),
        StandIn::Person if body.carries => walks.carrying(),
        StandIn::Person => walks,
        StandIn::Guarding => walks.guarding(),
        StandIn::Strumming => walks.strumming(turns_rad),
        StandIn::Dancing => Pose::dancing(turns_rad),
        StandIn::Drumming => walks.drumming(turns_rad),
        StandIn::BearingFlag => walks.holding(true),
        StandIn::Gowned => walks.holding(false),
        StandIn::Ghost | StandIn::Witch => walks,
        StandIn::Climbing => Pose::climbing(turns_rad),
        StandIn::Struggling => Pose::struggling(turns_rad),
        StandIn::OnLadder => Pose::on_ladder(turns_rad),
        StandIn::Vaulting => Pose::vaulting(),
        StandIn::Crouching => walks.crouching(),
        StandIn::Rolling => Pose::rolling(turns_rad),
        StandIn::Hanging => Pose::hanging(turns_rad),
        StandIn::Swimming => Pose::swimming(speed_m_s, turns_rad),
        StandIn::Paddling => Pose::paddling(turns_rad),
        StandIn::Riding => body.mount.map_or(Pose::of(StandIn::Riding), |mount| {
            Pose::on(mount, turns_rad)
        }),
        kind => Pose::of(kind),
    }
}

impl Drawn {
    /// Has somebody on their feet lean into a turn and into speeding up by
    /// `gains_m_s2`, as runners do.
    fn sways(&mut self, body: &Body, gains_m_s2: f32, dt: f32) {
        let is_afoot = matches!(body.kind, StandIn::Person | StandIn::Crouching);
        let wanted = if is_afoot && self.speed_m_s > LEANS_FROM_M_S {
            let faced = body.at.rotation.rotate(-Vec3::Z);
            let was = self.body.at.rotation.rotate(-Vec3::Z);
            let up = body.at.rotation.rotate(Vec3::Y);
            let right_rad_s = -was.cross(faced).dot(up).clamp(-1.0, 1.0).asin() / dt;
            let (turning, speeding) = LEANS_SHARE;
            let (aside, ahead) = LEANS_MOST_RAD;
            (
                (gains_m_s2 / GRAVITY_M_S2 * speeding).clamp(-ahead, ahead),
                (self.speed_m_s * right_rad_s / GRAVITY_M_S2 * turning).clamp(-aside, aside),
            )
        } else {
            (0.0, 0.0)
        };
        let share = (LEANS_PER_S * dt).min(1.0);
        self.sways_rad.0 += (wanted.0 - self.sways_rad.0) * share;
        self.sways_rad.1 += (wanted.1 - self.sways_rad.1) * share;
    }

    /// Moves them on to where they are now, `dt` seconds later, and says
    /// whether anything of them moved. `carried` is how far what they stand on took them
    /// meanwhile, in metres.
    fn goes(&mut self, body: &Body, dt: f32, carried: DVec3, tells: bool) -> bool {
        let went = body.at.translation - self.body.at.translation;
        let went_m = went.length();
        if went_m < PUT_THERE_M && dt > 0.0 {
            // Along the ground, and backwards if they face the other way.
            let up = body.at.rotation.rotate(Vec3::Y).as_dvec3();
            let walked = went - carried;
            let level = walked - up * walked.dot(up);
            let ahead = body.at.rotation.rotate(-Vec3::Z).as_dvec3();
            let back = level.dot(ahead) < -0.5 * level.length();
            let along_m = level.length() as f32 * if back { -1.0 } else { 1.0 };
            let share = (SPEED_FOLLOWS_PER_S * dt).min(1.0);
            let was_m_s = self.speed_m_s;
            self.speed_m_s += (along_m / dt - self.speed_m_s) * share;
            self.sways(body, (self.speed_m_s - was_m_s) / dt, dt);
            let stride = if body.kind == StandIn::Swimming {
                STROKES_M
            } else if body.kind == StandIn::Paddling {
                PADDLES_M
            } else if body.kind == StandIn::Hanging {
                SHIMMIES_M
            } else if body.kind == StandIn::Riding {
                PEDALS_TURN_M
            } else {
                stride_m(self.speed_m_s)
            };
            let mut turns = along_m / stride * TAU;
            if body.kind == StandIn::Paddling {
                // Turning a board takes strokes as well.
                let faced = body.at.rotation.rotate(-Vec3::Z);
                let was = self.body.at.rotation.rotate(-Vec3::Z);
                turns += was.cross(faced).length().min(1.0).asin() / PADDLES_RAD * TAU;
            }
            self.turns_rad = if body.kind == StandIn::OnLadder {
                // How far up or down they have come, in metres.
                self.turns_rad + went.dot(up) as f32
            } else if body.kind != StandIn::Climbing {
                (self.turns_rad + turns).rem_euclid(TAU)
            } else if self.body.kind == StandIn::Climbing {
                // How far up they have come, in metres.
                self.turns_rad + went.dot(up).max(0.0) as f32
            } else {
                0.0
            };
        }
        if body.kind == StandIn::Rolling {
            // Once over from where they came down, and no farther.
            let from = if self.body.kind == StandIn::Rolling {
                self.turns_rad
            } else {
                0.0
            };
            self.turns_rad = (from + TAU / ROLLS_S * dt).min(TAU);
        }
        if body.kind == StandIn::Strumming {
            self.turns_rad = (self.turns_rad + STRUMS_PER_S * TAU * dt).rem_euclid(TAU);
        }
        if body.kind == StandIn::Struggling {
            self.turns_rad = (self.turns_rad + WAVES_PER_S * TAU * dt).rem_euclid(TAU);
        }
        if body.kind == StandIn::Dancing {
            self.turns_rad = (self.turns_rad + SWAYS_PER_S * TAU * dt).rem_euclid(TAU);
        }
        let changes = body.kind != self.body.kind
            || body.carries != self.body.carries
            || body.raises != self.body.raises
            || body.umbrella != self.body.umbrella
            || body.mount != self.body.mount;
        if changes || tells != self.tells {
            self.tells = tells;
            self.told_rad = 0.0;
            self.left = self.pose;
            // Whoever has rolled over is the right way up again.
            self.left.tips_rad = ow_math::wrap_angle(f64::from(self.left.tips_rad)) as f32;
            self.settled = 0.0;
        }
        self.settled = (self.settled + SETTLES_PER_S * dt).min(1.0);
        self.told_rad += TELLS_PER_S * TAU * dt;
        let mut wanted = standing(body, self.speed_m_s, self.turns_rad)
            .swayed(self.sways_rad.0, self.sways_rad.1);
        if tells {
            wanted = wanted.telling(self.told_rad);
        }
        let pose = if self.settled < 1.0 {
            self.left.toward(&wanted, self.settled)
        } else {
            wanted
        };
        let moved = body.at != self.body.at
            || body.height_m != self.body.height_m
            || pose.apart_rad(&self.pose) > STILL_RAD;
        self.body = *body;
        if moved {
            self.pose = pose;
        }
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullRender;
    use ow_port_render::MaterialDesc;

    fn someone(z: f64) -> Body {
        Body {
            at: Transform::from_translation(DVec3::new(0.0, 0.0, z)),
            kind: StandIn::Person,
            height_m: 1.8,
            drop_m: 0.0,
            shirt: [0.7, 0.2, 0.2, 1.0],
            carries: false,
            raises: false,
            umbrella: false,
            mount: None,
        }
    }

    /// How many parts somebody is drawn with: what they wear decides it.
    fn parts_of(id: NetId) -> usize {
        Part::all(Looks::of(id.0)).count()
    }

    #[test]
    fn someone_who_walks_swings_their_legs_and_stops_when_they_stop() {
        let mut render = NullRender::new();
        let mut people = People::default();
        let id = NetId(5);
        assert!(!people.is_near(id, DVec3::ZERO), "nobody looks yet");
        let mut turned = Vec::new();
        for frame in 0..120 {
            let seconds = f64::from(frame) / 60.0;
            people.look(Some(DVec3::ZERO), 1.0 / 60.0);
            // Walks north for a second, and stands.
            let body = someone(-1.4 * seconds.min(1.0));
            assert!(people.is_near(id, body.at.translation));
            people
                .show(id, body, &mut render, |color, render| {
                    render.create_material(MaterialDesc::colored(color))
                })
                .unwrap();
            turned.push(people.drawn[&id].pose);
        }
        let swing = |poses: &[Pose]| {
            let hips = poses.iter().map(|pose| pose.sides[0].hip_rad);
            hips.clone().fold(f32::MIN, f32::max) - hips.fold(f32::MAX, f32::min)
        };
        assert!(swing(&turned[20..60]) > 0.4, "{}", swing(&turned[20..60]));
        assert!(swing(&turned[110..]) < 1e-3);
        let parts = parts_of(id);
        assert_eq!(render.stats().instances, parts);
        assert!(
            render.stats().meshes <= parts - 5,
            "both sides share a mesh"
        );
        people.look(Some(DVec3::new(80.0, 0.0, 0.0)), 1.0);
        assert!(!people.is_near(id, DVec3::ZERO));
        people.remove(id, &mut render).unwrap();
        assert_eq!((render.stats().instances, people.count()), (0, 0));
    }

    #[test]
    fn two_who_stand_face_to_face_take_turns_to_talk() {
        let talks = |facing: bool| {
            let mut render = NullRender::new();
            let mut people = People::default();
            let turned = ow_math::Quat::from_axis_angle(Vec3::Y, std::f32::consts::PI);
            let mut told = [0, 0];
            for _ in 0..1_200 {
                people.look(Some(DVec3::ZERO), 1.0 / 60.0);
                let mut other = someone(-1.2);
                if facing {
                    other.at.rotation = turned;
                }
                for (id, body) in [(NetId(5), someone(0.0)), (NetId(6), other)] {
                    let material = |color, render: &mut dyn RenderPort| {
                        render.create_material(MaterialDesc::colored(color))
                    };
                    people.show(id, body, &mut render, material).unwrap();
                }
                let tells = [5, 6].map(|id| people.drawn[&NetId(id)].tells);
                assert!(!(tells[0] && tells[1]), "both at once");
                for (told, tells) in told.iter_mut().zip(tells) {
                    *told += u32::from(tells);
                }
            }
            told
        };
        let told = talks(true);
        assert!(told[0] > 300 && told[1] > 300, "{told:?}");
        assert_eq!(talks(false), [0, 0]);
    }

    #[test]
    fn someone_who_stands_on_an_escalator_does_not_walk() {
        let escalator = Escalator {
            foot: DVec3::ZERO,
            head: DVec3::new(0.0, 5.0, -8.0),
            up: DVec3::Y,
            half_wide_m: 0.9,
            steps: 20,
            is_up: true,
        };
        let goes = escalator.moves_m_s(0.5);
        let ride = |carrying: Vec<(Escalator, DVec3)>, walks_m_s: f64| {
            let mut render = NullRender::new();
            let mut people = People::default();
            people.carry_on(carrying);
            let id = NetId(5);
            for frame in 0..120 {
                let on = goes + escalator.slope() * walks_m_s;
                people.look(Some(DVec3::ZERO), 1.0 / 60.0);
                let body = Body {
                    at: Transform::from_translation(on * (f64::from(frame) / 60.0)),
                    ..someone(0.0)
                };
                people
                    .show(id, body, &mut render, |color, render| {
                        render.create_material(MaterialDesc::colored(color))
                    })
                    .unwrap();
            }
            people.drawn[&id].speed_m_s
        };
        assert!(ride(vec![(escalator, goes)], 0.0).abs() < 1e-3);
        assert!(ride(vec![(escalator, goes)], 1.4) > 1.0);
        assert!(ride(Vec::new(), 0.0) > 0.3);
    }

    #[test]
    fn a_guitar_comes_with_whoever_plays_it_and_goes_when_they_stop() {
        let mut render = NullRender::new();
        let mut people = People::default();
        let id = NetId(6);
        let mut show = |kind: StandIn, frames: u32| {
            let mut arms = Vec::new();
            for _ in 0..frames {
                people.look(Some(DVec3::ZERO), 1.0 / 60.0);
                let body = Body {
                    kind,
                    ..someone(0.0)
                };
                people
                    .show(id, body, &mut render, |color, render| {
                        render.create_material(MaterialDesc::colored(color))
                    })
                    .unwrap();
                arms.push(people.drawn[&id].pose.sides[1].shoulder_rad);
            }
            let most = arms.iter().copied().fold(f32::MIN, f32::max);
            let least = arms.iter().copied().fold(f32::MAX, f32::min);
            (render.stats().instances, most - least)
        };
        let alone = parts_of(id);
        assert_eq!(show(StandIn::Person, 2).0, alone);
        show(StandIn::Strumming, 30);
        let (parts, swings) = show(StandIn::Strumming, 60);
        assert_eq!(parts, alone + 1);
        assert!(swings > 0.15, "{swings}");
        show(StandIn::Person, 30);
        assert_eq!(show(StandIn::Person, 10), (alone, 0.0));
        show(StandIn::Filming, 30);
        assert_eq!(show(StandIn::Filming, 10), (alone + 1, 0.0));
        show(StandIn::Dancing, 30);
        let (parts, swings) = show(StandIn::Dancing, 90);
        assert!(parts == alone && swings > 0.15, "{parts} {swings}");
    }

    #[test]
    fn someone_put_elsewhere_does_not_run_there() {
        let mut render = NullRender::new();
        let mut people = People::default();
        let id = NetId(9);
        for z in [0.0, 0.0, -30.0, -30.0] {
            people.look(Some(DVec3::ZERO), 1.0 / 60.0);
            people
                .show(id, someone(z), &mut render, |color, render| {
                    render.create_material(MaterialDesc::colored(color))
                })
                .unwrap();
            assert_eq!(people.drawn[&id].speed_m_s, 0.0);
        }
    }
}
