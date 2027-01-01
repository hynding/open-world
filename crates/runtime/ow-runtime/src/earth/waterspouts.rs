//! Waterspouts over the sea, as [`ow_weather::Spout`] has them: a column of cloud that winds
//! down from the sky, the lowered cloud it hangs from and the spray it tears off the sea.

use super::flames::{Piece, across, as_one, puff};
use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3, smoothstep};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_weather::Spout;
use std::f32::consts::TAU;

/// How far off they are seen, in metres, and over how much of the end of that they fade.
const SEEN_WITHIN_M: f64 = 9_000.0;
const FADES_OVER_M: f64 = 1_500.0;
/// Of how many rings the column is made and how many places there are across each.
const RINGS: usize = 56;
const ACROSS: usize = 11;
/// How wide the column is at its foot and at the cloud, against the radius it is felt at.
const FOOT_WIDE: f32 = 0.75;
const TOP_WIDE: f32 = 4.5;
/// How steeply it opens toward the cloud.
const OPENS: f32 = 2.6;
/// How far it bends aside on its way down, as a share of its height, and how long it takes to
/// bend to and fro, in seconds.
const BENDS: f32 = 0.16;
const BENDS_S: f64 = 19.0;
/// How often the streaks of the column go round on its way up, how many there are, and how
/// fast they turn, in radians a second.
const WINDS: f32 = 2.5;
const STREAKS: f32 = 3.0;
const TURNS_RAD_S: f64 = 2.6;
/// How much of what is behind it the column hides, and how much the streaks change that.
const HIDES: f32 = 0.9;
const STREAK_SHARE: f32 = 0.3;
/// Of how many puffs the spray at the foot is made and the cloud above, and how long a puff of
/// spray takes to rise, in seconds.
const SPRAY: usize = 46;
const CLOUD: usize = 34;
const RISES_S: f32 = 2.8;
/// How high the spray stands and how far out it goes, against the radius.
const SPRAY_TALL: f32 = 2.6;
const SPRAY_WIDE: f32 = 2.4;
/// How thick the lowered cloud is, as a share of the height of the column, and how wide,
/// against the radius.
const CLOUD_THICK: f32 = 0.09;
const CLOUD_WIDE: f32 = 10.0;
/// How much of it is seen through the haze between: at the distance one sees, this is the
/// exponent. A thing as large as this is made out when a pier no longer is.
const HAZE: f64 = 0.35;
/// What sees to it that it is drawn after the sheet of clouds, which is put in order by its
/// middle overhead and would be painted over it. As a fraction of how far off it is.
const BEFORE_CLOUDS: f32 = 0.002;
/// The colours of the column, the cloud and the spray against that of the haze at the horizon,
/// before which they are seen.
const COLUMN: [f32; 3] = [0.4, 0.44, 0.5];
const OVERHEAD: [f32; 3] = [0.36, 0.4, 0.46];
const WHITE: [f32; 3] = [1.1, 1.12, 1.13];
/// Mixed into the number of one for how its puffs lie.
const SALT: u64 = 0x0073_7072_6179;

/// The waterspouts that are to be seen.
#[derive(Debug, Default)]
pub(super) struct WaterspoutLayer {
    drawn: Vec<(MeshHandle, InstanceHandle)>,
    material: Option<MaterialHandle>,
    /// Where the feet of those that are drawn stand, in Earth-centred metres.
    feet: Vec<DVec3>,
}

/// What one looks like at a moment.
#[derive(Debug, Clone, Copy)]
struct Look {
    radius_m: f32,
    tall_m: f32,
    /// How much of it there is, 0 to 1.
    share: f32,
    /// How far it can be made out, 0 to 1.
    seen: f32,
    /// The colour of the haze at the horizon, linear.
    haze: [f32; 3],
    /// How far its streaks have turned and how it bends, in radians.
    turned_rad: f32,
    bends_rad: f32,
    /// How far through the rise of a puff the clock is, 0 to 1.
    rises: f32,
    number: u32,
}

impl Look {
    fn of(spout: &Spout, seconds: f64, seen: f64, haze: [f32; 3]) -> Self {
        let turn = std::f64::consts::TAU;
        // The clock is far too large for 32 bits, and these only matter as angles.
        let angle = |rad: f64| rad.rem_euclid(turn) as f32;
        Self {
            radius_m: spout.radius_m as f32,
            tall_m: spout.tall_m as f32,
            share: spout.share_at(seconds) as f32,
            seen: seen as f32,
            haze,
            turned_rad: angle(seconds * TURNS_RAD_S),
            bends_rad: angle(seconds / BENDS_S * turn + f64::from(spout.number)),
            rises: (seconds / f64::from(RISES_S)).rem_euclid(1.0) as f32,
            number: spout.number,
        }
    }

    /// Where the middle of the column is at a share of its height, from its foot.
    fn middle(&self, up: f32) -> Vec3 {
        // It hangs still at the cloud and at the sea, and most aside between them.
        let aside = BENDS * self.tall_m * (up * (1.0 - up)) * 2.0;
        let wave = self.bends_rad + up * 3.0;
        Vec3::new(wave.sin() * aside, up * self.tall_m, wave.cos() * aside)
    }

    fn wide_m(&self, up: f32) -> f32 {
        let opens = up.powf(OPENS);
        self.radius_m * (FOOT_WIDE + (TOP_WIDE - FOOT_WIDE) * opens)
    }

    fn colored(&self, color: [f32; 3], hides: f32) -> [f32; 4] {
        let [red, green, blue]: [f32; 3] =
            std::array::from_fn(|at| (color[at] * self.haze[at]).clamp(0.0, 1.0));
        [red, green, blue, (hides * self.seen).clamp(0.0, 1.0)]
    }

    /// The column, seen from `eye`: rings that face it, thin at both edges.
    fn column(&self, eye: Vec3) -> Vec<Piece> {
        // It comes down out of the cloud, and draws back up into it.
        let ends_at = 1.0 - smoothstep(0.0, 0.85, f64::from(self.share)) as f32;
        let hides = HIDES * (0.35 + 0.65 * self.share) * (self.share * 8.0).min(1.0);
        let ring = |index: usize| {
            let up = index as f32 / RINGS as f32;
            let middle = self.middle(up);
            let (right, _) = across(Vec3::new(middle.x, eye.y, middle.z), eye);
            // It runs to a point where it ends in the air.
            let tip =
                smoothstep(f64::from(ends_at), f64::from(ends_at) + 0.12, f64::from(up)) as f32;
            let tip = if ends_at > 0.01 { tip } else { 1.0 };
            let wide_m = self.wide_m(up) * (0.3 + 0.7 * tip);
            // It is lost in the cloud.
            let shows = hides * tip * (1.0 - smoothstep(0.9, 1.0, f64::from(up)) as f32 * 0.6);
            (0..ACROSS).map(move |place| {
                let side = place as f32 / (ACROSS - 1) as f32 * 2.0 - 1.0;
                // As the streaks lie round it: more of them toward the edges.
                let round = side.clamp(-1.0, 1.0).asin();
                let streak = (STREAKS * (round + self.turned_rad / STREAKS) + up * WINDS * TAU)
                    .sin()
                    * (1.0 - side * side);
                // Denser at the walls, which are looked at along.
                let walls = 0.72 + 0.28 * side.abs();
                let edge = ((1.0 - side.abs()) * 4.0).min(1.0);
                let light = 1.0 + 0.22 * side + 0.12 * streak;
                let [red, green, blue, alpha] = self.colored(
                    COLUMN.map(|part| part * light),
                    shows * walls * edge * (1.0 - STREAK_SHARE * (0.5 - 0.5 * streak)),
                );
                let at = middle + right * (side * wide_m);
                (at.to_array(), [red, green, blue, alpha])
            })
        };
        (0..RINGS)
            .map(|index| {
                let mut mesh = MeshData::default();
                for (at, color) in ring(index).chain(ring(index + 1)) {
                    mesh.positions.push(at);
                    mesh.colors.push(color);
                }
                let wide = ACROSS as u32;
                for place in 0..wide - 1 {
                    let (low, high) = (place, place + wide);
                    mesh.indices
                        .extend([low, low + 1, high + 1, low, high + 1, high]);
                }
                let up = (index as f32 + 0.5) / RINGS as f32;
                (self.middle(up).distance(eye), mesh)
            })
            .collect()
    }

    /// The cloud it hangs from and the spray about its foot.
    fn puffs(&self, eye: Vec3) -> Vec<Piece> {
        let mut rng = SeededRng::new(u64::from(self.number) ^ SALT);
        let mut pieces = Vec::with_capacity(SPRAY + CLOUD);
        let top = self.middle(1.0);
        for _ in 0..CLOUD {
            let mut share = || rng.next_f64() as f32;
            let (angle, out, high) = (share() * TAU, share().sqrt(), share());
            let out_m = out * CLOUD_WIDE * self.radius_m;
            // Lowest in the middle.
            let low_m = (1.0 - out) * 0.5 + high * 0.5;
            let at = top
                + Vec3::new(
                    angle.cos() * out_m,
                    (0.6 - low_m) * CLOUD_THICK * self.tall_m,
                    angle.sin() * out_m,
                );
            let shows = 0.6 * (self.share * 3.0).min(1.0) * (1.0 - 0.6 * out);
            let color = self.colored(OVERHEAD, shows);
            let size_m = CLOUD_WIDE * self.radius_m * 0.42;
            pieces.push(puff(at, eye, size_m, color, &mut share));
        }
        for _ in 0..SPRAY {
            let mut share = || rng.next_f64() as f32;
            let (from, aside, off, turns) = (share(), share() * TAU, share(), share());
            let up = (from + self.rises).fract();
            let out_m = self.radius_m * (0.5 + (SPRAY_WIDE - 0.5) * off) * (0.7 + 0.5 * up);
            // Whole turns of the clock, so that it does not jump when the angle starts anew.
            let angle = aside - self.turned_rad * (1.0 + (turns * 1.99).floor());
            let high_m = up * self.radius_m * SPRAY_TALL * (1.1 - 0.6 * off);
            let at = Vec3::new(angle.cos() * out_m, high_m, angle.sin() * out_m);
            let shows = (1.0 - up).powf(0.8) * (up * 8.0).min(1.0) * self.share;
            let size_m = self.radius_m * (0.35 + 0.55 * up);
            let mut piece = puff(
                at,
                eye,
                size_m,
                self.colored(WHITE, 0.55 * shows),
                &mut share,
            );
            for [_, high, _] in &mut piece.1.positions {
                *high = high.max(0.1);
            }
            pieces.push(piece);
        }
        pieces
    }
}

impl WaterspoutLayer {
    /// Where the feet of those to be seen stand, in Earth-centred metres.
    pub(super) fn feet(&self) -> &[DVec3] {
        &self.feet
    }

    fn erase(&mut self, render: &mut dyn RenderPort) {
        for (mesh, instance) in self.drawn.drain(..) {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }

    /// Shows `spouts` as they are `seconds` into play to an eye at `eye`, in Earth-centred
    /// metres, who sees `sees_m` metres far to a horizon of the colour `haze`, linear, with their
    /// feet at the height `foot_m` gives.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        spouts: &[Spout],
        seconds: f64,
        eye: DVec3,
        (haze, sees_m): ([f32; 3], f64),
        foot_m: &dyn Fn(f64, f64) -> f64,
    ) {
        let render = ports.render.as_mut();
        self.erase(render);
        self.feet.clear();
        for spout in spouts {
            let (latitude_rad, longitude_rad) = spout.place_at(seconds);
            let height_m = foot_m(latitude_rad, longitude_rad);
            let foot = Geodetic::new(latitude_rad, longitude_rad, height_m).to_ecef();
            let away_m = foot.distance(eye);
            let seen = ((SEEN_WITHIN_M - away_m) / FADES_OVER_M).min(1.0)
                * (-HAZE * away_m / sees_m.max(1.0)).exp();
            if seen <= 0.0 || spout.share_at(seconds) <= 0.0 {
                continue;
            }
            self.feet.push(foot);
            let frame = LocalFrame::at_ecef(foot);
            let from = frame.to_local(eye).as_vec3();
            let look = Look::of(spout, seconds, seen, haze);
            let mut pieces = look.column(from);
            pieces.extend(look.puffs(from));
            let material = match self.material {
                Some(material) => material,
                None => {
                    let Ok(material) = render.create_material(MaterialDesc {
                        base_color: [1.0; 4],
                        unlit: true,
                        double_sided: true,
                        alpha_blend: true,
                        beyond_fog: true,
                        depth_bias_fraction: BEFORE_CLOUDS,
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
            let at = Transform::from_translation(frame.origin)
                .with_rotation(frame.orientation().as_quat());
            let mut instance = InstanceDesc::new(mesh, material, at);
            instance.casts_shadows = false;
            match render.spawn_instance(instance) {
                Ok(instance) => self.drawn.push((mesh, instance)),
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

    fn spout() -> Spout {
        let at = Geodetic::from_degrees(34.0, -118.52, 0.0);
        Spout {
            number: 2,
            begins: (at.latitude_rad, at.longitude_rad),
            began_s: 1_000.0,
            lasts_s: 300.0,
            goes_m_s: (4.0, 2.0),
            radius_m: 12.0,
            tall_m: 450.0,
            landed_s: None,
        }
    }

    #[test]
    fn it_is_drawn_while_it_is_there_and_near_enough() {
        let mut ports = ClientPorts::null();
        let mut layer = WaterspoutLayer::default();
        let mut count = |degrees: f64, seconds: f64| {
            let eye = Geodetic::from_degrees(34.0, degrees, 6.0).to_ecef();
            layer.update(
                &mut ports,
                &[spout()],
                seconds,
                eye,
                ([0.8; 3], 2e4),
                &|_, _| 0.0,
            );
            let stats = ports.render.stats();
            assert_eq!(stats.meshes, layer.feet().len());
            assert_eq!(stats.instances, stats.meshes);
            stats.meshes
        };
        assert_eq!(count(-118.5, 1_100.0), 1);
        assert_eq!(count(-118.5, 1_000.0), 0);
        assert_eq!(count(-118.5, 1_301.0), 0);
        assert_eq!(count(-118.0, 1_100.0), 0);
    }

    #[test]
    fn it_reaches_from_the_sea_to_its_cloud_and_first_hangs_from_that() {
        let eye = Vec3::new(600.0, 5.0, 100.0);
        // The lowest place of the column that can be made out, and the whole of it.
        let lowest = |seconds: f64| {
            let look = Look::of(&spout(), seconds, 1.0, [0.8; 3]);
            let mesh = as_one(look.column(eye));
            assert_eq!(mesh.validate(), Ok(()));
            assert!(mesh.positions.iter().all(|at| at[1] <= 451.0));
            let shown = mesh.positions.iter().zip(&mesh.colors);
            shown
                .filter(|(_, color)| color[3] > 0.1)
                .map(|(at, _)| at[1])
                .fold(f32::INFINITY, f32::min)
        };
        assert!(lowest(1_100.0) < 20.0);
        assert!(lowest(1_008.0) > 150.0);
        let look = Look::of(&spout(), 1_100.0, 1.0, [0.8; 3]);
        let whole = as_one(look.puffs(eye));
        assert_eq!(whole.validate(), Ok(()));
        assert!(whole.positions.iter().all(|at| at[1] > 0.0));
    }
}
