//! The people near enough to see walk, drawn limb by limb.

use super::coarse::Fineness;
use super::feet::{Steps, TOES_M, Went, is_afoot};
use super::figure::{Figure, Fit};
use super::form::eased;
use super::hand::Fingers;
use super::looks::{Cloth, Looks};
use super::manner::{Arms, Hands, Manner, Stance, waving};
use super::mesh::{MADE_FOR_M, Part, built};
use super::pose::{
    Frames, KAYAKS_M, Mount, PADDLES_M, PADDLES_RAD, PEDALS_TURN_M, Pose, SHIMMIES_M, STROKES_M,
    hand_of, raised_hand_of, stride_m,
};
use super::worn::Costume;
use crate::gait::{GroundAsked, GroundFound};
use ow_built::Escalator;
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_render::{
    Finish, InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshHandle, RenderError,
    RenderPort, TextureHandle,
};
use ow_session::{Guise, NetId, StandIn};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::f32::consts::TAU;

/// How near someone comes to be drawn limb by limb, and how far they go to
/// be drawn as one piece again, in metres.
const NEAR_M: (f64, f64) = (45.0, 50.0);
/// The same of whoever looks like a character, whom no one piece looks like.
const CHARACTER_NEAR_M: (f64, f64) = (180.0, 190.0);
/// The most people drawn limb by limb at once.
const PEOPLE_AT_MOST: usize = 48;
/// How quickly how fast someone looks to go follows how fast they go, and
/// how quickly they change from one way of standing to another, per second.
const SPEED_FOLLOWS_PER_S: f32 = 9.0;
const SETTLES_PER_S: f32 = 7.0;
/// The same of whoever sits down or stands up, or gets on something to ride.
const SITS_PER_S: f32 = 1.45;
/// How far off somebody was at most who goes to where they sit or stand now rather than being
/// there at once, in metres.
const GOES_THERE_M: (f64, f64) = (0.03, 2.2);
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
/// How high the eyes are, as a share of how tall somebody is.
const EYES_UP: f32 = 0.94;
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

/// How quickly somebody shifts from one way of standing about to another, turns their head and
/// lifts a hand to greet, per second.
const SHIFTS_PER_S: f32 = 1.5;
const LOOKS_PER_S: f32 = 4.5;
const GREETS_PER_S: f32 = 5.0;
/// How long somebody has stood before they stand about, in seconds.
const STANDS_ABOUT_AFTER_S: f32 = 1.2;
/// How near somebody else catches the eye, how near they are greeted, both in metres, and for
/// how long they are, in seconds.
const NOTICES_M: f64 = 4.0;
const GREETS_M: (f64, f64) = (1.3, 4.5);
const GREETS_FOR_S: f32 = 1.7;
/// How far a head turns aside, and how far up or down, in radians.
const HEAD_TURNS_RAD: (f32, f32) = (1.15, 0.5);
/// How far down somebody looks who reads what is in their hand, and how far they nod.
const READS_RAD: (f32, f32) = (0.12, -0.42);
const NODS_RAD: f32 = 0.22;
/// How often somebody breathes at rest and out of breath, per second, and how long running
/// takes to put them out of it and rest to bring them back, in seconds.
const BREATHS_PER_S: (f32, f32) = (0.24, 0.75);
const PUFFED_AFTER_S: f32 = 14.0;
const RESTED_AFTER_S: f32 = 20.0;
const PUFFS_FROM_M_S: f32 = 2.4;
/// How often a mouth opens in talk, per second.
const SAYS_PER_S: f64 = 3.1;

/// What a part of somebody is of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Stuff {
    /// Its colour, linear.
    pub(crate) color: [f32; 4],
    /// What is seen of it from close by.
    pub(crate) finish: Option<Finish>,
}

impl Stuff {
    /// Something of a colour with nothing to be seen on it.
    pub(crate) fn plain(color: [f32; 4]) -> Self {
        Self {
            color,
            finish: None,
        }
    }
}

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
    /// How they look, if somebody said.
    pub(crate) guise: Option<Guise>,
    /// Whether they are the one who looks.
    pub(crate) is_own: bool,
}

/// Who else is there for somebody.
#[derive(Debug, Clone, Copy, Default)]
struct Company {
    /// Whether they talk with somebody, and have the word.
    talks: bool,
    has_the_word: bool,
    /// Whoever catches their eye: the number, how far to the left and up their face is, in
    /// radians, and how far away they are, in metres.
    sees: Option<(u64, (f32, f32), f64)>,
}

struct Drawn {
    parts: Vec<InstanceHandle>,
    /// What they look like instead, if they are drawn as a character.
    character: Vec<InstanceHandle>,
    fineness: Fineness,
    body: Body,
    pose: Pose,
    /// How they stood when they last changed how they hold themselves, and
    /// how much of the change is done.
    left: Pose,
    settled: f32,
    /// How they hold themselves but for their face, their breath and a greeting.
    held: Pose,
    /// How far through a stride they are, in radians.
    turns_rad: f32,
    /// Where they have put their feet, how far apart their shoulders and hips are, as shares of
    /// most people's,
    /// and whether they were on their feet when they last changed how they hold themselves.
    steps: Steps,
    shoulders: f32,
    wide: f32,
    was_afoot: bool,
    /// Whether they are telling somebody something, and how far through a gesture they are, in
    /// radians.
    tells: bool,
    told_rad: f32,
    /// How fast they look to go, in metres per second, backwards if below 0.
    speed_m_s: f32,
    /// How far they lean on ahead and to the right for how they move, in radians.
    sways_rad: (f32, f32),
    manner: Manner,
    stance: Stance,
    /// How quickly they change to how they hold themselves now, per second.
    settles_per_s: f32,
    /// Where they were before they got on or off a seat, seen from where they are now, and
    /// whether it is the knees that they do so with.
    came_from: Option<Transform>,
    bends: bool,
    /// How long they have stood, in seconds.
    stood_s: f32,
    /// Which way their head is turned, to the left and up, in radians.
    face_rad: (f32, f32),
    /// How far through a breath they are, in radians, and how much they are out of it.
    breath_rad: f32,
    puffed: f32,
    /// How much of a greeting they are at, and for how long they have greeted, in seconds.
    greets: f32,
    greeted_s: f32,
    /// Whether that is a wave.
    waves: bool,
}

/// A character as the renderer has it.
struct Character {
    fit: Fit,
    parts: Vec<(MeshHandle, MaterialHandle)>,
    materials: Vec<MaterialHandle>,
    textures: Vec<TextureHandle>,
}

/// The characters that the mods of a world bring, as far as anybody near looks like one.
#[derive(Default)]
struct Characters {
    /// By number. Of `None` nothing came that can be drawn.
    here: BTreeMap<u8, Option<Character>>,
    /// Those that somebody looks like and that are not here.
    wanted: BTreeSet<u8>,
}

impl Characters {
    fn of(&self, guise: Option<Guise>) -> Option<&Character> {
        self.here.get(&guise?.figure()?)?.as_ref()
    }
}

/// The people drawn limb by limb.
#[derive(Default)]
pub(crate) struct People {
    characters: Characters,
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

    /// How far the right hand of somebody is from where it is when they stand still, in metres as
    /// they face: what is in it goes along.
    pub(crate) fn hand_off_m(&self, id: NetId) -> Vec3 {
        let drawn = self.drawn.get(&id);
        drawn.map_or(Vec3::ZERO, Drawn::hand_off_m)
    }

    /// The places where the ground has to be known for the feet of everybody drawn limb by limb.
    pub(crate) fn asks_ground(&self, all: &mut Vec<GroundAsked>) {
        // From far off nobody sees what their feet are on.
        let near = (self.drawn.iter()).filter(|(_, drawn)| drawn.fineness != Fineness::Far);
        for (id, drawn) in near {
            let toes_m = TOES_M * size_of(&drawn.body);
            drawn.steps.feet.asks(*id, toes_m, all);
        }
    }

    /// Takes in what the ground is like at one of them.
    pub(crate) fn found_ground(&mut self, found: &GroundFound) {
        if let Some(drawn) = self.drawn.get_mut(&found.asked.id) {
            drawn.steps.feet.found(found);
        }
    }

    /// Who there is for somebody: whom they talk with, who stands before somebody who stands, and
    /// else who is nearest before them.
    fn company(&self, id: NetId, body: &Body) -> Company {
        let mut company = Company::default();
        let stands = |id: &NetId| {
            let drawn = self.drawn.get(id);
            drawn.is_some_and(|drawn| drawn.speed_m_s.abs() < STANDS_M_S)
        };
        let ahead = |at: &Transform| at.rotation.rotate(-Vec3::Z).as_dvec3();
        let is_standing = body.kind == StandIn::Person && stands(&id);
        let own_ahead = ahead(&body.at);
        let (own_up, own_right) = (
            body.at.rotation.rotate(Vec3::Y).as_dvec3(),
            body.at.rotation.rotate(Vec3::X).as_dvec3(),
        );
        let mut nearest_m = GREETS_M.1;
        for (other_id, other) in &self.drawn {
            let to = other.body.at.translation - body.at.translation;
            let away_m = to.length();
            if *other_id == id || away_m >= nearest_m || company.talks {
                continue;
            }
            // From eye to eye.
            let up_m = to.dot(own_up) + f64::from((other.body.height_m - body.height_m) * EYES_UP)
                - f64::from(other.body.drop_m - body.drop_m);
            let (on_m, right_m) = (to.dot(own_ahead), to.dot(own_right));
            let turned = (-right_m).atan2(on_m) as f32;
            let sees = (
                other_id.0,
                (turned, up_m.atan2(on_m.hypot(right_m)) as f32),
                away_m,
            );
            let talks = is_standing
                && (TALK_WITHIN_M.0..TALK_WITHIN_M.1).contains(&away_m)
                && other.body.kind == StandIn::Person
                && stands(other_id)
                && own_ahead.dot(to) > FACES_COS * away_m
                && ahead(&other.body.at).dot(to) < -FACES_COS * away_m;
            if talks {
                // No two pairs take turns at the same moment.
                let pair = id.0.wrapping_add(other_id.0) % 7;
                let turn = (self.seconds / HAS_THE_WORD_S + f64::from(pair as u32) * 0.31) as u64;
                company = Company {
                    talks: true,
                    has_the_word: turn.is_multiple_of(2) == (id < *other_id),
                    sees: Some(sees),
                };
            } else if turned.abs() < HEAD_TURNS_RAD.0 {
                nearest_m = away_m;
                company.sees = Some(sees);
            }
        }
        company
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
    pub(crate) fn is_near(&self, id: NetId, at: DVec3, guise: Option<Guise>) -> bool {
        let Some(eye) = self.eye else {
            return false;
        };
        let known = self.drawn.contains_key(&id);
        let (comes_m, goes_m) = if self.characters.of(guise).is_some() {
            CHARACTER_NEAR_M
        } else {
            NEAR_M
        };
        let reach_m = if known { goes_m } else { comes_m };
        (known || self.drawn.len() < PEOPLE_AT_MOST) && eye.distance(at) < reach_m
    }

    /// How fine to draw somebody at a place in one piece who was drawn as fine as `was`.
    pub(crate) fn fineness(&self, at: DVec3, was: Option<Fineness>) -> Fineness {
        Fineness::seen(self.eye, at, was)
    }

    /// Somebody who is drawn limb by limb, as they were drawn last.
    pub(crate) fn body_of(&self, id: NetId) -> Option<Body> {
        self.drawn.get(&id).map(|drawn| drawn.body)
    }

    /// Where somebody is drawn, which is on the way to a seat while they sit down.
    #[cfg(test)]
    pub(crate) fn seen_at(&self, id: NetId) -> Option<Transform> {
        self.drawn.get(&id).map(Drawn::seen_at)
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
        let gone = self.drawn.remove(&id).into_iter();
        for part in gone.flat_map(|drawn| drawn.parts.into_iter().chain(drawn.character)) {
            render.despawn_instance(part)?;
        }
        Ok(())
    }

    /// Takes the characters that somebody looks like and that have not come yet.
    pub(crate) fn take_wanted(&mut self) -> BTreeSet<u8> {
        std::mem::take(&mut self.characters.wanted)
    }

    /// Takes in the character of a number. With `None` there is none to be drawn, and whoever
    /// looks like it is drawn as the rest of their guise says.
    pub(crate) fn take_character(
        &mut self,
        number: u8,
        figure: Option<Figure>,
        render: &mut dyn RenderPort,
    ) -> Result<(), RenderError> {
        // Whatever goes wrong, it is not tried again.
        self.characters.here.insert(number, None);
        if let Some(figure) = figure {
            let character = load(figure, render)?;
            self.characters.here.insert(number, Some(character));
        }
        Ok(())
    }

    /// Forgets all characters and whoever is drawn as one: the mods are others.
    pub(crate) fn forget_characters(
        &mut self,
        render: &mut dyn RenderPort,
    ) -> Result<(), RenderError> {
        let worn = self
            .drawn
            .iter()
            .filter(|(_, drawn)| !drawn.character.is_empty());
        let worn: Vec<NetId> = worn.map(|(id, _)| *id).collect();
        for id in worn {
            self.remove(id, render)?;
        }
        self.characters.wanted.clear();
        let gone = std::mem::take(&mut self.characters.here);
        for character in gone.into_values().flatten() {
            unload(character, render)?;
        }
        Ok(())
    }

    /// Draws someone. `material` gives the material of what something is of.
    pub(crate) fn show(
        &mut self,
        id: NetId,
        body: Body,
        render: &mut dyn RenderPort,
        mut material: impl FnMut(Stuff, &mut dyn RenderPort) -> Result<MaterialHandle, RenderError>,
    ) -> Result<(), RenderError> {
        if let Some(figure) = body.guise.and_then(|guise| guise.figure())
            && !self.are_ghosts
            && !self.characters.here.contains_key(&figure)
        {
            self.characters.wanted.insert(figure);
        }
        let as_character = !self.are_ghosts && self.characters.of(body.guise).is_some();
        let plays = |body: &Body| body.kind == StandIn::Strumming;
        let paddles = |body: &Body| body.kind == StandIn::Paddling;
        let kayaks = |body: &Body| body.kind == StandIn::Kayaking;
        let (seconds, dt) = (self.seconds, self.dt);
        let company = self.company(id, &body);
        // Whoever has been standing for a while stands about.
        let stance = self.drawn.get(&id).map_or(Stance::PLAIN, |drawn| {
            let stands_about = body.kind == StandIn::Person
                && !(body.raises || body.umbrella)
                && drawn.stood_s > STANDS_ABOUT_AFTER_S;
            if !stands_about {
                return Stance::PLAIN;
            }
            let hands = Hands {
                carries: body.carries,
                talks: company.talks,
                is_own: body.is_own,
            };
            drawn.manner.stance(seconds, hands)
        });
        let was = self.drawn.get(&id).map(|drawn| drawn.fineness);
        let fineness = Fineness::seen(self.eye, body.at.translation, was);
        let looks = Looks::with_guise(id.0, body.guise)
            .in_helmet(body.mount.is_some())
            .with_guitar(plays(&body))
            .with_paddle(paddles(&body))
            .with_two_blades(kayaks(&body))
            .with_phone(body.kind == StandIn::Filming)
            .in_costume(Costume::of(body.kind, body.shirt))
            .under_umbrella(body.umbrella)
            .reading(stance.arms == Arms::AtPhone)
            .seen_close(fineness == Fineness::Whole)
            .with_fingers(fingers_of(&body, stance.arms))
            .dressed_in(body.shirt)
            .as_tall_as(body.height_m);
        let looks = if body.mount == Some(Mount::Horse) || body.mount == Some(Mount::Motorcycle) {
            looks.in_trousers()
        } else {
            looks
        };
        let wide = if as_character {
            (1.0, 1.0)
        } else {
            built(looks)
        };
        let holds = |body: &Body| {
            (
                plays(body),
                (paddles(body), kayaks(body)),
                body.kind == StandIn::Filming,
                Costume::of(body.kind, body.shirt),
                body.umbrella,
            )
        };
        let wears = |body: &Body, stance: &Stance| {
            let reads = stance.arms == Arms::AtPhone;
            let is_child = Looks::is_of_a_child(body.height_m);
            let mount = body.mount.is_some();
            let fingers = fingers_of(body, stance.arms);
            let way = (is_child, mount, reads, fingers);
            (body.shirt, body.guise, way, holds(body))
        };
        let dressed = self.drawn.get(&id).map(|drawn| {
            let is_character = !drawn.character.is_empty();
            (
                wears(&drawn.body, &drawn.stance),
                drawn.fineness,
                is_character,
            )
        });
        if dressed.is_some_and(|dressed| dressed != (wears(&body, &stance), fineness, as_character))
        {
            // Another shirt is another material, a helmet, a guitar or an umbrella another
            // part, and whoever comes near has finer ones: they are drawn afresh, in the pose
            // they were in.
            let Some(mut drawn) = self.drawn.remove(&id) else {
                return Ok(());
            };
            for part in drawn.parts.drain(..).chain(drawn.character.drain(..)) {
                render.despawn_instance(part)?;
            }
            drawn.parts =
                self.spawn(&body, (looks, fineness), &drawn.pose, render, &mut material)?;
            drawn.character = self.spawn_character(&body, &drawn.pose, render)?;
            (drawn.body.shirt, drawn.body.guise) = (body.shirt, body.guise);
            drawn.fineness = fineness;
            drawn.manner = Manner::of(id.0, &looks);
            (drawn.shoulders, drawn.wide) = wide;
            self.drawn.insert(id, drawn);
        }
        let carried = self.carried_m_s(&body) * f64::from(dt);
        let character = self.characters.of(body.guise).filter(|_| as_character);
        if let Some(drawn) = self.drawn.get_mut(&id) {
            if drawn.goes(&body, (dt, seconds), carried, (company, stance)) {
                let body = Body {
                    at: drawn.seen_at(),
                    ..body
                };
                let places = places(&body, looks, &drawn.pose, as_character);
                for (part, (_, place)) in drawn.parts.iter().zip(places) {
                    render.set_instance_transform(*part, place)?;
                }
                if let Some(character) = character {
                    let bones = character.fit.bent(&Frames::of(&drawn.pose));
                    for part in &drawn.character {
                        render.set_instance_transform(*part, stands_at(&body))?;
                        render.set_instance_bones(*part, &bones)?;
                    }
                }
            }
            return Ok(());
        }
        let manner = Manner::of(id.0, &looks);
        let pose = standing(&body, (0.0, 0.0), &manner, Stance::PLAIN);
        let parts = self.spawn(&body, (looks, fineness), &pose, render, &mut material)?;
        let character = self.spawn_character(&body, &pose, render)?;
        self.drawn.insert(
            id,
            Drawn {
                parts,
                character,
                fineness,
                body,
                pose,
                left: pose,
                held: pose,
                settled: 1.0,
                // Nobody walks in step with whoever is beside them.
                turns_rad: (id.0 % 7) as f32,
                steps: Steps::default(),
                shoulders: wide.0,
                wide: wide.1,
                was_afoot: false,
                speed_m_s: 0.0,
                sways_rad: (0.0, 0.0),
                tells: false,
                told_rad: 0.0,
                manner,
                stance: Stance::PLAIN,
                settles_per_s: SETTLES_PER_S,
                came_from: None,
                bends: false,
                stood_s: 0.0,
                face_rad: (0.0, 0.0),
                breath_rad: (id.0 % 5) as f32,
                puffed: 0.0,
                greets: 0.0,
                greeted_s: 0.0,
                waves: false,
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
        material: &mut impl FnMut(Stuff, &mut dyn RenderPort) -> Result<MaterialHandle, RenderError>,
    ) -> Result<Vec<InstanceHandle>, RenderError> {
        let mut parts = Vec::new();
        let as_character = !self.are_ghosts && self.characters.of(body.guise).is_some();
        for (part, place) in places(body, looks, pose, as_character) {
            let part = fineness.plainer(part);
            let mesh = match self.meshes.get(&(part, fineness)) {
                Some(mesh) => *mesh,
                None => {
                    let mesh = render.create_mesh(fineness.of(part).as_ref().clone())?;
                    self.meshes.insert((part, fineness), mesh);
                    mesh
                }
            };
            let cloth: Cloth = part.cloth();
            let stuff = Stuff {
                color: looks.color(cloth, body.shirt),
                finish: fineness
                    .shows_finish()
                    .then(|| looks.finish(part))
                    .flatten(),
            };
            let material = material(stuff, render)?;
            parts.push(render.spawn_instance(InstanceDesc {
                casts_shadows: !self.are_ghosts,
                ..InstanceDesc::new(mesh, material, place)
            })?);
        }
        Ok(parts)
    }

    /// Draws somebody as the character they look like, if they do and it is here.
    fn spawn_character(
        &self,
        body: &Body,
        pose: &Pose,
        render: &mut dyn RenderPort,
    ) -> Result<Vec<InstanceHandle>, RenderError> {
        let character = self.characters.of(body.guise);
        let Some(character) = character.filter(|_| !self.are_ghosts) else {
            return Ok(Vec::new());
        };
        let bones = character.fit.bent(&Frames::of(pose));
        let mut parts = Vec::with_capacity(character.parts.len());
        for (mesh, material) in &character.parts {
            let desc = InstanceDesc::new(*mesh, *material, stands_at(body));
            let part = render.spawn_instance(desc)?;
            render.set_instance_bones(part, &bones)?;
            parts.push(part);
        }
        Ok(parts)
    }
}

/// Gives a character to the renderer.
fn load(figure: Figure, render: &mut dyn RenderPort) -> Result<Character, RenderError> {
    let mut character = Character {
        fit: figure.fit,
        parts: Vec::new(),
        materials: Vec::new(),
        textures: Vec::new(),
    };
    let fill = || {
        for texture in figure.textures {
            character.textures.push(render.create_texture(texture)?);
        }
        for from in figure.materials {
            let texture = |at: Option<usize>| character.textures.get(at?).copied();
            character
                .materials
                .push(render.create_material(MaterialDesc {
                    base_color_texture: texture(from.base_color_texture),
                    roughness_texture: texture(from.roughness_texture),
                    ..from.desc
                })?);
        }
        for part in figure.parts {
            if let Some(material) = character.materials.get(part.material) {
                let mesh = render.create_boned_mesh(part.mesh, part.bones)?;
                character.parts.push((mesh, *material));
            }
        }
        Ok(())
    };
    let filled = fill();
    if let Err(error) = filled {
        // The first thing that went wrong is the one to tell of.
        let _ = unload(character, render);
        return Err(error);
    }
    Ok(character)
}

fn unload(character: Character, render: &mut dyn RenderPort) -> Result<(), RenderError> {
    for (mesh, _) in character.parts {
        render.destroy_mesh(mesh)?;
    }
    for material in character.materials {
        render.destroy_material(material)?;
    }
    for texture in character.textures {
        render.destroy_texture(texture)?;
    }
    Ok(())
}

/// Where the middle between the feet of somebody is who is as tall as bodies are made, and how
/// much larger they are.
fn stands_at(body: &Body) -> Transform {
    let drop = body.at.rotation.rotate(Vec3::new(0.0, -body.drop_m, 0.0));
    Transform {
        translation: body.at.translation + drop.as_dvec3(),
        rotation: body.at.rotation.normalize(),
        scale: Vec3::splat(body.height_m / MADE_FOR_M),
    }
}

/// Where each part of someone goes, in the order of [`Part::all`]. Of a character only what it
/// has with it is.
fn places(
    body: &Body,
    looks: Looks,
    pose: &Pose,
    as_character: bool,
) -> impl Iterator<Item = (Part, Transform)> {
    let frames = Frames::built(pose, built(looks));
    let scale = body.height_m / MADE_FOR_M;
    let (at, drop) = (body.at, Vec3::new(0.0, body.drop_m, 0.0));
    let parts = Part::all(looks).filter(move |(part, _)| !as_character || part.is_with_anybody());
    parts.map(move |(part, joint)| {
        let (from, turned) = frames.at(joint);
        let place = Transform {
            translation: at.translation + at.rotation.rotate(from * scale - drop).as_dvec3(),
            rotation: (at.rotation * turned).normalize(),
            scale: part.stretch(looks).mul_elements(frames.stretch(joint)) * scale,
        };
        (part, place)
    })
}

/// What the left and the right hand of somebody do who holds their arms like this while they
/// stand about.
fn fingers_of(body: &Body, arms: Arms) -> [Fingers; 2] {
    use Fingers::{Closed, Loose, Straight};
    match body.kind {
        StandIn::Person if arms == Arms::AtPhone => [Straight, Loose],
        StandIn::Person | StandIn::Guarding | StandIn::Crouching => {
            let holds = body.carries || body.raises || body.umbrella;
            [Loose, if holds { Closed } else { Loose }]
        }
        StandIn::Striking
        | StandIn::Riding
        | StandIn::Paddling
        | StandIn::Kayaking
        | StandIn::Windsurfing
        | StandIn::OnLadder
        | StandIn::OnRings
        | StandIn::SwingingOut
        | StandIn::SwingingBack
        | StandIn::Hosing
        | StandIn::Drumming
        | StandIn::BearingFlag
        | StandIn::Placard => [Closed; 2],
        StandIn::Strumming => [Closed, Loose],
        // Flat in the water, on what they lie or lean on, or at the edges of a phone.
        StandIn::Filming
        | StandIn::Swimming
        | StandIn::Rolling
        | StandIn::Vaulting
        | StandIn::InCover
        | StandIn::LookingOver => [Straight; 2],
        _ => [Loose; 2],
    }
}

/// How large somebody is, as a share of who bodies are made for.
fn size_of(body: &Body) -> f32 {
    (body.height_m / MADE_FOR_M).max(0.1)
}

/// How someone holds themselves who goes at a speed in metres per second and is so far through a
/// stride, in radians, or stands about.
fn standing(
    body: &Body,
    (speed_m_s, turns_rad): (f32, f32),
    manner: &Manner,
    stance: Stance,
) -> Pose {
    let walks = if speed_m_s.abs() < STANDS_M_S {
        manner.stood(stance)
    } else {
        // Short legs go as fast with more strides.
        let speed_m_s = speed_m_s / size_of(body);
        let strides = Pose::striding(speed_m_s, turns_rad, manner.long);
        manner.walked(strides, speed_m_s, turns_rad)
    };
    match body.kind {
        StandIn::Person if body.umbrella || body.raises => walks.under_umbrella(),
        StandIn::Person if body.carries => walks.carrying(),
        StandIn::Person => walks,
        StandIn::Guarding => walks.guarding(),
        StandIn::Strumming => walks.strumming(turns_rad),
        StandIn::Dancing => Pose::dancing(turns_rad + manner.beat_rad()),
        StandIn::Drumming => walks.drumming(turns_rad),
        StandIn::BearingFlag | StandIn::Placard => walks.holding(true),
        StandIn::Gowned => walks.holding(false),
        StandIn::Ghost | StandIn::Witch | StandIn::Beekeeper => walks,
        StandIn::Climbing => Pose::climbing(turns_rad),
        StandIn::Struggling => Pose::struggling(turns_rad),
        StandIn::OnLadder => Pose::on_ladder(turns_rad),
        StandIn::Vaulting => Pose::vaulting(),
        StandIn::Crouching => walks.crouching(),
        StandIn::InCover => Pose::in_cover(turns_rad),
        StandIn::Rolling => Pose::rolling(turns_rad),
        StandIn::Hanging => Pose::hanging(turns_rad),
        StandIn::Swimming => Pose::swimming(speed_m_s, turns_rad),
        StandIn::Paddling => Pose::paddling(turns_rad),
        StandIn::Kayaking => Pose::kayaking(turns_rad),
        StandIn::Riding => body.mount.map_or(Pose::of(StandIn::Riding), |mount| {
            Pose::on(mount, turns_rad)
        }),
        kind => Pose::exercising(kind, turns_rad).unwrap_or_else(|| Pose::of(kind)),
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

    /// Has them look at whoever there is, or about, greet them, and breathe, at a time in
    /// seconds.
    fn lives(&mut self, body: &Body, (dt, seconds): (f32, f64), company: &Company) {
        let runs = self.speed_m_s > PUFFS_FROM_M_S;
        let puffs = if runs {
            1.0 / PUFFED_AFTER_S
        } else {
            -1.0 / RESTED_AFTER_S
        };
        self.puffed = (self.puffed + puffs * dt).clamp(0.0, 1.0);
        if self.fineness != Fineness::Whole {
            // From farther off nobody sees it.
            self.greets = 0.0;
            return;
        }
        let (rest, puffed) = BREATHS_PER_S;
        self.breath_rad += (rest + (puffed - rest) * self.puffed) * TAU * dt;
        self.breath_rad = self.breath_rad.rem_euclid(TAU);
        let walks = self.speed_m_s.abs() > STANDS_M_S;
        let is_up = matches!(
            body.kind,
            StandIn::Person
                | StandIn::Sitting
                | StandIn::Strumming
                | StandIn::Drumming
                | StandIn::Gowned
                | StandIn::BearingFlag
                | StandIn::Placard
                | StandIn::Beekeeper
                | StandIn::Riding
                | StandIn::Paddling
                | StandIn::Kayaking
        );
        let near = company
            .sees
            .filter(|(_, _, away_m)| company.talks || *away_m < NOTICES_M);
        let reads = self.stance.arms == Arms::AtPhone;
        let glance = self.manner.glances(seconds, walks);
        let (left, up) = if !is_up {
            (0.0, 0.0)
        } else if company.talks {
            near.map_or(glance, |(_, at, _)| at)
        } else if reads {
            READS_RAD
        } else if body.is_own && walks {
            (0.0, 0.0)
        } else if let Some((_, at, _)) = near
            && glance.0 != 0.0
        {
            // Now and then it is the other one that they look at.
            at
        } else {
            glance
        };
        let share = (LOOKS_PER_S * dt).min(1.0);
        let (aside, tall) = HEAD_TURNS_RAD;
        self.face_rad.0 += (left.clamp(-aside, aside) - self.face_rad.0) * share;
        self.face_rad.1 += (up.clamp(-tall, tall) - self.face_rad.1) * share;

        // Whoever comes upon somebody may greet them, once.
        let has_time = is_up && !company.talks && !reads && !body.is_own;
        let met = company
            .sees
            .filter(|(_, _, away_m)| has_time && (GREETS_M.0..GREETS_M.1).contains(away_m));
        let greets = met.and_then(|(other, _, _)| self.manner.greets(other));
        if greets.is_some() {
            self.greeted_s += dt;
        } else if met.is_none() {
            self.greeted_s = 0.0;
        }
        let is_at_it = greets.is_some() && self.greeted_s < GREETS_FOR_S;
        if is_at_it {
            let is_free =
                body.kind == StandIn::Person && !(body.carries || body.raises || body.umbrella);
            self.waves = greets == Some(true) && is_free;
        }
        let share = (GREETS_PER_S * dt).min(1.0);
        self.greets += (if is_at_it { 1.0 } else { 0.0 } - self.greets) * share;
        if self.greets < 0.01 {
            self.greets = 0.0;
        }
    }

    /// The same pose with the face, the breath and the greeting they are at.
    fn alive(&self, mut pose: Pose, seconds: f64) -> Pose {
        if self.fineness != Fineness::Whole {
            return pose;
        }
        if self.greets > 0.0 && self.waves {
            pose = pose.toward(&waving(pose, seconds), self.greets);
        } else if self.greets > 0.0 {
            // A nod goes down and comes up.
            let nod = (self.greeted_s / GREETS_FOR_S * TAU).sin().max(0.0);
            pose.face_rad.1 -= NODS_RAD * nod * self.greets;
        }
        pose.face_rad.0 += self.face_rad.0;
        pose.face_rad.1 += self.face_rad.1;
        // The shoulders follow the head a little.
        if self.speed_m_s.abs() < STANDS_M_S && pose.hips_up_m.is_none() {
            pose.twists_rad += self.face_rad.0 * 0.18;
            pose.face_rad.0 -= self.face_rad.0 * 0.05;
        }
        let full = 0.5 - 0.5 * self.breath_rad.cos();
        pose.breath = full * (0.6 + 1.4 * self.puffed);
        pose.leans_rad += 0.03 * self.puffed * full;
        pose.lids = if self.manner.blinks(seconds) {
            1.0
        } else {
            0.0
        };
        if self.tells {
            // Two beats that do not go together, as words do not.
            let says = seconds * SAYS_PER_S * f64::from(TAU);
            let says = says.sin() * 0.6 + (says * 0.43 + 1.0).sin() * 0.6;
            pose.mouth = (says as f32).clamp(0.0, 1.0);
        } else if self.puffed > 0.5 {
            pose.mouth = 0.45;
        }
        pose
    }

    /// Where they are drawn: on the way to where they are, if they get on or off a seat.
    fn seen_at(&self) -> Transform {
        let Some(from) = self.came_from else {
            return self.body.at;
        };
        let left = 1.0 - eased(self.settled);
        let at = self.body.at;
        let off = (from.translation * f64::from(left)).as_vec3();
        Transform {
            translation: at.translation + at.rotation.rotate(off).as_dvec3(),
            rotation: at.rotation * Quat::IDENTITY.slerp(from.rotation, left),
            ..at
        }
    }

    /// How far the right hand is from where that of somebody is who stands still, in metres as
    /// they face.
    fn hand_off_m(&self) -> Vec3 {
        let (kind, height_m) = (self.body.kind, self.body.height_m);
        let still = if self.body.raises || self.body.umbrella {
            raised_hand_of(height_m)
        } else {
            hand_of(kind, height_m)
        };
        Frames::built(&self.pose, (self.shoulders, self.wide)).hand() * size_of(&self.body) - still
    }

    /// How long a stride of theirs is now, in metres.
    fn strides_m(&self, body: &Body) -> f32 {
        let size = size_of(body);
        let short = if is_afoot(body.kind) {
            self.steps.shortens()
        } else {
            1.0
        };
        stride_m(self.speed_m_s / size) * self.manner.long * size * short
    }

    /// The same pose with their feet on the ground where they put them.
    fn steps_on(&mut self, body: &Body, pose: Pose, went: DVec3, carried: DVec3, dt: f32) -> Pose {
        if went.length() >= PUT_THERE_M {
            self.steps.lift();
        }
        let still = standing(body, (0.0, 0.0), &self.manner, self.stance);
        let size = size_of(body);
        let went = Went {
            at: stands_at(body).translation,
            rotation: body.at.rotation.normalize(),
            walked_m: if went.length() < PUT_THERE_M {
                went - carried
            } else {
                DVec3::ZERO
            },
            carried_m: carried,
            dt,
            size,
            wide: self.wide,
            stride_m: self.strides_m(body),
        };
        self.steps.go(pose, &still, &went, &mut self.turns_rad)
    }

    /// Moves them on to where they are now, `dt` seconds later at a time in seconds, and says
    /// whether anything of them moved. `carried` is how far what they stand on took them
    /// meanwhile, in metres.
    fn goes(
        &mut self,
        body: &Body,
        (dt, seconds): (f32, f64),
        carried: DVec3,
        (company, stance): (Company, Stance),
    ) -> bool {
        let tells = company.has_the_word;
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
            } else if body.kind == StandIn::Kayaking {
                KAYAKS_M
            } else if body.kind == StandIn::Hanging || body.kind == StandIn::InCover {
                SHIMMIES_M
            } else if body.kind == StandIn::Riding {
                PEDALS_TURN_M
            } else {
                self.strides_m(body)
            };
            // Feet step on whichever way their owner goes.
            let on_m = if is_afoot(body.kind) {
                along_m.abs()
            } else {
                along_m
            };
            let mut turns = on_m / stride * TAU;
            if matches!(body.kind, StandIn::Paddling | StandIn::Kayaking) {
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
        if let Some(turns_per_s) = super::exercise::turns_per_s(body.kind) {
            self.turns_rad = (self.turns_rad + turns_per_s * TAU * dt).rem_euclid(TAU);
        }
        if body.kind == StandIn::Dancing {
            self.turns_rad = (self.turns_rad + SWAYS_PER_S * TAU * dt).rem_euclid(TAU);
        }
        let changes = body.kind != self.body.kind
            || body.carries != self.body.carries
            || body.raises != self.body.raises
            || body.umbrella != self.body.umbrella
            || body.mount != self.body.mount;
        let shifts = stance != self.stance && self.speed_m_s.abs() < STANDS_M_S;
        self.stance = stance;
        if self.speed_m_s.abs() < STANDS_M_S {
            self.stood_s += dt;
        } else {
            self.stood_s = 0.0;
        }
        if body.kind != self.body.kind {
            let is_sat = |kind| matches!(kind, StandIn::Sitting | StandIn::Riding);
            self.bends = is_sat(body.kind) != is_sat(self.body.kind)
                && [body.kind, self.body.kind]
                    .iter()
                    .all(|kind| is_sat(*kind) || *kind == StandIn::Person);
            // Nobody is on a seat all at once.
            let (least_m, most_m) = GOES_THERE_M;
            self.came_from = (self.bends && (least_m..most_m).contains(&went_m)).then(|| {
                let back = body.at.rotation.inverse();
                let was = self.seen_at();
                Transform {
                    translation: back
                        .rotate((was.translation - body.at.translation).as_vec3())
                        .as_dvec3(),
                    rotation: back * was.rotation,
                    ..Transform::IDENTITY
                }
            });
        }
        if changes || shifts || tells != self.tells {
            let is_quick = changes || !shifts;
            self.settles_per_s = if body.kind != self.body.kind && self.bends {
                SITS_PER_S
            } else if is_quick {
                SETTLES_PER_S
            } else {
                SHIFTS_PER_S
            };
            self.tells = tells;
            self.told_rad = 0.0;
            self.left = self.held;
            // Whoever has rolled over is the right way up again.
            self.left.tips_rad = ow_math::wrap_angle(f64::from(self.left.tips_rad)) as f32;
            self.was_afoot = is_afoot(self.body.kind);
            self.settled = 0.0;
        }
        self.settled = (self.settled + self.settles_per_s * dt).min(1.0);
        self.lives(body, (dt, seconds), &company);
        self.told_rad += TELLS_PER_S * TAU * dt;
        let mut wanted = standing(
            body,
            (self.speed_m_s, self.turns_rad),
            &self.manner,
            self.stance,
        )
        .swayed(self.sways_rad.0, self.sways_rad.1);
        if tells {
            wanted = wanted.telling(self.told_rad);
        }
        if is_afoot(body.kind) {
            wanted = self.steps_on(body, wanted, went, carried, dt);
        } else {
            self.steps.lift();
        }
        let pose = if self.settled < 1.0 {
            let left = if self.was_afoot && is_afoot(body.kind) {
                // Their feet go on from where they are.
                self.left.with_legs_of(&wanted)
            } else {
                self.left
            };
            if self.bends {
                left.bending_to(&wanted, eased(self.settled), self.wide)
            } else {
                left.toward(&wanted, eased(self.settled))
            }
        } else {
            (self.came_from, self.bends) = (None, false);
            wanted
        };
        // What the face and the hands do beside goes on through a change.
        self.held = pose;
        let pose = self.alive(pose, seconds);
        let moved = body.at != self.body.at
            || self.came_from.is_some()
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
mod afoot;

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
            guise: None,
            is_own: false,
        }
    }

    /// How many parts somebody is drawn with: what they wear decides it.
    fn parts_of(id: NetId) -> usize {
        Part::all(Looks::of(id.0).seen_close(true)).count()
    }

    #[test]
    fn someone_who_walks_swings_their_legs_and_stops_when_they_stop() {
        let mut render = NullRender::new();
        let mut people = People::default();
        let id = NetId(5);
        assert!(!people.is_near(id, DVec3::ZERO, None), "nobody looks yet");
        let mut turned = Vec::new();
        for frame in 0..120 {
            let seconds = f64::from(frame) / 60.0;
            people.look(Some(DVec3::ZERO), 1.0 / 60.0);
            // Walks north for a second, and stands.
            let body = someone(-1.4 * seconds.min(1.0));
            assert!(people.is_near(id, body.at.translation, None));
            people
                .show(id, body, &mut render, |stuff, render| {
                    render.create_material(MaterialDesc::colored(stuff.color))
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
        assert!(!people.is_near(id, DVec3::ZERO, None));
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
                    let material = |stuff: Stuff, render: &mut dyn RenderPort| {
                        render.create_material(MaterialDesc::colored(stuff.color))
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
                    .show(id, body, &mut render, |stuff, render| {
                        render.create_material(MaterialDesc::colored(stuff.color))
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
    fn a_bag_is_as_wide_as_the_trunk_it_is_on() {
        let mut bags = 0;
        for looks in (1..400).map(Looks::of) {
            let stretched = |is: fn(&Part) -> bool| {
                let part = Part::all(looks).map(|(part, _)| part).find(is);
                part.map(|part| part.stretch(looks))
            };
            let bag = stretched(|part| matches!(part, Part::Bag(..)));
            if bag.is_some() {
                bags += 1;
                assert_eq!(bag, stretched(|part| matches!(part, Part::Chest(_))));
            }
        }
        assert!(bags > 20, "{bags}");
    }

    #[test]
    fn a_guitar_comes_with_whoever_plays_it_and_goes_when_they_stop() {
        let mut render = NullRender::new();
        let mut people = People::default();
        // Whoever has a bag on puts it down to play.
        let id = (1..50).find(|id| Looks::of(*id).bag() == ow_session::Bag::Bare);
        let id = NetId(id.unwrap());
        let mut show = |kind: StandIn, frames: u32| {
            let mut arms = Vec::new();
            for _ in 0..frames {
                people.look(Some(DVec3::ZERO), 1.0 / 60.0);
                let body = Body {
                    kind,
                    ..someone(0.0)
                };
                people
                    .show(id, body, &mut render, |stuff, render| {
                        render.create_material(MaterialDesc::colored(stuff.color))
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
                .show(id, someone(z), &mut render, |stuff, render| {
                    render.create_material(MaterialDesc::colored(stuff.color))
                })
                .unwrap();
            assert_eq!(people.drawn[&id].speed_m_s, 0.0);
        }
    }

    #[test]
    fn who_looks_like_a_character_is_drawn_as_it_once_it_is_here() {
        use crate::body::{Figure, somebody};
        let mut render = NullRender::new();
        let mut people = People::default();
        let id = NetId(5);
        let guise = Guise::invented(5).as_figure(Some(3));
        let show = |people: &mut People, render: &mut NullRender, kind: StandIn| {
            people.look(Some(DVec3::ZERO), 1.0 / 60.0);
            let body = Body {
                guise: Some(guise),
                kind,
                ..someone(0.0)
            };
            people
                .show(id, body, render, |stuff, render| {
                    render.create_material(MaterialDesc::colored(stuff.color))
                })
                .unwrap();
            render.stats().instances
        };
        // An ordinary body until it has come.
        assert!(show(&mut people, &mut render, StandIn::Person) > 5);
        assert_eq!(people.take_wanted(), [3].into());
        let figure = Figure::of(somebody(true, 1.0)).unwrap();
        people.take_character(3, Some(figure), &mut render).unwrap();
        assert_eq!(show(&mut people, &mut render, StandIn::Person), 1);
        assert!(people.take_wanted().is_empty());
        assert!(people.is_near(id, DVec3::new(100.0, 0.0, 0.0), Some(guise)));
        assert!(!people.is_near(id, DVec3::new(100.0, 0.0, 0.0), None));
        // What is played is there as well.
        assert_eq!(show(&mut people, &mut render, StandIn::Strumming), 2);
        people.forget_characters(&mut render).unwrap();
        assert!(people.count() == 0 && render.stats().textures == 0);
        people.take_character(3, None, &mut render).unwrap();
        assert!(show(&mut people, &mut render, StandIn::Person) > 5);
        assert!(people.take_wanted().is_empty(), "it was tried");
    }
}
