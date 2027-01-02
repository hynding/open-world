//! Hail on the ground round the eye: lumps of ice that come down, bounce once or twice and
//! lie there white until they melt.
//!
//! Nothing of it is sent, and no lump is remembered: each square of ground has one at a time,
//! and where it is follows from the square and the clock.

use crate::ClientPorts;
use crate::earth::kelp::{Drawn, GroundM, erase, show};
use crate::earth::materials::once;
use crate::earth::rain::push_lump;
use ow_geo::{Geodetic, LocalFrame, MEAN_RADIUS_M};
use ow_math::{DVec3, SeededRng, smoothstep};
use ow_port_render::{MaterialDesc, MaterialHandle, MeshData};
use std::collections::BTreeMap;

/// The side of the squares of ground, in metres, and how far from the eye there are any.
const SQUARE_M: f64 = 0.3;
const WITHIN_M: f64 = 9.0;
/// How high over the ground the eye may be.
const SEEN_BELOW_M: f64 = 14.0;
/// How long a lump is there, in seconds, and how much of that it bounces.
const TURN_S: (f64, f64) = (3.0, 7.0);
const BOUNCES_S: f64 = 0.75;
/// How high it bounces, in metres, and how far, and how large it is.
const BOUNCES_M: (f64, f64) = (0.08, 0.34);
const ROLLS_M: f64 = 0.3;
const SIZE_M: (f64, f64) = (0.009, 0.021);
/// How many heights of the ground are asked for in a frame.
const ASKED_A_FRAME: usize = 250;
/// Tells its numbers from those others draw for the same place.
const SALT: u64 = 0x6963_6520;

/// The hail that lies round the eye.
#[derive(Debug, Default)]
pub(crate) struct Hailstones {
    /// How high the ground of each square is, in metres, where it is known.
    ground: BTreeMap<(i64, i64), Option<f64>>,
    material: Option<MaterialHandle>,
    drawn: Option<Drawn>,
    count: usize,
}

impl Hailstones {
    /// How many lumps there are.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Draws them round `eye`, `seconds` into the clock that everyone goes by, where it hails
    /// so hard, 0 to 1.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        seconds: f64,
        hail: f64,
        ground_m: GroundM<'_>,
    ) {
        let render = ports.render.as_mut();
        erase(render, &mut self.drawn);
        self.count = 0;
        if hail <= 0.0 {
            self.ground.clear();
            return;
        }
        let place = Geodetic::from_ecef(eye);
        let side_rad = SQUARE_M / MEAN_RADIUS_M;
        // As wide as they are deep; the same for all who are near one another.
        let wide_rad = side_rad
            / ((place.latitude_rad * 500.0).round() / 500.0)
                .cos()
                .max(0.05);
        let row = (place.latitude_rad / side_rad).floor() as i64;
        let column = (place.longitude_rad / wide_rad).floor() as i64;
        let reach = (WITHIN_M / SQUARE_M).ceil() as i64;
        let is_near = |(r, c): (i64, i64)| (r - row).pow(2) + (c - column).pow(2) <= reach * reach;
        self.ground.retain(|square, _| is_near(*square));
        let frame = LocalFrame::at(place);
        let mut mesh = MeshData::default();
        let mut asked = 0;
        for r in row - reach..=row + reach {
            for c in column - reach..=column + reach {
                if !is_near((r, c)) {
                    continue;
                }
                let middle = Geodetic::new(
                    (r as f64 + 0.5) * side_rad,
                    (c as f64 + 0.5) * wide_rad,
                    0.0,
                );
                let known = match self.ground.get(&(r, c)) {
                    Some(known) => *known,
                    None if asked < ASKED_A_FRAME => {
                        asked += 1;
                        let ground_m = ground_m(middle.latitude_rad, middle.longitude_rad);
                        self.ground.insert((r, c), ground_m);
                        ground_m
                    }
                    None => None,
                };
                let Some(ground_m) = known.filter(|ground| place.height_m - ground < SEEN_BELOW_M)
                else {
                    continue;
                };
                let mut rng = SeededRng::new(SALT).fork(r as u64).fork(c as u64);
                let turn_s = rng.range(TURN_S.0, TURN_S.1);
                let clock = seconds / turn_s + rng.next_f64();
                let mut rng = rng.fork(clock.floor() as i64 as u64);
                if rng.next_f64() >= hail {
                    continue;
                }
                let gone_s = (clock - clock.floor()) * turn_s;
                let turn = rng.range(0.0, std::f64::consts::TAU);
                let high_m = rng.range(BOUNCES_M.0, BOUNCES_M.1);
                let through = (gone_s / BOUNCES_S).min(1.0);
                // A high bounce, a low one, and then it lies.
                let up_m = if through < 0.65 {
                    let t = through / 0.65;
                    4.0 * high_m * t * (1.0 - t)
                } else {
                    let t = (through - 0.65) / 0.35;
                    high_m * t * (1.0 - t)
                };
                let (sin, cos) = turn.sin_cos();
                let out_m = ROLLS_M * through.sqrt() + rng.range(-0.2, 0.2);
                let melts = 1.0 - smoothstep(turn_s * 0.7, turn_s, gone_s);
                let size_m = rng.range(SIZE_M.0, SIZE_M.1) * melts;
                let at = Geodetic {
                    height_m: ground_m + up_m + size_m * 0.7,
                    ..middle
                };
                let at = frame.to_local(at.to_ecef()) + DVec3::new(sin * out_m, 0.0, cos * out_m);
                push_lump(&mut mesh, at.as_vec3().to_array(), size_m as f32);
                self.count += 1;
            }
        }
        let desc = MaterialDesc {
            base_color: [0.93, 0.95, 0.97, 1.0],
            roughness: 0.5,
            double_sided: true,
            ..MaterialDesc::default()
        };
        if let Some(material) = once(&mut self.material, render, desc) {
            self.drawn = show(render, mesh, material, &frame);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_lie_round_the_eye_while_it_hails_and_not_on_a_ground_far_below() {
        let mut ports = ClientPorts::null();
        let mut stones = Hailstones::default();
        let at = |height_m| Geodetic::from_degrees(34.01, -118.49, height_m).to_ecef();
        let ground_m = |_: f64, _: f64| Some(20.0);
        // The ground is asked for by and by.
        for frame in 0..14 {
            let seconds = 50.0 + f64::from(frame) * 0.1;
            stones.update(&mut ports, at(21.7), seconds, 1.0, &ground_m);
        }
        assert!(stones.count() > 1_000, "{}", stones.count());
        assert_eq!(ports.render.stats().instances, 1);
        stones.update(&mut ports, at(60.0), 52.0, 1.0, &ground_m);
        assert_eq!(stones.count(), 0);
        stones.update(&mut ports, at(21.7), 52.0, 0.0, &ground_m);
        assert_eq!(ports.render.stats().instances, 0);
    }
}
