//! Terns over the surf round the eye: they go up and down along the beach, hang in the air and
//! drop into the water after small fish.
//!
//! Nothing of them is sent. Which stretches of the shore have some follows from where they are,
//! and where each bird is from the clock, so that players side by side see the same ones.

use super::materials::once;
use crate::ClientPorts;
use crate::earth::kelp::{Drawn, GroundM, erase, push_piece, show};
use crate::earth::pigeons::{Axes, Coat, push_bird};
use crate::earth::waders::{Flock, Spread, flocks_near};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_render::{MaterialDesc, MaterialHandle, MeshData};
use ow_wildlife::{
    Outdoors, Pigeon, PigeonWings, TERNS_ROAM_M, tern, terns_are_out, terns_in_band,
};
use std::f64::consts::TAU;

/// Where they are along the shore.
const TERNS: Spread = Spread {
    salt: 0x7465_726e,
    square_m: 130.0,
    share: 0.45,
    steps: 13,
    roams_m: TERNS_ROAM_M,
    even_within_m: 2.5,
    within_m: 190.0,
    most: 3,
};
/// How often it is looked where there are some, in seconds, and how far the eye goes before it
/// is again, in metres.
const LOOKED_EVERY_S: f64 = 10.0;
const LOOKED_AFTER_M: f64 = 25.0;
/// How large one is, as a share of a pigeon.
const SIZE: f32 = 1.1;
/// How much lighter or darker than most each may be.
const VARIES: f32 = 0.05;
/// How many drops a splash has, how high and how far out they go, in metres, and how wide one
/// is.
const DROPS: u64 = 9;
const SPLASH_HIGH_M: f64 = 0.6;
const SPLASH_OUT_M: f64 = 0.4;
const DROP_WIDE_M: f32 = 0.045;
const FOAM: [f32; 4] = [0.9, 0.93, 0.95, 1.0];

/// White with a light grey back, a black cap and an orange beak.
const TERN: Coat = Coat {
    back: [0.5, 0.52, 0.54],
    wing: [0.56, 0.58, 0.6],
    breast: [0.86, 0.86, 0.86],
    neck: [[0.84, 0.84, 0.84], [0.84, 0.84, 0.84]],
    head: [0.02, 0.02, 0.022],
    bars: [0.4, 0.42, 0.44],
    tail: [0.84, 0.84, 0.84],
    beak: [0.75, 0.22, 0.03],
    feet: [0.02, 0.02, 0.022],
    beak_m: 0.045,
    legs_m: 0.0,
    neck_m: 0.0,
    upright_rad: 0.0,
    wings: 1.6,
};

/// The terns round the eye.
#[derive(Debug, Default)]
pub(crate) struct Terns {
    bands: Vec<Flock>,
    looked: Option<(DVec3, f64)>,
    material: Option<MaterialHandle>,
    drawn: Option<Drawn>,
    count: usize,
}

/// Adds what a bird throws up where it went in, so far through, 0 to 1, as it is.
fn push_splash(mesh: &mut MeshData, at: Vec3, through: f64, seed: u64) {
    for drop in 0..DROPS {
        let mut rng = SeededRng::new(seed).fork(drop);
        let (sin, cos) = (rng.next_f64() * TAU).sin_cos();
        let (out, high) = (rng.range(0.3, 1.0), rng.range(0.4, 1.0));
        let out_m = SPLASH_OUT_M * out * (0.25 + through);
        let up_m = 4.0 * SPLASH_HIGH_M * high * through * (1.0 - through);
        let foot = at + Vec3::new((sin * out_m) as f32, 0.0, (cos * out_m) as f32);
        let tip = foot + Vec3::new(0.0, up_m as f32 + 0.02, 0.0);
        // Crossed, to be seen from every side.
        for aside in [Vec3::X, Vec3::Z] {
            let wide = aside * DROP_WIDE_M;
            push_piece(
                mesh,
                [foot - wide, foot + wide, tip + wide * 0.5, tip - wide * 0.5],
                Vec3::Y,
                [FOAM; 4],
            );
        }
    }
}

impl Terns {
    /// How many are drawn.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Draws them as they are round `eye` at `seconds` of the world's clock on a day like `day`,
    /// with the still sea `level_m` high.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        (day, seconds, level_m): (&Outdoors, f64, f64),
        ground_m: GroundM<'_>,
    ) {
        let render = ports.render.as_mut();
        erase(render, &mut self.drawn);
        self.count = 0;
        if !terns_are_out(day) {
            return;
        }
        let looks = self.looked.is_none_or(|(at, when)| {
            at.distance(eye) > LOOKED_AFTER_M || !(0.0..LOOKED_EVERY_S).contains(&(seconds - when))
        });
        if looks {
            self.looked = Some((eye, seconds));
            self.bands = flocks_near(&TERNS, eye, level_m, ground_m);
        }
        let Some(first) = self.bands.first() else {
            return;
        };
        let middle = LocalFrame::at(Geodetic::from_ecef(first.at));
        let mut mesh = MeshData::default();
        let mut count = 0;
        for band in &self.bands {
            let home = Geodetic {
                height_m: level_m,
                ..Geodetic::from_ecef(band.at)
            };
            let home = middle.to_local(home.to_ecef()).as_vec3();
            let (sin, cos) = (band.to_sea_rad.sin(), band.to_sea_rad.cos());
            let place = |along: f64, up: f64, out: f64| {
                let (east, north) = (sin * out + cos * along, cos * out - sin * along);
                home + Vec3::new(east as f32, up as f32, -north as f32)
            };
            for number in 0..terns_in_band(band.seed, day.day_of_year) {
                let it = tern(band.seed, number, seconds);
                let seed = band.seed ^ (u64::from(number) << 32);
                if let Some(((along, out), through)) = it.splash {
                    push_splash(&mut mesh, place(along, 0.0, out), through, seed);
                }
                count += 1;
                if it.is_under {
                    continue;
                }
                let (along, up, out) = it.at_m;
                let heading_rad = (band.to_sea_rad + it.heading_rad) as f32;
                let level = Vec3::new(heading_rad.sin(), 0.0, -heading_rad.cos());
                let (climbs, goes) = (it.pitch_rad as f32).sin_cos();
                let axes = Axes {
                    at: place(along, up, out),
                    ahead: (level * goes + Vec3::Y * climbs) * SIZE,
                    up: (Vec3::Y * goes - level * climbs) * SIZE,
                    right: Vec3::new(heading_rad.cos(), 0.0, heading_rad.sin()) * SIZE,
                };
                let bird = Pigeon {
                    at_m: it.at_m,
                    heading_rad: it.heading_rad,
                    pecks: 0.0,
                    nods: 0.0,
                    wings: PigeonWings::Spread(it.wings_rad),
                };
                let own = SeededRng::new(seed).next_f64() as f32;
                let times = 1.0 + (own * 2.0 - 1.0) * VARIES;
                let paint = |color: [f32; 3]| color.map(|channel| (channel * times).min(1.0));
                push_bird(&mut mesh, &axes, &bird, &TERN, paint);
            }
        }
        let desc = MaterialDesc {
            roughness: 0.7,
            double_sided: true,
            ..MaterialDesc::default()
        };
        let Some(material) = once(&mut self.material, render, desc) else {
            return;
        };
        self.drawn = show(render, mesh, material, &middle);
        self.count = if self.drawn.is_some() { count } else { 0 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::MEAN_RADIUS_M;

    const WEST_RAD: f64 = -118.5 * std::f64::consts::PI / 180.0;

    /// Ground that rises from the sea in the west, a metre in twenty-five.
    fn shore(_: f64, longitude_rad: f64) -> Option<f64> {
        Some((longitude_rad - WEST_RAD) * MEAN_RADIUS_M * 0.829 * 0.04)
    }

    const DAY: Outdoors = Outdoors {
        air_c: 18.0,
        wind_m_s: 3.0,
        rain_mm_h: 0.0,
        sun_rad: 0.6,
        day_of_year: 180.0,
    };

    #[test]
    fn they_fish_along_the_beach_by_day_and_nowhere_inland() {
        let mut ports = ClientPorts::null();
        let eye = |north_m: f64, inland_m: f64| {
            Geodetic::new(
                34.0_f64.to_radians() + north_m / MEAN_RADIUS_M,
                WEST_RAD + inland_m / (MEAN_RADIUS_M * 0.829),
                2.0,
            )
            .to_ecef()
        };
        let mut seen = 0;
        for step in 0..12 {
            let mut terns = Terns::default();
            let north_m = f64::from(step) * 130.0;
            terns.update(&mut ports, eye(north_m, 20.0), (&DAY, 9.0, 0.4), &shore);
            seen += usize::from(terns.count() > 0);
            for band in &terns.bands {
                assert!((band.to_sea_rad.sin() + 1.0).abs() < 1e-3);
            }
            let night = Outdoors {
                sun_rad: -0.3,
                ..DAY
            };
            terns.update(&mut ports, eye(north_m, 20.0), (&night, 9.1, 0.4), &shore);
            assert_eq!(terns.count(), 0);
            let mut inland = Terns::default();
            inland.update(&mut ports, eye(north_m, 600.0), (&DAY, 9.0, 0.4), &shore);
            assert_eq!(inland.count(), 0);
        }
        assert!(seen > 6, "terns at {seen} places of twelve");
    }

    #[test]
    fn a_splash_rises_and_falls() {
        let high = |through: f64| {
            let mut mesh = MeshData::default();
            push_splash(&mut mesh, Vec3::ZERO, through, 3);
            assert!(mesh.validate().is_ok());
            let up = mesh.positions.iter().map(|at| at[1]);
            up.fold(f32::MIN, f32::max)
        };
        assert!(high(0.5) > 0.4 && high(0.02) < 0.1 && high(0.98) < 0.1);
    }
}
