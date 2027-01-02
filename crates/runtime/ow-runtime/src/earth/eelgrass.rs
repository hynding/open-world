//! Eelgrass on the sandy floor of the sea: long green ribbons that stand in patches and bend
//! with the stream. It grows only in the beds that whoever makes a world names, always in the
//! same places, and like the kelp it is there only for who looks.

use crate::ClientPorts;
use crate::earth::kelp::{Drawn, GroundM, erase, is_kelp_at, push_piece, show};
use crate::earth::seabed::{Home, Squares, homes};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Vec3, hypot};
use ow_port_render::{MaterialDesc, MaterialHandle, MeshData, RenderPort};
use std::f64::consts::TAU;

/// A place on the sea floor that eelgrass grows at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EelgrassBed {
    /// The latitude of its middle, in degrees north.
    pub latitude_deg: f64,
    /// The longitude of its middle, in degrees east.
    pub longitude_deg: f64,
    /// How far from there it reaches, in metres.
    pub reach_m: f64,
}

/// How deep the sea is where it grows, in metres: too near the shore the surf tears it out, and
/// farther down it is too dark.
const DEPTH_M: (f64, f64) = (2.5, 18.0);
/// The sides of the squares that have at most one tuft each, in metres, and the share that has
/// in the thick of a bed.
const SQUARE_M: f64 = 0.55;
const TUFTS: f64 = 0.92;
/// How wide the patches of a bed are, in metres, and the share of its floor they take.
const PATCH_M: f64 = 7.0;
const PATCHES: f64 = 0.62;
/// How far from the eye it is drawn, in metres, and how high over the sea the eye may be.
const SEEN_WITHIN_M: f64 = 17.0;
const SEEN_FROM_M: f64 = 3.0;
/// It is looked again what grows about once the eye has gone this far, in metres, and, while
/// nothing does, this often, in seconds.
const LOOKED_AFTER_M: f64 = 3.0;
const LOOKED_EVERY_S: f64 = 2.0;
/// How many blades a tuft has, how long they are, and how wide, in metres.
const BLADES: usize = 6;
const LONG_M: (f64, f64) = (0.55, 1.25);
const WIDE_M: f64 = 0.02;
/// How far apart the blades of a tuft stand, in metres.
const APART_M: f64 = 0.24;
/// How far a blade leans by itself, and how far a stream bends its tip, both as shares of its
/// length, and how fast the sea runs when it bends it so far, in metres per second.
const LEANS: f64 = 0.3;
const BENDS: f64 = 0.6;
const BENDS_ALL_M_S: f64 = 0.3;
/// How much the stream has to change for the blades to be drawn anew, in metres per second.
const BENT_ANEW_M_S: f64 = 0.04;
/// How far the swell moves the tip of a blade, in metres.
const SWAYS_M: f32 = 0.16;
/// The joints of a blade, as shares of its length.
const JOINTS: [f64; 4] = [0.0, 0.35, 0.7, 1.0];
/// Its colours at the foot and at the tip, as linear red, green and blue.
const FOOT: [f32; 3] = [0.05, 0.11, 0.02];
const TIP: [f32; 3] = [0.13, 0.24, 0.05];
const SALT: u64 = 0x6565_6c67;

/// The eelgrass round the eye.
#[derive(Debug, Default)]
pub(crate) struct EelgrassLayer {
    beds: Vec<EelgrassBed>,
    tufts: Vec<Home>,
    looked: Option<(DVec3, f64)>,
    material: Option<MaterialHandle>,
    drawn: Option<Drawn>,
    /// How the sea ran when it was drawn, in metres per second east and south.
    bent: (f64, f64),
}

/// How thick it stands at a place, 0 to 1: patches with bare sand between, and thinner toward
/// the edge of a bed. Where kelp grows there is rock, and no sand for it to root in.
fn thick(beds: &[EelgrassBed], at: Geodetic) -> f64 {
    let frame = LocalFrame::at(Geodetic {
        height_m: 0.0,
        ..at
    });
    let inside = beds.iter().map(|bed| {
        let middle = Geodetic::from_degrees(bed.latitude_deg, bed.longitude_deg, 0.0);
        let off = frame.to_local(middle.to_ecef());
        let share = hypot(off.x, off.z) / bed.reach_m.max(1.0);
        ((1.0 - share) * 3.0).clamp(0.0, 1.0)
    });
    let bed = inside.fold(0.0, f64::max);
    if bed <= 0.0 || is_kelp_at(at.latitude_rad, at.longitude_rad) {
        return 0.0;
    }
    let north = at.latitude_rad * ow_geo::MEAN_RADIUS_M / PATCH_M;
    let east = at.longitude_rad * at.latitude_rad.cos() * ow_geo::MEAN_RADIUS_M / PATCH_M;
    let waves = (north * 1.9 + (east * 1.3).sin()).sin() + (east * 2.3 - (north * 0.9).cos()).sin();
    let patch = (waves * 0.5 + (PATCHES - 0.5) * 2.0) * 3.0;
    bed * patch.clamp(0.0, 1.0)
}

/// Adds a tuft that stands at `foot`, with Y up, in a sea that runs so fast east and south.
fn push_tuft(mesh: &mut MeshData, foot: Vec3, seed: u64, (east_m_s, south_m_s): (f64, f64)) {
    let mut rng = SeededRng::new(seed);
    let bend = |m_s: f64| (m_s / BENDS_ALL_M_S).clamp(-1.0, 1.0) * BENDS;
    let (east, south) = (bend(east_m_s), bend(south_m_s));
    for _ in 0..BLADES {
        let long_m = rng.range(LONG_M.0, LONG_M.1);
        let at = DVec3::new(
            rng.range(-APART_M, APART_M),
            0.0,
            rng.range(-APART_M, APART_M),
        );
        let (sin, cos) = rng.range(0.0, TAU).sin_cos();
        let leans = LEANS * rng.next_f64();
        let shade = rng.range(0.75, 1.15) as f32;
        let place = |up: f64| {
            let out = up * up * long_m;
            let (x, z) = ((cos * leans + east) * out, (sin * leans + south) * out);
            // A blade that bends reaches less far up.
            let high = (up * long_m).powi(2) - (x * x + z * z) * 0.6;
            foot + (at + DVec3::new(x, high.max(0.0).sqrt(), z)).as_vec3()
        };
        let half = (DVec3::new(-sin, 0.0, cos) * (WIDE_M * 0.5)).as_vec3();
        let normal = Vec3::new(cos as f32, 0.6, sin as f32).normalize_or(Vec3::Y);
        let paint = |up: f64| {
            let mut color = [0.0, 0.0, 0.0, (up * up) as f32];
            for (channel, (foot, tip)) in color.iter_mut().zip(FOOT.iter().zip(TIP)) {
                *channel = (foot + (tip - foot) * up as f32) * shade;
            }
            color
        };
        for joint in JOINTS.windows(2) {
            let [low, high] = [joint[0], joint[1]];
            let (from, to) = (place(low), place(high));
            // It is as wide all the way, and round at the tip.
            let end = if high >= 1.0 { half * 0.35 } else { half };
            push_piece(
                mesh,
                [from - half, from + half, to + end, to - end],
                normal,
                [paint(low), paint(low), paint(high), paint(high)],
            );
        }
    }
}

impl EelgrassLayer {
    /// What grows in some beds.
    pub(crate) fn new(beds: Vec<EelgrassBed>) -> Self {
        Self {
            beds,
            ..Self::default()
        }
    }

    /// How many tufts are near.
    pub(crate) fn count(&self) -> usize {
        self.tufts.len()
    }

    /// Draws it round `eye` in a sea that stands at `level_m` and runs so fast east and south,
    /// `seconds` into the clock.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        (seconds, level_m): (f64, f64),
        stream: (f64, f64),
        ground_m: GroundM<'_>,
    ) {
        let render = ports.render.as_mut();
        let place = Geodetic::from_ecef(eye);
        let is_near = place.height_m - level_m < SEEN_FROM_M
            && self.beds.iter().any(|bed| {
                let middle = Geodetic::from_degrees(bed.latitude_deg, bed.longitude_deg, level_m);
                middle.to_ecef().distance(eye) < bed.reach_m + SEEN_WITHIN_M + 60.0
            });
        if !is_near {
            erase(render, &mut self.drawn);
            self.tufts.clear();
            self.looked = None;
            return;
        }
        let looks = self.looked.is_none_or(|(from, at_s)| {
            from.distance(eye) > LOOKED_AFTER_M
                || (self.tufts.is_empty() && !(0.0..LOOKED_EVERY_S).contains(&(seconds - at_s)))
        });
        let has_turned = hypot(stream.0 - self.bent.0, stream.1 - self.bent.1) > BENT_ANEW_M_S;
        if !looks && !has_turned {
            return;
        }
        if looks {
            self.looked = Some((eye, seconds));
            let squares = Squares {
                side_m: SQUARE_M,
                share: TUFTS,
                salt: SALT,
                within_m: SEEN_WITHIN_M,
            };
            self.tufts = homes(place, squares, (level_m, DEPTH_M), ground_m);
            let beds = &self.beds;
            self.tufts.retain(|tuft| {
                let share = (tuft.seed >> 40) as f64 / f64::from(1_u32 << 24);
                let away_m = tuft.at.to_ecef().distance(eye);
                away_m < SEEN_WITHIN_M + LOOKED_AFTER_M && share < thick(beds, tuft.at)
            });
        }
        erase(render, &mut self.drawn);
        self.bent = stream;
        if self.tufts.is_empty() {
            return;
        }
        let frame = LocalFrame::at(Geodetic {
            height_m: level_m,
            ..place
        });
        let mut mesh = MeshData::default();
        for tuft in &self.tufts {
            let foot = frame.to_local(tuft.at.to_ecef()).as_vec3();
            push_tuft(&mut mesh, foot, tuft.seed, stream);
        }
        if let Some(material) = self.material_in(render) {
            self.drawn = show(render, mesh, material, &frame);
        }
    }

    fn material_in(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        if self.material.is_none() {
            let blade = MaterialDesc {
                roughness: 0.55,
                double_sided: true,
                sway_m: SWAYS_M,
                ..MaterialDesc::default()
            };
            self.material = render.create_material(blade).ok();
        }
        self.material
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BED: EelgrassBed = EelgrassBed {
        latitude_deg: 34.03,
        longitude_deg: -118.6,
        reach_m: 60.0,
    };

    fn count(beds: Vec<EelgrassBed>, longitude_deg: f64, (eye_m, floor_m): (f64, f64)) -> usize {
        let mut ports = ClientPorts::null();
        let mut layer = EelgrassLayer::new(beds);
        let eye = Geodetic::from_degrees(34.03, longitude_deg, eye_m).to_ecef();
        layer.update(&mut ports, eye, (5.0, 0.0), (0.1, 0.0), &|_, _| {
            Some(floor_m)
        });
        layer.count()
    }

    #[test]
    fn it_grows_in_its_beds_at_some_depths_and_nowhere_else() {
        let there = count(vec![BED], -118.6, (-8.0, -10.0));
        assert!((600..2_600).contains(&there), "{there} tufts");
        assert_eq!(count(vec![BED], -118.6, (-8.0, -10.0)), there);
        assert_eq!(count(vec![], -118.6, (-8.0, -10.0)), 0);
        assert_eq!(count(vec![BED], -118.602, (-8.0, -10.0)), 0);
        assert_eq!(count(vec![BED], -118.6, (-20.0, -25.0)), 0);
        assert_eq!(count(vec![BED], -118.6, (30.0, -10.0)), 0);
    }

    #[test]
    fn a_tuft_stands_on_the_sand_and_bends_with_the_sea() {
        let tuft = |stream| {
            let mut mesh = MeshData::default();
            push_tuft(&mut mesh, Vec3::ZERO, 7, stream);
            assert_eq!(mesh.validate(), Ok(()));
            mesh
        };
        let high = |mesh: &MeshData| mesh.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
        let east = |mesh: &MeshData| {
            mesh.positions.iter().map(|at| at[0]).sum::<f32>() / mesh.positions.len() as f32
        };
        let (still, bent) = (tuft((0.0, 0.0)), tuft((0.3, 0.0)));
        assert!((0.6..1.3).contains(&high(&still)), "{}", high(&still));
        assert!(high(&bent) < high(&still));
        assert!(east(&bent) > east(&still) + 0.1);
        assert!(still.positions.iter().all(|at| at[1] >= -0.001));
    }
}
