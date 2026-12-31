//! The aeroplanes of an air show as they are seen: five that fly figures over the sea, with
//! smoke. Where they are follows from the time everybody shares.

use super::ribbons::{Puff, draw, push_ribbon};
use crate::ClientPorts;
use crate::primitives::figure_mesh;
use ow_flight::{SHOW_PLANES, ShowPose, show_pose};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_session::StandIn;

/// How far from the middle of a show it is drawn, and heard, in metres.
const SEEN_WITHIN_M: f64 = 14_000.0;
const HEARD_WITHIN_M: f64 = 3_500.0;
/// How long smoke is seen, in seconds, in how many parts it is drawn, how wide it is at first,
/// in metres, and how much wider it gets each second.
const SMOKE_S: f64 = 26.0;
const SMOKE_PARTS: usize = 60;
const SMOKE_M: f32 = 1.6;
const SMOKE_WIDENS_M_S: f32 = 0.3;
const SMOKE_HIDES: f32 = 0.78;
/// How large each aeroplane is: its span, height and length, in metres.
const PLANE_M: Vec3 = Vec3::new(9.4, 2.5, 7.6);
/// The first is painted otherwise than the rest, and lets out white smoke among coloured.
const PAINTS: [[f32; 4]; 2] = [[0.75, 0.04, 0.03, 1.0], [0.03, 0.08, 0.42, 1.0]];
const SMOKES: [[f32; 3]; SHOW_PLANES] = [
    [0.95, 0.95, 0.95],
    [0.95, 0.3, 0.26],
    [0.95, 0.3, 0.26],
    [0.3, 0.45, 0.95],
    [0.3, 0.45, 0.95],
];

/// Where a show is flown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShowSite {
    /// The middle of the side that is nearest to whoever watches, at the height of the sea.
    pub middle: Geodetic,
    /// Which way they look out to sea from there, as a compass direction in radians.
    pub seaward_rad: f64,
}

impl ShowSite {
    /// The axes of a show there in Earth-centred ones: right, up, and back to the shore.
    fn axes(&self) -> (DVec3, [DVec3; 3]) {
        let frame = LocalFrame::at(self.middle);
        let (sin, cos) = self.seaward_rad.sin_cos();
        let ahead = frame.east * sin + frame.north * cos;
        let right = frame.east * cos - frame.north * sin;
        (frame.origin, [right, frame.up, ahead * -1.0])
    }

    fn turned([right, up, back]: &[DVec3; 3], way: DVec3) -> DVec3 {
        *right * way.x + *up * way.y + *back * way.z
    }
}

/// What a show is drawn with, and what is there of it.
#[derive(Debug, Default)]
pub(super) struct AirShowLayer {
    planes: Vec<InstanceHandle>,
    smoke: Option<(MeshHandle, InstanceHandle)>,
    made: Option<([MeshHandle; 2], MaterialHandle, MaterialHandle)>,
    heard: Vec<(u64, DVec3)>,
}

impl AirShowLayer {
    /// How many aeroplanes are drawn.
    pub(super) fn count(&self) -> usize {
        self.planes.len()
    }

    /// The aeroplanes that are heard: which, and where the sound that arrives now was made.
    pub(super) fn heard(&self) -> &[(u64, DVec3)] {
        &self.heard
    }

    /// Shows the aeroplanes as they are `seconds` into the time everybody shares, with light
    /// of a colour on the smoke and a wind in metres per second east and north, or none when
    /// there is no show.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        site: Option<ShowSite>,
        eye: DVec3,
        seconds: f64,
        (light, wind): ([f32; 3], (f64, f64)),
    ) {
        let render = ports.render.as_mut();
        if let Some((mesh, instance)) = self.smoke.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        self.heard.clear();
        let near = site.filter(|site| site.middle.to_ecef().distance(eye) < SEEN_WITHIN_M);
        let Some((site, made)) = near.and_then(|site| Some((site, self.made(render)?))) else {
            for plane in self.planes.drain(..) {
                let _ = render.despawn_instance(plane);
            }
            return;
        };
        let (origin, axes) = site.axes();
        let place = |pose: &ShowPose| origin + ShowSite::turned(&axes, pose.at);
        let frame = LocalFrame::at(Geodetic::from_ecef(eye));
        let drift = frame.east * wind.0 + frame.north * wind.1;
        let mut smoke = MeshData::default();
        for (number, color) in SMOKES.iter().enumerate() {
            let pose = show_pose(number, seconds);
            let at = place(&pose);
            let turned = DQuat::look_to(
                ShowSite::turned(&axes, pose.ahead),
                ShowSite::turned(&axes, pose.up),
            );
            let at_now = Transform::from_translation(at).with_rotation(turned.as_quat());
            match self.planes.get(number) {
                Some(plane) => drop(render.set_instance_transform(*plane, at_now)),
                None => {
                    let mesh = made.0[usize::from(number != 0)];
                    // One that cannot be drawn is left out.
                    if let Ok(plane) =
                        render.spawn_instance(InstanceDesc::new(mesh, made.1, at_now))
                    {
                        self.planes.push(plane);
                    }
                }
            }
            let late_s = at.distance(eye) / ow_sound::SPEED_OF_SOUND_M_S;
            let from = place(&show_pose(number, seconds - late_s));
            if from.distance(eye) < HEARD_WITHIN_M {
                self.heard.push((number as u64, from));
            }
            let lit: [f32; 3] = std::array::from_fn(|part| color[part] * light[part]);
            let mut puffs: Vec<Puff> = Vec::new();
            for part in 0..=SMOKE_PARTS {
                // Finer where it is fresh.
                let share = part as f64 / SMOKE_PARTS as f64;
                let ago_s = 0.06 + share.powf(1.4) * SMOKE_S;
                let then = show_pose(number, seconds - ago_s);
                if !then.smokes {
                    push_ribbon(&mut smoke, &puffs, Vec3::ZERO, lit);
                    puffs.clear();
                    continue;
                }
                puffs.push(Puff {
                    at: frame.to_local(place(&then) + drift * ago_s).as_vec3(),
                    half_m: (SMOKE_M + SMOKE_WIDENS_M_S * ago_s as f32) * 0.5,
                    hides: SMOKE_HIDES * (1.0 - share as f32).powf(0.8),
                });
            }
            push_ribbon(&mut smoke, &puffs, Vec3::ZERO, lit);
        }
        if smoke.indices.is_empty() {
            return;
        }
        smoke.normals = vec![[0.0, 1.0, 0.0]; smoke.positions.len()];
        let at =
            Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
        self.smoke = draw(render, smoke, made.2, at);
    }

    /// What they are drawn with, made when first needed.
    fn made(
        &mut self,
        render: &mut dyn RenderPort,
    ) -> Option<([MeshHandle; 2], MaterialHandle, MaterialHandle)> {
        if self.made.is_none() {
            let mut meshes = [MeshHandle(0); 2];
            for (mesh, paint) in meshes.iter_mut().zip(PAINTS) {
                let plane = figure_mesh(StandIn::Plane, PLANE_M, paint, PLANE_M.y * 0.45);
                *mesh = render.create_mesh(plane).ok()?;
            }
            let hull = render
                .create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    roughness: 0.35,
                    ..MaterialDesc::default()
                })
                .ok()?;
            let smoke = render
                .create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    unlit: true,
                    double_sided: true,
                    alpha_blend: true,
                    ..MaterialDesc::default()
                })
                .ok()?;
            self.made = Some((meshes, hull, smoke));
        }
        self.made
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_fly_while_there_is_a_show_and_none_after_it() {
        let mut ports = ClientPorts::null();
        let mut layer = AirShowLayer::default();
        let site = ShowSite {
            middle: Geodetic::from_degrees(34.0, -118.505, 0.0),
            seaward_rad: 4.0,
        };
        let eye = Geodetic::from_degrees(34.008, -118.498, 5.0).to_ecef();
        let mut has_smoke = false;
        for step in 0..120 {
            let now_s = f64::from(step) * 0.7;
            layer.update(&mut ports, Some(site), eye, now_s, ([1.0; 3], (2.0, 1.0)));
            assert_eq!(layer.count(), SHOW_PLANES);
            has_smoke |= layer.smoke.is_some();
        }
        assert!(has_smoke && !layer.heard().is_empty());
        layer.update(&mut ports, None, eye, 90.0, ([1.0; 3], (2.0, 1.0)));
        assert_eq!((layer.count(), layer.heard().len()), (0, 0));
        assert_eq!(ports.render.stats().instances, 0);
    }

    #[test]
    fn out_to_sea_is_away_from_whoever_watches() {
        let site = ShowSite {
            middle: Geodetic::from_degrees(34.0, -118.5, 0.0),
            seaward_rad: std::f64::consts::PI,
        };
        let (_, axes) = site.axes();
        let frame = LocalFrame::at(site.middle);
        // To the south: right is west.
        assert!(ShowSite::turned(&axes, DVec3::X).distance(frame.east * -1.0) < 1e-9);
        assert!(ShowSite::turned(&axes, DVec3::Z).distance(frame.north) < 1e-9);
    }
}
