//! Big wheels, drawn turning.
//!
//! The legs, the wheel, its lamps and its cars are an
//! [`Assembly`](ow_assembly::Assembly), posed each frame by how far round
//! the wheel is. The lamps are lit after dark while the wheel has power.

use crate::pieces::pieces_mesh;
use crate::play::STREET_COLORS;
use crate::{ClientPorts, PlacedWheel};
use ow_assembly::{Assembly, BigWheel, PartyChange, WheelParties, WheelState};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Quat, Transform, Vec3};
use ow_port_render::{InstanceDesc, InstanceHandle, MaterialDesc, RenderError, RenderPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, NetId, ReplicatedEntity, StandIn};

/// How far away a wheel is drawn from, in metres.
const SHOWN_WITHIN_M: f64 = 12_000.0;
/// How far away a wheel is seen to turn, in metres. Further off it is
/// drawn as it last stood.
const TURNS_WITHIN_M: f64 = 4_000.0;
/// The lamps are lit when the sun is lower than this, in radians.
const LAMPS_BELOW_RAD: f64 = 0.05;
/// How brightly the lamps shine, in candela per square metre.
const LAMP_CD_M2: f32 = 900.0;
/// How rough painted steel is, 0 to 1.
const PAINT_ROUGHNESS: f32 = 0.55;

/// From how far off the people on a wheel are drawn, in metres.
const PEOPLE_WITHIN_M: f64 = 260.0;
/// How wide, high and deep they are, in metres.
const PERSON_M: Vec3 = Vec3::new(0.51, 1.8, 0.27);
/// The numbers of the figures drawn for them begin here, clear of what a server sends and of
/// those on the rides of landmarks. Each wheel has so many.
const FIRST_PERSON: u64 = 3 << 61;
const PEOPLE_A_WHEEL: u64 = 1 << 12;
/// How far from the middle of the wheel, along its axle, people wait and where those who got
/// off walk to, in metres, and how far apart two of a party walk.
const WAITS_ASIDE_M: f32 = 3.4;
const GOES_TO_M: f32 = 7.0;
const APART_M: f32 = 0.7;
/// How long after a car has stopped those in it get up, when the next are in their seats, and
/// how fast they walk, in seconds and metres per second.
const RISE_S: f32 = 0.4;
const SEATED_S: f32 = 3.6;
const WALKS_M_S: f32 = 1.2;

/// Where one of the people of a wheel is, from its foot in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Of {
    /// In their seat, with where their feet are and the way they face.
    Seat(Vec3, Vec3),
    /// On their feet there, looking that way.
    Foot(Vec3, Vec3),
}

/// The people on a wheel and at its foot, each with a number.
fn people_of(wheel: &BigWheel, state: &WheelState) -> Vec<(u64, Of)> {
    let parties = state.parties;
    let mut people = Vec::new();
    let mut party = |place: usize, party: u8, of: &dyn Fn(f32) -> Of| {
        for number in 0..WheelParties::people(party) {
            let who = (place as u64 * 8 + u64::from(party)) * 2 + number as u64;
            people.push((who, of(number as f32)));
        }
    };
    let seats = [wheel.seat_m(), wheel.seat_across_m()];
    let seated = |car: usize, number: f32| {
        let seat = seats[usize::from(number > 0.5)];
        let feet = wheel.car_floor_m(car, state.angle_rad) + seat;
        Of::Seat(feet, Vec3::X * -seat.x.signum())
    };
    let boards = |change: &PartyChange| change.since_s < SEATED_S;
    for car in 0..wheel.shape().cars {
        let in_car = parties.in_car(car);
        let boarding = parties
            .change
            .filter(|change| usize::from(change.car) == car && boards(change));
        party(car, in_car, &|number| match boarding {
            None => seated(car, number),
            // From where they waited to the car, which stands at the bottom.
            Some(change) => {
                let from = Vec3::new(number * APART_M, 0.0, -WAITS_ASIDE_M);
                let to = wheel.car_floor_m(car, state.angle_rad);
                let share = (change.since_s / SEATED_S).clamp(0.0, 1.0);
                Of::Foot(from.lerp(to, share), Vec3::Z)
            }
        });
    }
    let cars = wheel.shape().cars;
    party(cars, parties.waiting(), &|number| {
        Of::Foot(Vec3::new(number * APART_M, 0.0, -WAITS_ASIDE_M), Vec3::Z)
    });
    if let Some(change) = parties.change {
        let car = usize::from(change.car);
        party(cars + 1 + car, change.off, &|number| {
            let gone_m = (change.since_s - RISE_S - number * 0.6) * WALKS_M_S;
            if gone_m <= 0.0 && change.since_s < SEATED_S {
                return seated(car, number);
            }
            let step = wheel.shape().hub_m - wheel.shape().radius_m - wheel.shape().floor_m;
            // Down from the car as they come off the step.
            let down = (gone_m / WAITS_ASIDE_M).clamp(0.0, 1.0);
            let at = Vec3::new(0.0, step * (1.0 - down), gone_m.clamp(0.0, GOES_TO_M));
            Of::Foot(at, Vec3::Z)
        });
    }
    people
}

/// One wheel as drawn.
struct Drawn {
    machine: Assembly,
    /// The instances of each part, in the order of the machine's parts.
    parts: Vec<InstanceHandle>,
    /// The lamps on the wheel, dark and lit.
    lamps: [InstanceHandle; 2],
    shown: bool,
    lit: Option<bool>,
    /// The angle it was last drawn at, in radians.
    angle_rad: Option<f64>,
}

/// The wheels of the world, drawn.
pub struct WheelLayer {
    wheels: Vec<PlacedWheel>,
    /// Each wheel once it has been made.
    drawn: Vec<Option<Drawn>>,
    failed: bool,
}

/// The part of the machine that turns, which carries the lamps.
const RIM: usize = 1;

impl WheelLayer {
    /// Draws these wheels.
    pub fn new(wheels: Vec<PlacedWheel>) -> Self {
        Self {
            drawn: wheels.iter().map(|_| None).collect(),
            wheels,
            failed: false,
        }
    }

    /// Shows the wheels to an eye at `eye`, in Earth-centred metres, each
    /// as `states` says it stands, with the sun `sun_rad` radians above
    /// the horizon.
    pub fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        states: &[WheelState],
        sun_rad: f64,
    ) {
        if self.failed {
            return;
        }
        for ((wheel, drawn), state) in self.wheels.iter().zip(&mut self.drawn).zip(states) {
            if let Err(error) = draw(ports.render.as_mut(), wheel, drawn, eye, state, sun_rad) {
                self.failed = true;
                ports.telemetry.log(
                    Severity::Error,
                    "earth_viewer",
                    &format!("{} not drawn: {error}", wheel.name),
                );
                return;
            }
        }
    }

    /// The townspeople on the wheels near `eye` and at their feet, each wheel as `states` says
    /// it stands.
    pub(crate) fn people(&self, eye: DVec3, states: &[WheelState]) -> Vec<ReplicatedEntity> {
        let mut shown = Vec::new();
        for ((number, placed), state) in self.wheels.iter().enumerate().zip(states) {
            if placed.foot.to_ecef().distance(eye) > PEOPLE_WITHIN_M {
                continue;
            }
            let wheel = BigWheel::new(placed.shape.clone());
            for (who, of) in people_of(&wheel, state) {
                let (kind, at, ahead) = match of {
                    Of::Seat(at, ahead) => (StandIn::Sitting, at, ahead),
                    Of::Foot(at, ahead) => (StandIn::Person, at, ahead),
                };
                let id = FIRST_PERSON + number as u64 * PEOPLE_A_WHEEL + who;
                shown.push(ReplicatedEntity {
                    id: NetId(id),
                    transform: upright(placed, at, ahead),
                    appearance: Appearance::Figure {
                        kind,
                        size: PERSON_M,
                        color: STREET_COLORS[who as usize % STREET_COLORS.len()],
                        ground_drop: 0.0,
                        dents: Dents::NONE,
                    },
                    guise: None,
                });
            }
        }
        shown
    }
}

/// How somebody is upright at a place of a wheel, looking `ahead`.
fn upright(wheel: &PlacedWheel, at: Vec3, ahead: Vec3) -> Transform {
    let placed = wheel.place(at, Quat::IDENTITY);
    let frame = LocalFrame::at(Geodetic::from_ecef(placed.translation));
    let ahead = frame.direction_to_local(placed.rotation.rotate(ahead).as_dvec3());
    let turn = DQuat::from_rotation_y(-ahead.x.atan2(-ahead.z));
    Transform::from_translation(placed.translation)
        .with_rotation((frame.orientation() * turn).as_quat())
}

fn make(render: &mut dyn RenderPort, wheel: &PlacedWheel) -> Result<Drawn, RenderError> {
    let machine = BigWheel::new(wheel.shape.clone()).assembly();
    let paint = render.create_material(MaterialDesc {
        roughness: PAINT_ROUGHNESS,
        ..MaterialDesc::default()
    })?;
    let [r, g, b, _] = wheel.shape.lamp_color;
    let glow = render.create_material(MaterialDesc {
        emissive: [r * LAMP_CD_M2, g * LAMP_CD_M2, b * LAMP_CD_M2],
        ..MaterialDesc::default()
    })?;
    let placed = machine.placed(&[]);
    // Cars painted alike share one mesh.
    let mut made: Vec<(&[ow_assembly::Piece], ow_port_render::MeshHandle)> = Vec::new();
    let mut parts = Vec::new();
    for (part, at) in machine.parts().iter().zip(&placed) {
        let mesh = match made.iter().find(|(pieces, _)| *pieces == part.pieces) {
            Some((_, mesh)) => *mesh,
            None => {
                let mesh = render.create_mesh(pieces_mesh(
                    part.pieces.iter().filter(|p| p.light.is_none()),
                ))?;
                made.push((&part.pieces, mesh));
                mesh
            }
        };
        parts.push(render.spawn_instance(InstanceDesc::new(
            mesh,
            paint,
            wheel.place(at.at, at.rotation),
        ))?);
    }
    let lamps = pieces_mesh(
        machine
            .parts()
            .iter()
            .skip(RIM)
            .take(1)
            .flat_map(|part| part.pieces.iter().filter(|piece| piece.light.is_some())),
    );
    let mesh = render.create_mesh(lamps)?;
    let mut lamp = |material| {
        render.spawn_instance(InstanceDesc {
            casts_shadows: false,
            visible: false,
            ..InstanceDesc::new(
                mesh,
                material,
                wheel.place(
                    placed.get(RIM).map_or(ow_math::Vec3::ZERO, |rim| rim.at),
                    ow_math::Quat::IDENTITY,
                ),
            )
        })
    };
    let lamps = [lamp(paint)?, lamp(glow)?];
    Ok(Drawn {
        machine,
        parts,
        lamps,
        shown: true,
        lit: None,
        angle_rad: None,
    })
}

fn draw(
    render: &mut dyn RenderPort,
    wheel: &PlacedWheel,
    held: &mut Option<Drawn>,
    eye: DVec3,
    state: &WheelState,
    sun_rad: f64,
) -> Result<(), RenderError> {
    let away = wheel.foot.to_ecef().distance(eye);
    let near = away < SHOWN_WITHIN_M;
    let drawn = match held {
        Some(drawn) => drawn,
        None if near => held.insert(make(render, wheel)?),
        None => return Ok(()),
    };
    let lit = state.powered && sun_rad < LAMPS_BELOW_RAD;
    if near != drawn.shown || (near && drawn.lit != Some(lit)) {
        for part in &drawn.parts {
            render.set_instance_visible(*part, near)?;
        }
        for (lamps, when) in drawn.lamps.iter().zip([false, true]) {
            render.set_instance_visible(*lamps, near && lit == when)?;
        }
        drawn.shown = near;
        drawn.lit = near.then_some(lit);
    }
    let still = drawn.angle_rad == Some(state.angle_rad);
    if !near || still || (away > TURNS_WITHIN_M && drawn.angle_rad.is_some()) {
        return Ok(());
    }
    drawn.angle_rad = Some(state.angle_rad);
    let placed = drawn.machine.placed(&[state.angle_rad as f32]);
    for (part, at) in drawn.parts.iter().zip(&placed).skip(RIM) {
        render.set_instance_transform(*part, wheel.place(at.at, at.rotation))?;
    }
    if let Some(rim) = placed.get(RIM) {
        for lamps in &drawn.lamps {
            render.set_instance_transform(*lamps, wheel.place(rim.at, rim.rotation))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_assembly::WheelShape;

    fn state(packed: u64, change: Option<PartyChange>) -> WheelState {
        WheelState {
            parties: WheelParties { packed, change },
            powered: true,
            ..WheelState::default()
        }
    }

    #[test]
    fn a_party_of_two_sits_face_to_face_in_its_car() {
        let wheel = BigWheel::new(WheelShape::default());
        let people = people_of(&wheel, &state(2 << 15, None));
        let [(one, Of::Seat(a, looks_a)), (other, Of::Seat(b, looks_b))] = people[..] else {
            panic!("{people:?}");
        };
        assert_ne!(one, other);
        assert!((a - b).dot(looks_b) > 0.5 && (b - a).dot(looks_a) > 0.5);
        let floor = wheel.car_floor_m(5, 0.0);
        assert!((a - floor).length() < 0.8 && a.y == floor.y);
    }

    #[test]
    fn whoever_waited_gets_on_and_whoever_rode_walks_off() {
        let wheel = BigWheel::new(WheelShape::default());
        // Car 15 hangs at the bottom of a wheel that has not turned.
        let at = |since_s: f32| {
            let change = PartyChange {
                car: 15,
                off: 3,
                since_s,
            };
            people_of(&wheel, &state(1 << 45, Some(change)))
        };
        let feet = |of: Of| match of {
            Of::Seat(at, _) | Of::Foot(at, _) => at,
        };
        let begun = at(0.0);
        assert!(matches!(begun[1].1, Of::Seat(..)), "{begun:?}");
        assert!((feet(begun[0].1).z + WAITS_ASIDE_M).abs() < 1e-3);
        let done = at(8.0);
        assert!(matches!(done[0].1, Of::Seat(..)), "{done:?}");
        assert!(feet(done[1].1).z > 5.0, "{done:?}");
        // Nobody jumps on the way.
        let mut before = begun;
        for step in 1..900 {
            let now = at(step as f32 * 0.01);
            for (one, other) in before.iter().zip(&now) {
                assert_eq!(one.0, other.0);
                let moved = (feet(one.1) - feet(other.1)).length();
                assert!(moved < 0.9, "{moved} m at step {step}");
            }
            before = now;
        }
    }
}
