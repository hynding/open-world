//! Big wheels, drawn turning.
//!
//! The legs, the wheel, its lamps and its cars are an
//! [`Assembly`](ow_assembly::Assembly), posed each frame by how far round
//! the wheel is. The lamps are lit after dark while the wheel has power.

use crate::pieces::pieces_mesh;
use crate::{ClientPorts, PlacedWheel};
use ow_assembly::{Assembly, BigWheel, WheelState};
use ow_math::DVec3;
use ow_port_render::{InstanceDesc, InstanceHandle, MaterialDesc, RenderError, RenderPort};
use ow_port_telemetry::Severity;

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
