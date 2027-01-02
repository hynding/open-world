//! Crows and gulls that fly home over the town as the sun sets, and out again in the morning.
//!
//! Nothing of them is sent: who flies where follows from the place and the clock (see
//! [`flyers_near`]), so that players side by side see the same birds.

use super::materials::once;
use crate::ClientPorts;
use crate::earth::kelp::{Drawn, erase, push_piece, show};
use crate::earth::perchers::looks;
use crate::earth::pigeons::{Axes, Coat, push_bird};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Vec3};
use ow_port_render::{MaterialDesc, MaterialHandle, MeshData};
use ow_wildlife::{
    Flyer, Homing, Outdoors, Percher, Pigeon, PigeonWings, flyers_near, flying_home_share,
};

/// How far from the eye they are drawn, in metres, and how high the eye may be over the
/// ground.
const SEEN_WITHIN_M: f64 = 330.0;
const SEEN_BELOW_M: f64 = 400.0;
/// The most at one time.
const MOST: usize = 180;
/// How near they are drawn whole, in metres. Farther off one is a body and two wings, and as
/// much larger than it is that it is not lost between two dots of the screen.
const WHOLE_WITHIN_M: f32 = 90.0;
const FAR_LARGER: f32 = 1.35;
/// How large a crow is against a pigeon.
const CROW_SIZE: f32 = 1.45;

const CROW: Coat = Coat {
    back: [0.012, 0.012, 0.014],
    wing: [0.016, 0.016, 0.02],
    breast: [0.012, 0.012, 0.013],
    neck: [[0.013, 0.013, 0.016], [0.013, 0.013, 0.016]],
    head: [0.012, 0.012, 0.014],
    bars: [0.01, 0.01, 0.011],
    tail: [0.012, 0.012, 0.013],
    beak: [0.01, 0.01, 0.01],
    feet: [0.012, 0.012, 0.012],
    beak_m: 0.02,
    legs_m: 0.0,
    neck_m: 0.0,
    upright_rad: 0.0,
    wings: 1.0,
};

/// The birds on their way home.
#[derive(Debug, Default)]
pub(crate) struct FlywayLayer {
    material: Option<MaterialHandle>,
    drawn: Option<Drawn>,
    count: usize,
}

/// Which way each kind flies, in radians from north, where the land is toward `inland_rad`.
fn toward_rad(kind: Homing, inland_rad: f64, is_evening: bool) -> f64 {
    let to_land = (kind == Homing::Crow) == is_evening;
    if to_land {
        inland_rad
    } else {
        inland_rad + std::f64::consts::PI
    }
}

/// Adds a bird as it is seen from afar.
fn push_far(mesh: &mut MeshData, axes: &Axes, bird: &Pigeon, coat: &Coat) {
    let up_rad = match bird.wings {
        PigeonWings::Spread(up_rad) | PigeonWings::Held(up_rad) => up_rad as f32,
        PigeonWings::Folded => 0.0,
    };
    let (ahead, up, right) = (
        axes.ahead * FAR_LARGER,
        axes.up * FAR_LARGER,
        axes.right * FAR_LARGER,
    );
    let middle = axes.at + up * 0.13;
    let solid = |[red, green, blue]: [f32; 3]| [red, green, blue, 1.0];
    let (back, breast) = (solid(coat.back), solid(coat.breast));
    let (nose, tail) = (middle + ahead * 0.16, middle - ahead * 0.18);
    let side = right * 0.05;
    push_piece(
        mesh,
        [nose, middle + side, tail, middle - side],
        axes.up,
        [back; 4],
    );
    let keel = middle - up * 0.06;
    push_piece(mesh, [nose, keel, tail, middle], axes.right, [breast; 4]);
    let (sin, cos) = up_rad.sin_cos();
    let bars = solid(coat.bars);
    let wing = solid(coat.wing);
    for way in [right, right * -1.0] {
        let out = way * (0.34 * cos) + up * (0.34 * sin);
        let corners = [
            middle + ahead * 0.06,
            middle + ahead * 0.05 + out * 0.55,
            middle - ahead * 0.06 + out,
            middle - ahead * 0.06,
        ];
        push_piece(mesh, corners, axes.up, [wing, wing, bars, wing]);
    }
}

impl FlywayLayer {
    /// How many are in sight.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Draws those round `eye` at `seconds` of the clock that everyone goes by, on a day like
    /// `day`, over ground so high, in metres above the ellipsoid. `inland_rad` is the compass
    /// direction to the land.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        seconds: f64,
        (day, is_evening): (&Outdoors, bool),
        (ground_m, inland_rad): (f64, f64),
    ) {
        let render = ports.render.as_mut();
        erase(render, &mut self.drawn);
        self.count = 0;
        let share = flying_home_share(day.sun_rad, is_evening, day.rain_mm_h);
        let place = Geodetic::from_ecef(eye);
        if share <= 0.0 || place.height_m - ground_m > SEEN_BELOW_M {
            return;
        }
        let here = (place.latitude_rad, place.longitude_rad);
        let mut flyers: Vec<Flyer> = Vec::new();
        for kind in Homing::ALL {
            let toward_rad = toward_rad(kind, inland_rad, is_evening);
            let kinds = flyers_near(kind, here, SEEN_WITHIN_M, seconds, (toward_rad, share));
            flyers.extend(kinds);
        }
        flyers.truncate(MOST);
        let frame = LocalFrame::at(Geodetic {
            height_m: ground_m,
            ..place
        });
        let mut mesh = MeshData::default();
        for flyer in &flyers {
            let (coat, size) = match flyer.kind {
                Homing::Crow => (CROW, CROW_SIZE),
                Homing::Gull => looks(Percher::Gull),
            };
            let (east, up, north) = flyer.bird.at_m;
            let (sin, cos) = (flyer.bird.heading_rad as f32).sin_cos();
            let axes = Axes {
                at: Vec3::new(east as f32, up as f32, -north as f32),
                ahead: Vec3::new(sin, 0.0, -cos) * size,
                up: Vec3::Y * size,
                right: Vec3::new(cos, 0.0, sin) * size,
            };
            let eye_m = Vec3::Y * (place.height_m - ground_m) as f32;
            if (axes.at - eye_m).length() < WHOLE_WITHIN_M {
                push_bird(&mut mesh, &axes, &flyer.bird, &coat, |color| color);
            } else {
                push_far(&mut mesh, &axes, &flyer.bird, &coat);
            }
        }
        let desc = MaterialDesc {
            roughness: 1.0,
            double_sided: true,
            ..MaterialDesc::default()
        };
        if let Some(material) = once(&mut self.material, render, desc) {
            self.drawn = show(render, mesh, material, &frame);
            self.count = flyers.len();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_fly_over_at_dusk_and_are_gone_by_night() {
        let mut ports = ClientPorts::null();
        let mut layer = FlywayLayer::default();
        let eye = Geodetic::from_degrees(34.01, -118.49, 32.0).to_ecef();
        let at = |sun_rad: f64| Outdoors {
            air_c: 18.0,
            wind_m_s: 2.0,
            rain_mm_h: 0.0,
            sun_rad,
            day_of_year: 200.0,
        };
        layer.update(&mut ports, eye, 900.0, (&at(0.04), true), (30.0, 1.0));
        assert!((6..=MOST).contains(&layer.count()), "{}", layer.count());
        assert_eq!(ports.render.stats().instances, 1);
        for sun_rad in [1.0, -0.4] {
            layer.update(&mut ports, eye, 900.0, (&at(sun_rad), true), (30.0, 1.0));
            assert_eq!(layer.count(), 0);
            assert_eq!(ports.render.stats().instances, 0);
        }
    }

    #[test]
    fn crows_sleep_inland_and_gulls_by_the_water() {
        let evening = |kind| toward_rad(kind, 1.0, true);
        assert_eq!(evening(Homing::Crow), 1.0);
        assert_ne!(evening(Homing::Gull), 1.0);
        assert_eq!(toward_rad(Homing::Gull, 1.0, false), 1.0);
    }
}
