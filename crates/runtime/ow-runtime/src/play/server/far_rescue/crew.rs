//! The crews themselves: a helicopter with a winch, a boat, and a lifeguard who swims.

use super::super::PlayServer;
use super::super::haul::stretched;
use super::super::rescue::GUARD_COLOR;
use super::super::town::apart;
use crate::seats::{aboard, seat};
use crate::{ServerContext, spawn_replicated};
use ow_entity::{Entity, World};
use ow_flight::HelicopterMake;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3, hypot, wrap_angle};
use ow_session::{Appearance, Dents, PrimitiveShape, StandIn};
use ow_traffic::FarRescueRules;

/// What the helicopters and boats are painted, and what who goes down on the line wears.
const HELICOPTER_PAINT: [f32; 4] = [0.62, 0.05, 0.02, 1.0];
const BOAT_PAINT: [f32; 4] = [0.75, 0.42, 0.02, 1.0];
pub(in crate::play::server) const WINCHMAN_COLOR: [f32; 4] = [0.78, 0.2, 0.02, 1.0];
/// How thick the line is drawn, in metres, and its colour.
const LINE_THICK_M: f32 = 0.035;
const LINE_COLOR: [f32; 4] = [0.06, 0.06, 0.05, 1.0];
/// How far below the place of a helicopter its hook is, in metres.
pub(super) const HOOK_DOWN_M: f64 = 0.4;
/// How far over the feet of somebody on the line it is made fast, in metres.
pub(super) const HELD_UP_M: f64 = 1.5;
/// How hard a helicopter and a boat speed up and slow down, in metres per second squared,
/// and how fast they turn, in radians per second.
const FLIES_M_S2: f64 = 4.0;
const SAILS_M_S2: f64 = 2.5;
const TURNS_RAD_S: f64 = 1.3;
/// How fast a helicopter goes up and down at most, in metres per second, and how much of
/// what is left to go it takes each second.
const CLIMBS_M_S: f64 = 9.0;
const LEVELS_PER_S: f64 = 0.8;
/// How fast it has to go to turn its nose the way it goes, in metres per second.
const TURNS_FROM_M_S: f64 = 1.5;

/// What a crew comes with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Helicopter,
    Boat,
    /// A lifeguard, on foot and swimming.
    Guard,
    /// Two with a rope at the top of a cliff.
    Ropes,
    /// A fire engine with its ladder.
    Ladder,
}

/// A line that hangs from a helicopter.
pub(super) struct Line {
    rope: Entity,
    /// How long it is, in metres.
    pub(super) out_m: f64,
}

/// A crew on its way, at work or on its way back.
pub(super) struct Crew {
    pub(super) kind: Kind,
    pub(super) entity: Entity,
    pub(super) place: Geodetic,
    pub(super) heading_rad: f64,
    /// Its velocity to the east and to the north, in metres per second.
    pub(super) velocity: (f64, f64),
    pub(super) line: Option<Line>,
    /// Who goes down on the line, while they are out.
    pub(super) winchman: Option<Entity>,
    /// Who steers its boat, or goes down the rope.
    pub(super) helmsman: Option<Entity>,
    /// Where it set out, and goes back to.
    pub(super) from: Geodetic,
    /// Where they let the rope down from, or where the tip of their ladder comes to.
    pub(super) edge: Option<Geodetic>,
    /// Where whoever a ladder was sent for stood then.
    pub(super) feet: Option<Geodetic>,
    /// The fire engine they came in, with its ladder.
    pub(super) engine: Option<super::ladder::Engine>,
}

impl Line {
    /// Lets a line down from a place.
    pub(super) fn from(hook: Geodetic, out_m: f64, world: &mut World) -> Self {
        let look = Appearance::Primitive {
            shape: PrimitiveShape::Cuboid,
            size: Vec3::new(LINE_THICK_M, LINE_THICK_M, 1.0),
            color: LINE_COLOR,
        };
        let ends = (hook.to_ecef(), raised(hook, -out_m).to_ecef());
        let (rope, _) = spawn_replicated(world, stretched(ends.0, ends.1), look);
        Self { rope, out_m }
    }

    /// Draws it from a place straight down.
    pub(super) fn show(&self, hook: Geodetic, world: &mut World) {
        if let Some(at) = world.get_mut::<Transform>(self.rope) {
            *at = stretched(hook.to_ecef(), raised(hook, -self.out_m).to_ecef());
        }
    }

    /// Draws it from one place to another.
    pub(super) fn show_to(&self, from: Geodetic, to: Geodetic, world: &mut World) {
        if let Some(at) = world.get_mut::<Transform>(self.rope) {
            *at = stretched(from.to_ecef(), to.to_ecef());
        }
    }

    pub(super) fn take_in(self, world: &mut World) {
        world.despawn(self.rope);
    }
}

/// The place so many metres above another.
pub(super) fn raised(place: Geodetic, up_m: f64) -> Geodetic {
    Geodetic {
        height_m: place.height_m + up_m,
        ..place
    }
}

/// The compass direction from one place to another, in radians.
pub(super) fn bearing_rad(from: Geodetic, to: Geodetic) -> f64 {
    let way = LocalFrame::at(from).to_local(to.to_ecef());
    way.x.atan2(-way.z)
}

impl Crew {
    /// Where the hook of a helicopter is.
    pub(super) fn hook(&self) -> Geodetic {
        raised(self.place, -HOOK_DOWN_M)
    }

    /// How fast it goes over the ground, in metres per second.
    pub(super) fn speed_m_s(&self) -> f64 {
        hypot(self.velocity.0, self.velocity.1)
    }

    /// Goes on toward a place for `dt` seconds, so as to stop there. `height_m` is how high
    /// it wants to be. Returns how far it is from there over the ground, in metres.
    pub(super) fn goes(&mut self, to: Geodetic, height_m: f64, most_m_s: f64, dt: f64) -> f64 {
        let frame = LocalFrame::at(self.place);
        let way = frame.to_local(to.to_ecef());
        let (east, north) = (way.x, -way.z);
        let left_m = hypot(east, north);
        let quickens_m_s2 = match self.kind {
            Kind::Helicopter => FLIES_M_S2,
            _ => SAILS_M_S2,
        };
        // It allows for the time it takes to slow down.
        let speed_m_s = FarRescueRules::eases_to(left_m, most_m_s, quickens_m_s2 * 0.6);
        let share = speed_m_s / left_m.max(1e-6);
        let change = (
            east * share - self.velocity.0,
            north * share - self.velocity.1,
        );
        let most = (quickens_m_s2 * dt / hypot(change.0, change.1).max(1e-6)).min(1.0);
        self.velocity.0 += change.0 * most;
        self.velocity.1 += change.1 * most;
        if self.speed_m_s() > TURNS_FROM_M_S {
            let turn = wrap_angle(self.velocity.0.atan2(self.velocity.1) - self.heading_rad);
            let most = TURNS_RAD_S * dt;
            self.heading_rad = wrap_angle(self.heading_rad + turn.clamp(-most, most));
        }
        let climbs_m_s =
            ((height_m - self.place.height_m) * LEVELS_PER_S).clamp(-CLIMBS_M_S, CLIMBS_M_S);
        let height_m = if self.kind == Kind::Helicopter {
            self.place.height_m + climbs_m_s * dt
        } else {
            height_m
        };
        let on = DVec3::new(self.velocity.0 * dt, 0.0, -self.velocity.1 * dt);
        let on = Geodetic::from_ecef(frame.to_world(on));
        self.place = Geodetic::new(on.latitude_rad, on.longitude_rad, height_m);
        left_m
    }

    /// Goes on foot or swimming toward a place at a steady speed. Returns how far it was.
    pub(super) fn walks(&mut self, to: Geodetic, speed_m_s: f64, dt: f64) -> f64 {
        let frame = LocalFrame::at(self.place);
        let way = frame.to_local(to.to_ecef());
        let left_m = hypot(way.x, way.z);
        if left_m > 0.05 {
            let share = (speed_m_s * dt / left_m).min(1.0);
            let on = frame.to_world(DVec3::new(way.x * share, 0.0, way.z * share));
            let on = Geodetic::from_ecef(on);
            self.place = Geodetic::new(on.latitude_rad, on.longitude_rad, self.place.height_m);
            self.heading_rad = way.x.atan2(-way.z);
        }
        left_m
    }

    /// Where somebody is whom it has in its boat.
    pub(super) fn seated(&self, world: &World) -> Option<Transform> {
        self.on_seat(1, world)
    }

    /// Where whoever sits on a seat of its boat is; the helm is number 0.
    fn on_seat(&self, number: usize, world: &World) -> Option<Transform> {
        let Some(Appearance::Figure {
            kind,
            size,
            ground_drop,
            ..
        }) = world.get::<Appearance>(self.entity)
        else {
            return None;
        };
        let on = seat(*kind, *size, *ground_drop, number, 0.0)?;
        Some(aboard(world.get::<Transform>(self.entity)?, &on))
    }

    /// Takes the crew and all that is theirs out of the world.
    pub(super) fn goes_away(mut self, world: &mut World) {
        self.takes_line_in(world);
        if let Some(helmsman) = self.helmsman.take() {
            world.despawn(helmsman);
        }
        world.despawn(self.entity);
    }

    /// Has the line and whoever is on it back aboard.
    pub(super) fn takes_line_in(&mut self, world: &mut World) {
        if let Some(line) = self.line.take() {
            line.take_in(world);
        }
        if let Some(winchman) = self.winchman.take() {
            world.despawn(winchman);
        }
    }
}

impl PlayServer {
    /// Has a crew come into the world at a place.
    pub(super) fn crew_appears(
        &self,
        kind: Kind,
        place: Geodetic,
        heading_rad: f64,
        context: &mut ServerContext<'_>,
    ) -> Crew {
        let look = match kind {
            Kind::Helicopter => {
                let mut look = self.helicopter_look(HelicopterMake::Light, true);
                if let Appearance::Figure { color, .. } = &mut look {
                    *color = HELICOPTER_PAINT;
                }
                look
            }
            Kind::Boat => {
                let boat = &self.gear.boat;
                Appearance::Figure {
                    kind: StandIn::Boat,
                    size: Vec3::new(
                        boat.width_m as f32,
                        boat.height_m as f32,
                        boat.length_m as f32,
                    ),
                    color: BOAT_PAINT,
                    ground_drop: boat.draught_m as f32,
                    dents: Dents::NONE,
                }
            }
            Kind::Guard => self.dressed(GUARD_COLOR),
            Kind::Ropes => self.dressed(WINCHMAN_COLOR),
            Kind::Ladder => self.dressed(super::super::brigade::CREW_COLOR),
        };
        let at = Self::person_transform(place, heading_rad);
        let (entity, _) = spawn_replicated(context.world, at, look);
        let helmsman = matches!(kind, Kind::Boat | Kind::Ropes | Kind::Ladder).then(|| {
            let mut look = self.dressed(WINCHMAN_COLOR);
            if let Appearance::Figure { kind: posed, .. } = &mut look
                && kind == Kind::Boat
            {
                *posed = StandIn::Sitting;
            }
            spawn_replicated(context.world, at, look).0
        });
        Crew {
            kind,
            entity,
            place,
            heading_rad,
            velocity: (0.0, 0.0),
            line: None,
            winchman: None,
            helmsman,
            from: place,
            edge: None,
            feet: None,
            engine: None,
        }
    }

    /// Has one of a helicopter's crew go down on the line with it.
    pub(super) fn lets_line_down(&self, crew: &mut Crew, out_m: f64, world: &mut World) {
        let hook = crew.hook();
        crew.line = Some(Line::from(hook, out_m, world));
        let at = Self::person_transform(raised(hook, -out_m - HELD_UP_M), crew.heading_rad);
        let (winchman, _) = spawn_replicated(world, at, self.dressed(WINCHMAN_COLOR));
        crew.winchman = Some(winchman);
    }

    /// A person in clothes of a colour.
    pub(super) fn dressed(&self, color: [f32; 4]) -> Appearance {
        let mut look = self.person_appearance();
        if let Appearance::Figure { color: worn, .. } = &mut look {
            *worn = color;
        }
        look
    }

    /// Shows a crew where it is.
    pub(super) fn show_crew(&self, crew: &Crew, world: &mut World) {
        let at = match crew.kind {
            Kind::Helicopter => Self::helicopter_at(crew.place, crew.heading_rad, crew.speed_m_s()),
            _ => Self::person_transform(crew.place, crew.heading_rad),
        };
        if let Some(transform) = world.get_mut::<Transform>(crew.entity) {
            *transform = at;
        }
        if crew.kind == Kind::Ropes {
            // The other one is behind them while neither is on the rope.
            if let (Some(other), None) = (crew.helmsman, &crew.line)
                && let Some(transform) = world.get_mut::<Transform>(other)
            {
                let (sin, cos) = crew.heading_rad.sin_cos();
                let beside = super::spots::aside(crew.place, cos * 0.9 - sin, -sin * 0.9 - cos);
                *transform = Self::person_transform(beside, crew.heading_rad);
            }
            return;
        }
        if crew.kind == Kind::Ladder {
            return;
        }
        if let Some(helmsman) = crew.helmsman
            && let Some(at) = crew.on_seat(0, world)
            && let Some(transform) = world.get_mut::<Transform>(helmsman)
        {
            *transform = at;
        }
        if let Some(line) = &crew.line {
            line.show(crew.hook(), world);
            let feet = raised(crew.hook(), -line.out_m - HELD_UP_M);
            if let Some(winchman) = crew.winchman
                && let Some(transform) = world.get_mut::<Transform>(winchman)
            {
                // Beside whoever they hold, not in them.
                let (sin, cos) = crew.heading_rad.sin_cos();
                let beside = super::spots::aside(feet, cos * 0.45, -sin * 0.45);
                *transform = Self::person_transform(beside, crew.heading_rad + 0.5);
            }
        }
    }

    /// Whether every player is farther than this from a place, in metres.
    pub(super) fn is_out_of_sight(&self, place: Geodetic, beyond_m: f64) -> bool {
        self.players
            .values()
            .all(|player| apart(player.place, place).0 > beyond_m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn helicopter(at: Geodetic) -> Crew {
        Crew {
            kind: Kind::Helicopter,
            entity: World::default().spawn(),
            place: at,
            heading_rad: 0.0,
            velocity: (0.0, 0.0),
            line: None,
            winchman: None,
            helmsman: None,
            from: at,
            edge: None,
            feet: None,
            engine: None,
        }
    }

    #[test]
    fn a_helicopter_comes_and_stands_still_over_somebody() {
        let to = Geodetic::from_degrees(34.01, -118.49, 30.0);
        let mut crew = helicopter(Geodetic::from_degrees(34.017, -118.49, 90.0));
        let mut seconds = 0.0;
        while crew.goes(to, 47.0, 38.0, 1.0 / 60.0) > 0.8 || crew.speed_m_s() > 0.8 {
            seconds += 1.0 / 60.0;
            assert!(seconds < 90.0, "{:?} {:?}", crew.place, crew.velocity);
        }
        assert!(seconds > 20.0, "{seconds}");
        for _ in 0..600 {
            crew.goes(to, 47.0, 38.0, 1.0 / 60.0);
        }
        assert!((crew.place.height_m - 47.0).abs() < 0.2);
        assert!(apart(crew.place, to).0 < 0.3);
    }
}
