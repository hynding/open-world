//! Dust devils over beaches and bare earth, as [`ow_weather::whirls_near`] has them.

use super::flames::{Piece, as_one, puff};
use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshHandle, RenderPort,
};
use ow_terrain::Ground;
use ow_weather::{Whirl, whirls_near};
use std::f32::consts::TAU;

/// How far off they are seen, in metres, and over how much of the end of that they fade.
const SEEN_WITHIN_M: f64 = 420.0;
const FADES_OVER_M: f64 = 90.0;
/// How high over the ground the eye may be for them to be looked for, in metres.
const SEEN_FROM_M: f64 = 120.0;
/// How many puffs one is made of, how many times the dust winds round on its way up, and how
/// many seconds it takes to the top.
const PUFFS: usize = 54;
const WINDS: f32 = 2.6;
const CLIMBS_S: f32 = 4.5;
/// How far out the dust is at the top, against the foot, and how far the top hangs behind the
/// foot, as a share of the height.
const TOP_WIDER: f32 = 2.6;
const HANGS: f32 = 0.16;
/// How large a puff is against the radius where it is, and how much of what is behind the
/// thickest it hides.
const PUFF_SHARE: f32 = 0.85;
const HIDES: f32 = 0.55;
/// How many bits of paper and dry leaves one carries, how large each is, in metres, and their
/// colours, linear.
const BITS: usize = 14;
const BIT_M: (f32, f32) = (0.05, 0.11);
const BIT_COLORS: [[f32; 3]; 3] = [[0.85, 0.84, 0.78], [0.42, 0.26, 0.1], [0.5, 0.42, 0.16]];
/// How much thicker the skirt of dust about its foot is, and up to which share of its height.
const SKIRT: f32 = 1.7;
const SKIRT_UP_TO: f32 = 0.12;
/// How much of one there is over a street, against bare earth.
const STREET_SHARE: f32 = 0.35;
/// The colour of blown sand and of dust, linear.
const SAND: [f32; 3] = [0.95, 0.85, 0.68];
const DUST: [f32; 3] = [0.68, 0.55, 0.39];

/// What they are drawn by.
#[derive(Debug, Clone, Copy)]
pub(super) struct Now {
    /// The clock everyone goes by, in seconds.
    pub(super) seconds: f64,
    /// How much the air wavers, 0 to 1.
    pub(super) wavers: f64,
    /// How fast the wind goes near the ground, in metres per second east and north.
    pub(super) wind_m_s: (f64, f64),
    /// How light it is, as a share of by day.
    pub(super) lit: f32,
}

/// The dust devils round the eye.
#[derive(Debug, Default)]
pub(super) struct WhirlLayer {
    drawn: Option<(MeshHandle, InstanceHandle)>,
    material: Option<MaterialHandle>,
    /// Where those that are drawn stand.
    places: Vec<Geodetic>,
}

/// One dust devil with its foot at `foot` in a frame, seen from `eye`.
fn pieces_of(whirl: &Whirl, foot: Vec3, eye: Vec3, color: [f32; 4], age_s: f32) -> Vec<Piece> {
    let (tall_m, radius_m) = (whirl.tall_m as f32, whirl.radius_m as f32);
    let behind = Vec3::new(-whirl.gone_m.0 as f32, 0.0, whirl.gone_m.1 as f32);
    let hangs = behind.normalize_or(Vec3::X) * (tall_m * HANGS);
    // The turns only matter as an angle, which is small enough for 32 bits.
    let turned = whirl.turned_rad.rem_euclid(std::f64::consts::TAU) as f32;
    let winds = WINDS * TAU * whirl.turned_rad.signum() as f32;
    let [red, green, blue, hides] = color;
    let mut rng = SeededRng::new(whirl.seed);
    let mut pieces: Vec<Piece> = (0..PUFFS)
        .map(|_| {
            let mut share = || rng.next_f64() as f32;
            let (from, aside, off) = (share(), share() * TAU, share());
            let up = (from + age_s / CLIMBS_S).fract();
            // It is thin in the middle of its height and opens at the top.
            let wide_m = radius_m * (1.0 + (TOP_WIDER - 1.0) * up.powf(1.6)) * (0.55 + 0.6 * off);
            let angle = turned + aside - winds * up;
            let skirt = 1.0 - (up / SKIRT_UP_TO).min(1.0);
            let out_m = wide_m * (1.0 + skirt);
            let size_m = (wide_m * PUFF_SHARE).max(0.25);
            let at = foot
                + Vec3::new(angle.cos() * out_m, up * tall_m, angle.sin() * out_m)
                + hangs * (up * up);
            // It comes from nothing at the foot and is lost at the top.
            let shows = (1.0 - up).powf(0.7) * (up * 12.0).min(1.0) * (1.0 + (SKIRT - 1.0) * skirt);
            let color = [red, green, blue, (hides * shows).min(1.0)];
            let mut piece = puff(at, eye, size_m, color, &mut share);
            for [_, high, _] in &mut piece.1.positions {
                *high = high.max(foot.y + 0.03);
            }
            piece
        })
        .collect();
    let lit = (red / DUST[0]).min(1.0);
    for index in 0..BITS {
        let mut share = || rng.next_f64() as f32;
        let (from, aside, off, size) = (share(), share() * TAU, share(), share());
        let up = (from + age_s / CLIMBS_S).fract();
        let out_m = radius_m * (0.9 + 1.3 * up) * (0.7 + 0.6 * off);
        let angle = turned + aside - winds * up;
        let at =
            foot + Vec3::new(
                angle.cos() * out_m,
                0.15 + up * tall_m * 0.6,
                angle.sin() * out_m,
            ) + hangs * (up * up);
        let color = BIT_COLORS[index % BIT_COLORS.len()];
        // They are let go of at the top, where they are too small to be missed.
        let shows = (hides / HIDES).min(1.0) * ((1.0 - up) * 6.0).min(1.0) * (up * 9.0).min(1.0);
        let color = [color[0] * lit, color[1] * lit, color[2] * lit, shows];
        let size_m = BIT_M.0 + (BIT_M.1 - BIT_M.0) * size;
        pieces.push(puff(at, eye, size_m, color, &mut share));
    }
    pieces
}

impl WhirlLayer {
    /// Where there are some to be seen.
    pub(super) fn places(&self) -> &[Geodetic] {
        &self.places
    }

    fn erase(&mut self, render: &mut dyn RenderPort) {
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }

    /// Those round an eye, each with where its foot is and what is under that.
    fn round(
        eye: DVec3,
        now: Now,
        ground: &dyn Fn(Geodetic) -> Option<(f64, Ground)>,
    ) -> Vec<(Whirl, Geodetic, Ground, f64)> {
        let here = Geodetic::from_ecef(eye);
        let middle = (here.latitude_rad, here.longitude_rad);
        let when = (now.seconds, now.wavers);
        whirls_near(middle, SEEN_WITHIN_M, when, now.wind_m_s)
            .into_iter()
            .filter_map(|(whirl, (latitude_rad, longitude_rad))| {
                let at = Geodetic::new(latitude_rad, longitude_rad, here.height_m);
                let away_m = at.to_ecef().distance(eye);
                if away_m > SEEN_WITHIN_M {
                    return None;
                }
                let (height_m, kind) = ground(at)?;
                let seen = ((SEEN_WITHIN_M - away_m) / FADES_OVER_M).min(1.0);
                let at = Geodetic::new(latitude_rad, longitude_rad, height_m);
                Some((whirl, at, kind, seen))
            })
            .collect()
    }

    /// Shows those round an eye at `eye`, in Earth-centred metres, `over_m` metres over the
    /// ground, or none when the weather is no longer known. `ground` says how high the
    /// ground is at a place and what it is, where dust can rise from it.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        (eye, over_m): (DVec3, f64),
        now: Option<Now>,
        ground: &dyn Fn(Geodetic) -> Option<(f64, Ground)>,
    ) {
        let render = ports.render.as_mut();
        self.erase(render);
        self.places.clear();
        let Some(now) = now.filter(|_| over_m < SEEN_FROM_M) else {
            return;
        };
        let there = Self::round(eye, now, ground);
        let Some((_, first, _, _)) = there.first() else {
            return;
        };
        let frame = LocalFrame::at(*first);
        let from = frame.to_local(eye).as_vec3();
        // Its dust goes round and up by the same clock, which is far too large for 32 bits.
        let age_s = now.seconds.rem_euclid(f64::from(CLIMBS_S)) as f32;
        let mut pieces = Vec::new();
        for (whirl, place, kind, seen) in &there {
            let foot = frame.to_local(place.to_ecef()).as_vec3();
            let ([red, green, blue], much) = match kind {
                Ground::Sand => (SAND, 1.0),
                Ground::Earth => (DUST, 1.0),
                Ground::Paved => (DUST, STREET_SHARE),
            };
            let hides = HIDES * much * (whirl.share * seen) as f32;
            let color = [red * now.lit, green * now.lit, blue * now.lit, hides];
            pieces.extend(pieces_of(whirl, foot, from, color, age_s));
            self.places.push(*place);
        }
        let material = match self.material {
            Some(material) => material,
            None => {
                let Ok(material) = render.create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    unlit: true,
                    double_sided: true,
                    alpha_blend: true,
                    ..MaterialDesc::default()
                }) else {
                    return;
                };
                *self.material.insert(material)
            }
        };
        let Ok(mesh) = render.create_mesh(as_one(pieces)) else {
            return;
        };
        let at =
            Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
        let mut instance = InstanceDesc::new(mesh, material, at);
        instance.casts_shadows = false;
        match render.spawn_instance(instance) {
            Ok(instance) => self.drawn = Some((mesh, instance)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hot(seconds: f64, wavers: f64) -> Now {
        Now {
            seconds,
            wavers,
            wind_m_s: (2.0, 1.0),
            lit: 1.0,
        }
    }

    #[test]
    fn some_stand_on_hot_bare_ground_and_none_elsewhere() {
        let mut ports = ClientPorts::null();
        let mut layer = WhirlLayer::default();
        let eye = Geodetic::from_degrees(34.01, -118.5, 6.0).to_ecef();
        let mut count = |now: Option<Now>, over_m: f64, on: Option<Ground>| {
            let ground = |_: Geodetic| on.map(|kind| (4.0, kind));
            layer.update(&mut ports, (eye, over_m), now, &ground);
            let stats = ports.render.stats();
            assert_eq!(stats.meshes, usize::from(!layer.places().is_empty()));
            assert_eq!(stats.meshes, stats.instances);
            layer.places().len()
        };
        let sum: usize = (0..40)
            .map(|step| {
                let now = Some(hot(f64::from(step) * 50.0, 1.0));
                count(now, 2.0, Some(Ground::Earth))
            })
            .sum();
        assert!((25..=300).contains(&sum), "{sum}");
        let at = |wavers: f64| Some(hot(1_000.0, wavers));
        assert_eq!(count(at(0.0), 2.0, Some(Ground::Earth)), 0);
        assert_eq!(count(at(1.0), 500.0, Some(Ground::Earth)), 0);
        assert_eq!(count(at(1.0), 2.0, None), 0);
        assert_eq!(count(None, 2.0, Some(Ground::Sand)), 0);
    }

    #[test]
    fn its_dust_stands_on_the_ground_and_no_higher_than_it_is_tall() {
        let whirl = Whirl {
            begins_at: (0.5, 0.5),
            gone_m: (3.0, 1.0),
            tall_m: 12.0,
            radius_m: 0.8,
            turned_rad: 40.0,
            share: 1.0,
            seed: 7,
        };
        let pieces = pieces_of(&whirl, Vec3::ZERO, Vec3::new(20.0, 2.0, 0.0), [1.0; 4], 1.0);
        let mesh = as_one(pieces);
        assert_eq!(mesh.validate(), Ok(()));
        for [east, up, south] in &mesh.positions {
            assert!((0.0..16.0).contains(up), "{up}");
            assert!(east.hypot(*south) < 9.0);
        }
    }
}
