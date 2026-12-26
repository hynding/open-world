//! The steps of escalators, drawn moving.
//!
//! All the steps of one are a single mesh, which goes on by one step and begins again,
//! so that they seem to come out of the ground at one end and go into it at the other.

use crate::ClientPorts;
use crate::pieces::pieces_mesh;
use ow_assembly::Piece;
use ow_built::{ESCALATOR_STEP_M, Escalator};
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_render::{InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshHandle};

/// How far from the eye steps are drawn, in metres. Farther off there are only the sides.
const SEEN_WITHIN_M: f64 = 160.0;
/// How thick a step is, in metres: its own height and what is hidden of it.
const THICK_M: f64 = 0.3;
/// How far they are over the steps that stand still at the ends, in metres.
const OVER_M: f64 = 0.006;
/// How wide the line at the edge of a step is, in metres.
const LINE_M: f64 = 0.035;
/// How much narrower than the room between the sides a step is, in metres.
const GAP_M: f64 = 0.01;
/// The colours of a step and of its edge, as linear red, green, blue and alpha.
const STEP: [f32; 4] = [0.055, 0.06, 0.066, 1.0];
const EDGE: [f32; 4] = [0.72, 0.46, 0.02, 1.0];
/// How rough and how much of a metal a step is, 0 to 1.
const ROUGHNESS: f32 = 0.5;

/// The steps of one escalator as drawn.
struct Drawn {
    escalator: Escalator,
    mesh: MeshHandle,
    instance: InstanceHandle,
}

/// The escalators about, drawn.
#[derive(Default)]
pub(crate) struct EscalatorLayer {
    drawn: Vec<Drawn>,
    material: Option<MaterialHandle>,
    /// How far the steps have come, in metres along the slope.
    gone_m: f64,
}

/// The steps that move, about the foot of the escalator: x to the right as one goes up,
/// y up, and going up towards -z.
fn steps(escalator: &Escalator) -> Vec<Piece> {
    let (deep_m, rise_m) = ESCALATOR_STEP_M;
    let wide_m = (escalator.half_wide_m - GAP_M) * 2.0;
    let block = |middle: [f64; 3], size: [f64; 3], color| {
        let small = |of: [f64; 3]| Vec3::new(of[0] as f32, of[1] as f32, of[2] as f32);
        Piece::block(small(middle), small(size), color)
    };
    (0..escalator.steps.saturating_sub(1))
        .flat_map(|step| {
            let on = f64::from(step);
            let top_m = (on + 0.5) * rise_m + OVER_M;
            let front_m = -on * deep_m;
            [
                block(
                    [0.0, top_m - THICK_M * 0.5, front_m - deep_m * 0.5],
                    [wide_m, THICK_M, deep_m],
                    STEP,
                ),
                block(
                    [0.0, top_m, front_m - LINE_M * 0.5],
                    [wide_m, OVER_M, LINE_M],
                    EDGE,
                ),
            ]
        })
        .collect()
}

/// Where the steps are drawn when they have gone on by a share of a step, 0 to 1.
fn place(escalator: &Escalator, share: f64) -> Transform {
    let on = if escalator.is_up { share } else { 1.0 - share };
    let step = (escalator.head - escalator.foot) * (on / f64::from(escalator.steps.max(1)));
    let slope = escalator.slope();
    let level = slope - escalator.up * slope.dot(escalator.up);
    let way = level.normalize_or(DVec3::Z * -1.0);
    Transform::from_translation(escalator.foot + step)
        .with_rotation(DQuat::look_to(way, escalator.up).as_quat())
}

impl EscalatorLayer {
    /// How many are drawn moving.
    pub(crate) fn count(&self) -> usize {
        self.drawn.len()
    }

    /// Those that are drawn moving, and how each carries whoever stands on it when its
    /// steps go at a speed, in metres per second.
    pub(crate) fn carrying(&self, speed_m_s: f64) -> Vec<(Escalator, DVec3)> {
        let of = |drawn: &Drawn| (drawn.escalator, drawn.escalator.moves_m_s(speed_m_s));
        self.drawn.iter().map(of).collect()
    }

    /// Draws those of `about` that are near `eye`, with their steps gone on by
    /// `elapsed_seconds` at a speed in metres per second.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        about: impl Iterator<Item = Escalator>,
        (elapsed_seconds, speed_m_s): (f64, f64),
    ) {
        let render = ports.render.as_mut();
        let near: Vec<Escalator> = about
            .filter(|escalator| escalator.foot.distance(eye) < SEEN_WITHIN_M)
            .collect();
        self.drawn.retain(|drawn| {
            let stays = near.contains(&drawn.escalator);
            if !stays {
                // What is gone already needs no taking away.
                let _ = render.despawn_instance(drawn.instance);
                let _ = render.destroy_mesh(drawn.mesh);
            }
            stays
        });
        if near.is_empty() {
            return;
        }
        let (deep_m, rise_m) = ESCALATOR_STEP_M;
        self.gone_m = (self.gone_m + elapsed_seconds * speed_m_s) % deep_m.hypot(rise_m);
        let share = self.gone_m / deep_m.hypot(rise_m);
        if self.material.is_none() {
            self.material = render
                .create_material(MaterialDesc {
                    roughness: ROUGHNESS,
                    ..MaterialDesc::default()
                })
                .ok();
        }
        let Some(material) = self.material else {
            return;
        };
        for escalator in near {
            let at = place(&escalator, share);
            let known = self.drawn.iter().find(|drawn| drawn.escalator == escalator);
            if let Some(drawn) = known {
                let _ = render.set_instance_transform(drawn.instance, at);
                continue;
            }
            let Ok(mesh) = render.create_mesh(pieces_mesh(&steps(&escalator))) else {
                continue;
            };
            match render.spawn_instance(InstanceDesc::new(mesh, material, at)) {
                Ok(instance) => self.drawn.push(Drawn {
                    escalator,
                    mesh,
                    instance,
                }),
                Err(_) => {
                    let _ = render.destroy_mesh(mesh);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::{Geodetic, LocalFrame};

    fn escalator(is_up: bool) -> Escalator {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.45, 30.0));
        Escalator {
            foot: frame.origin,
            head: frame.to_world(DVec3::new(8.0, 5.0, 0.0)),
            up: frame.up,
            half_wide_m: 1.0,
            steps: 20,
            is_up,
        }
    }

    #[test]
    fn a_step_on_takes_each_to_the_place_of_the_next() {
        let up = escalator(true);
        let (from, to) = (place(&up, 0.0), place(&up, 1.0));
        let moved = to.translation - from.translation;
        let (deep_m, rise_m) = ESCALATOR_STEP_M;
        assert!((moved.length() - deep_m.hypot(rise_m)).abs() < 1e-6);
        assert!(moved.dot(up.up) > 0.0);
        let down = escalator(false);
        assert_eq!(place(&down, 0.0).translation, to.translation);
        assert_eq!(steps(&up).len(), 38);
    }

    #[test]
    fn its_steps_go_up_the_way_it_goes() {
        let up = escalator(true);
        let at = place(&up, 0.0);
        let last = steps(&up)[36].center;
        let world = at.translation + at.rotation.rotate(last).as_dvec3();
        // Off the slope by no more than the steps are thick.
        assert!(up.over_m(world).unwrap().abs() < THICK_M);
    }
}
