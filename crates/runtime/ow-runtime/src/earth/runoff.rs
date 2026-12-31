//! Rain water in the gutters round the eye.
//!
//! It comes a while after the rain begins, gets wider the harder it rains, and runs off a
//! while after it is over.

use crate::ClientPorts;
use crate::errands::plain;
use ow_built::{Pothole, Road, add_puddles, runoff_mesh};
use ow_geo::Geodetic;
use ow_math::{DVec3, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshHandle, RenderPort, Ripple,
};

/// How far from the eye it is drawn, in metres, and how high over the ground the eye may be
/// before none is.
pub(crate) const SEEN_M: f64 = 65.0;
const SEEN_FROM_M: f64 = 60.0;
/// How far the eye goes before it is drawn anew, in metres.
const MOVED_M: f64 = 9.0;
/// The rain that brings about two thirds of the most there is, in millimetres an hour.
const FULL_FROM_MM_H: f64 = 3.0;
/// How long it takes to come, and to run off, to about two thirds, in seconds.
const COMES_IN_S: f64 = 35.0;
const RUNS_OFF_IN_S: f64 = 90.0;
/// In how many steps there is more or less of it, and how often it is drawn anew at the most
/// and at the least, in seconds: streets come little by little.
const STEPS: f64 = 10.0;
const DRAWN_EVERY_S: f64 = 0.5;
const LOOKS_AGAIN_S: f64 = 5.0;
/// Its colour, and how much it hides of what is under it: what moves by ripples has one for
/// all of it, whatever its corners say. It is little, for that is how much it mirrors as well.
const COLOR: [f32; 4] = [0.05, 0.055, 0.06, 0.2];
/// How rough it is, and how much nearer the eye it is taken to be than it is.
const ROUGHNESS: f32 = 0.12;
const DEPTH_BIAS_FRACTION: f32 = 0.005;
/// Its ripples: waves in a metre down the gutter and across it, how steep they are, and the
/// seconds from one to the next. They run down it.
const RIPPLES: [([f32; 2], f32, f32); 5] = [
    ([1.3, 0.7], 0.1, 0.75),
    ([2.1, -1.6], 0.12, 0.42),
    ([3.7, 2.9], 0.12, 0.27),
    ([5.9, -4.3], 0.1, 0.19),
    ([0.45, 0.2], 0.05, 1.6),
];
/// How far apart in their cycle the ripples begin, in radians.
const PHASE_RAD: f32 = 1.7;

/// The water in the gutters near the eye.
#[derive(Debug, Default)]
pub(crate) struct RunoffLayer {
    /// How much there is, from 0 to 1, or nothing before the first look.
    much: Option<f64>,
    material: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    /// Where the eye was and how much there was, in steps, when it was drawn.
    shown: Option<(DVec3, u32)>,
    since_s: f64,
}

impl RunoffLayer {
    /// How much water there is, from 0 to 1.
    pub(crate) fn much(&self) -> f64 {
        self.much.unwrap_or(0.0)
    }

    /// Shows the water about an eye at `eye`, in Earth-centred metres and `over_m` metres
    /// over the ground, `dt` seconds after the last time, in rain of so many millimetres an
    /// hour, along those of `roads` that are near it and in the holes `potholes` gives.
    pub(crate) fn update<'a, I: Iterator<Item = &'a Road>>(
        &mut self,
        ports: &mut ClientPorts,
        (eye, over_m): (DVec3, f64),
        dt: f64,
        rain_mm_h: f64,
        roads: impl FnOnce() -> I,
        potholes: impl FnOnce() -> Vec<Pothole>,
    ) {
        let render = ports.render.as_mut();
        let wanted = 1.0 - (-rain_mm_h.max(0.0) / FULL_FROM_MM_H).exp();
        // Whoever comes into the rain finds the gutters running.
        let was = self.much.unwrap_or(wanted);
        let takes_s = if wanted > was {
            COMES_IN_S
        } else {
            RUNS_OFF_IN_S
        };
        let much = was + (wanted - was) * (1.0 - (-dt.max(0.0) / takes_s).exp());
        self.much = Some(much);
        self.since_s += dt;
        let step = (much * STEPS).round() as u32;
        if step == 0 || over_m > SEEN_FROM_M {
            self.erase(render);
            return;
        }
        let is_as_shown = self
            .shown
            .is_some_and(|(from, shown)| shown == step && from.distance(eye) < MOVED_M);
        let waits_s = if is_as_shown {
            LOOKS_AGAIN_S
        } else {
            DRAWN_EVERY_S
        };
        if self.shown.is_some() && self.since_s < waits_s {
            return;
        }
        self.since_s = 0.0;
        let place = Geodetic::from_ecef(eye);
        let much = f64::from(step) / STEPS;
        let mut mesh = runoff_mesh(roads(), place, SEEN_M, much);
        add_puddles(&mut mesh, &potholes(), place, SEEN_M, much);
        self.erase(render);
        self.shown = Some((eye, step));
        if mesh.is_empty() {
            return;
        }
        let Some(material) = self.water(render) else {
            return;
        };
        let (center, mesh) = plain(mesh);
        let Ok(mesh) = render.create_mesh(mesh) else {
            return;
        };
        let mut instance = InstanceDesc::new(mesh, material, Transform::from_translation(center));
        instance.casts_shadows = false;
        match render.spawn_instance(instance) {
            Ok(instance) => self.drawn = Some((mesh, instance)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }

    fn erase(&mut self, render: &mut dyn RenderPort) {
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        self.shown = None;
    }

    fn water(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        if self.material.is_none() {
            let ripples = RIPPLES.iter().zip(0_u8..);
            let water = MaterialDesc {
                base_color: COLOR,
                roughness: ROUGHNESS,
                double_sided: true,
                alpha_blend: true,
                depth_bias_fraction: DEPTH_BIAS_FRACTION,
                ripples: ripples
                    .map(|((turns, steepness, period_s), index)| Ripple {
                        turns: *turns,
                        steepness: *steepness,
                        period_s: *period_s,
                        phase_rad: f32::from(index) * PHASE_RAD,
                    })
                    .collect(),
                ..MaterialDesc::default()
            };
            self.material = render.create_material(water).ok();
        }
        self.material
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::{GeoPoint, RoadKind, RoadPoint};

    #[test]
    fn it_runs_in_the_rain_and_is_gone_a_while_after() {
        let point = |east: f64| RoadPoint {
            point: GeoPoint::new(-118.5 + east / 92_000.0, 34.0),
            height_m: 10.0 + east as f32 * 0.01,
        };
        let road = Road {
            points: vec![point(-80.0), point(80.0)],
            width_m: 9.0,
            kind: RoadKind::Residential,
            ..Road::default()
        };
        let eye = Geodetic::from_degrees(34.0, -118.5, 12.0).to_ecef();
        let mut ports = ClientPorts::null();
        let mut layer = RunoffLayer::default();
        let mut look = |ports: &mut ClientPorts, over_m, dt, rain| {
            layer.update(
                ports,
                (eye, over_m),
                dt,
                rain,
                || std::iter::once(&road),
                Vec::new,
            );
            (layer.much(), ports.render.stats().instances)
        };
        assert_eq!(look(&mut ports, 2.0, 0.1, 0.0), (0.0, 0));
        // It comes little by little when the rain begins.
        let (first, _) = look(&mut ports, 2.0, 1.0, 8.0);
        assert!(first > 0.0 && first < 0.1, "{first}");
        for _ in 0..90 {
            look(&mut ports, 2.0, 1.0, 8.0);
        }
        let (most, drawn) = look(&mut ports, 2.0, 1.0, 8.0);
        assert!(most > 0.8 && drawn == 1, "{most} {drawn}");
        assert_eq!(look(&mut ports, 200.0, 1.0, 8.0).1, 0);
        for _ in 0..600 {
            look(&mut ports, 2.0, 1.0, 0.0);
        }
        assert_eq!(look(&mut ports, 2.0, 1.0, 0.0).1, 0);
    }
}
