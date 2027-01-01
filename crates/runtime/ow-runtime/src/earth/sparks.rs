//! Fireworks as they are seen: the shells going up, the sparks they burst into, and the
//! light those throw on everything round about.

use super::flames::{Piece, across, as_one, puff};
use crate::ClientPorts;
use crate::fireworks::{Display, Shape, Shell, spark_at, ways};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, LightDesc, LightHandle, LightKind, MaterialDesc, MaterialHandle,
    MeshData, MeshHandle, RenderPort,
};

/// How far from the eye they are drawn, in metres.
const SEEN_WITHIN_M: f64 = 9_000.0;
/// How long the streak behind a spark is, in seconds of its way, and behind a willow's and
/// a shell's.
const STREAK_S: f32 = 0.16;
const LONG_STREAK_S: f32 = 0.6;
const SHELL_STREAK_S: f32 = 0.16;
/// How wide a spark is at least, in metres, and as a share of how far off it is, so that it
/// does not get lost from a mile away.
const SPARK_M: f32 = 0.35;
const SPARK_SHARE: f32 = 0.0026;
/// How bright a spark is at first, as a multiple of its colour. Brighter than 1 glows.
const BRIGHT: f32 = 5.0;
/// The glow of the smoke in the middle of a burst: how large, as a share of how far its
/// sparks have flown, and how much of the sky it covers at first.
const GLOW_SHARE: f32 = 1.15;
const GLOW_COVERS: f32 = 0.3;
/// The light of a burst: its power in lumens, how far it reaches, in metres, and how long
/// until it is down to a third, in seconds.
const POWER_LUMENS: f32 = 2.4e7;
const LIGHTS_M: f32 = 1_400.0;
const DIMS_S: f32 = 0.55;

/// The fireworks over one place.
#[derive(Debug, Default)]
pub(super) struct SparkLayer {
    display: Display,
    material: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    light: Option<LightHandle>,
    count: usize,
}

/// A thin piece from one place to another that faces the eye, `color` at the front and gone
/// at the back.
fn streak(from: Vec3, to: Vec3, eye: Vec3, color: [f32; 4]) -> Piece {
    let away_m = to.distance(eye);
    let half_m = (SPARK_M + away_m * SPARK_SHARE) * 0.5;
    let towards = (eye - to).normalize_or(Vec3::Z);
    let along = (to - from).normalize_or(across(to, eye).1);
    let aside = along.cross(towards).normalize_or(Vec3::X) * half_m;
    let [red, green, blue, shows] = color;
    let mut mesh = MeshData::default();
    for (at, shows) in [
        (from, 0.0),
        (to - aside, shows),
        (to + aside, shows),
        (to + along * half_m, shows),
    ] {
        mesh.positions.push(at.to_array());
        mesh.colors.push([red, green, blue, shows]);
    }
    mesh.indices.extend([0, 1, 2, 1, 3, 2]);
    (away_m, mesh)
}

/// What is seen of a shell at a moment from an eye in metres east, up and south of where
/// the shells are let off.
fn pieces(shell: &Shell, eye: Vec3, seconds: f64) -> Vec<Piece> {
    let gone_s = (seconds - shell.bursts_s) as f32;
    if gone_s < 0.0 {
        // On its way it slows down like anything thrown up.
        let rises_for_s = shell.rises_for_s as f32;
        let at = |gone_s: f32| {
            let share = (1.0 + gone_s / rises_for_s).clamp(0.0, 1.0);
            shell
                .from
                .lerp(shell.at, 1.0 - (1.0 - share) * (1.0 - share))
        };
        let color = [1.6, 0.9, 0.35, 0.8];
        return vec![streak(at(gone_s - SHELL_STREAK_S), at(gone_s), eye, color)];
    }
    let age = gone_s / shell.glows_s;
    let streak_s = if shell.shape == Shape::Willow {
        LONG_STREAK_S
    } else {
        STREAK_S
    };
    let fades = (1.0 - age).max(0.0).powf(0.8);
    let one = |(number, (way, color)): (usize, (Vec3, usize))| {
        // Those that twinkle do so each at its own time, once they have flown a while.
        let turns = (seconds * 7.0 + number as f64 * 0.37).fract();
        let is_dark = shell.shape == Shape::Glitter && age > 0.35 && turns > 0.45;
        if is_dark {
            return None;
        }
        let [red, green, blue] = shell.colors.get(color).copied()?;
        // White hot at first.
        let hot = (1.0 - gone_s * 5.0).clamp(0.0, 1.0);
        let glow = |part: f32| (part + (1.0 - part) * hot) * BRIGHT * (0.35 + 0.65 * fades);
        let color = [glow(red), glow(green), glow(blue), fades];
        let from = shell.at + spark_at(shell, way, (gone_s - streak_s).max(0.0));
        let to = shell.at + spark_at(shell, way, gone_s);
        Some(streak(from, to, eye, color))
    };
    let mut all: Vec<Piece> = ways(shell)
        .into_iter()
        .enumerate()
        .filter_map(one)
        .collect();
    let far_m = spark_at(shell, Vec3::X, gone_s).x;
    let covers = GLOW_COVERS * (-gone_s / DIMS_S).exp();
    if covers > 0.01 {
        let [red, green, blue] = shell.colors[0];
        let color = [red, green, blue, covers];
        // Round, whatever is asked for its edge.
        let mut even = || 0.5;
        let middle = shell.at + spark_at(shell, Vec3::ZERO, gone_s);
        all.push(puff(middle, eye, far_m * GLOW_SHARE, color, &mut even));
    }
    all
}

/// The light that shells throw at a moment: where from, its colour, and its power as a share
/// of a fresh burst's.
fn light_of(shells: &[Shell], seconds: f64) -> Option<(Vec3, [f32; 3], f32)> {
    let share_of = |shell: &Shell| {
        let gone_s = (seconds - shell.bursts_s) as f32;
        if gone_s < 0.0 {
            0.0
        } else {
            (-gone_s / DIMS_S).exp()
        }
    };
    let whole: f32 = shells.iter().map(share_of).sum();
    if whole < 0.02 {
        return None;
    }
    let (mut at, mut color) = (Vec3::ZERO, [0.0; 3]);
    for shell in shells {
        let share = share_of(shell) / whole;
        at += shell.at * share;
        for (whole, part) in color.iter_mut().zip(shell.colors[0]) {
            *whole += (part * 0.7 + 0.3) * share;
        }
    }
    Some((at, color, whole.min(2.0)))
}

impl SparkLayer {
    /// How many shells are to be seen.
    pub(super) fn count(&self) -> usize {
        self.count
    }

    /// Shows what is let off at a place, if anything is, as it is `seconds` into the time
    /// everybody shares.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        from: Geodetic,
        on: Option<u8>,
        eye: DVec3,
        seconds: f64,
    ) {
        self.display.note(on, seconds);
        let render = ports.render.as_mut();
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        let frame = LocalFrame::at(from);
        let near = frame.origin.distance(eye) < SEEN_WITHIN_M;
        let shells = if near {
            self.display.shells(seconds)
        } else {
            Vec::new()
        };
        self.count = shells.len();
        let light = light_of(&shells, seconds);
        self.shine(render, &frame, light);
        if shells.is_empty() {
            return;
        }
        let seen_from = frame.to_local(eye).as_vec3();
        let all: Vec<Piece> = shells
            .iter()
            .flat_map(|shell| pieces(shell, seen_from, seconds))
            .collect();
        let Some(material) = self.material(render) else {
            return;
        };
        let place =
            Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
        // What cannot be drawn is left out for this frame.
        if let Ok(mesh) = render.create_mesh(as_one(all)) {
            let mut desc = InstanceDesc::new(mesh, material, place);
            desc.casts_shadows = false;
            match render.spawn_instance(desc) {
                Ok(instance) => self.drawn = Some((mesh, instance)),
                Err(_) => drop(render.destroy_mesh(mesh)),
            }
        }
    }

    fn material(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        if self.material.is_none() {
            self.material = render
                .create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    unlit: true,
                    double_sided: true,
                    alpha_blend: true,
                    ..MaterialDesc::default()
                })
                .ok();
        }
        self.material
    }

    fn shine(
        &mut self,
        render: &mut dyn RenderPort,
        frame: &LocalFrame,
        light: Option<(Vec3, [f32; 3], f32)>,
    ) {
        let Some((at, color, share)) = light else {
            if let Some(light) = self.light.take() {
                let _ = render.despawn_light(light);
            }
            return;
        };
        let desc = LightDesc {
            kind: LightKind::Point {
                power_lumens: POWER_LUMENS * share,
                range_m: LIGHTS_M,
            },
            color,
            transform: Transform::from_translation(frame.to_world(at.as_dvec3())),
            shadows_to_m: 0.0,
            mask: None,
        };
        match self.light {
            Some(light) => {
                let _ = render.update_light(light, desc);
            }
            None => self.light = render.spawn_light(desc).ok(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_are_drawn_with_their_light_and_leave_nothing_behind() {
        let mut ports = ClientPorts::null();
        let mut layer = SparkLayer::default();
        let from = Geodetic::from_degrees(34.005, -118.503, 3.0);
        let eye = Geodetic::from_degrees(34.0096, -118.4985, 8.0).to_ecef();
        let (mut most, mut lit) = (0, 0);
        for frame in 0..400 {
            let seconds = 50.0 + f64::from(frame) * 0.05;
            layer.update(&mut ports, from, Some(0), eye, seconds);
            let stats = ports.render.stats();
            most = most.max(stats.instances);
            lit += stats.lights;
        }
        assert_eq!(most, 1);
        assert!(lit > 100, "lit in {lit} of 400 frames");
        layer.update(&mut ports, from, None, eye, 100.0);
        let stats = ports.render.stats();
        assert_eq!((stats.instances, stats.lights, stats.meshes), (0, 0, 0));
    }

    #[test]
    fn a_shell_goes_up_as_one_spark_and_bursts_into_many() {
        let mut display = Display::default();
        display.note(Some(0), 10.0);
        display.note(Some(0), 40.0);
        let shell = display.bursts(20.0, 30.0)[0];
        let eye = Vec3::new(300.0, 0.0, 300.0);
        assert_eq!(pieces(&shell, eye, shell.bursts_s - 0.2).len(), 1);
        assert!(pieces(&shell, eye, shell.bursts_s + 0.2).len() >= 40);
    }
}
