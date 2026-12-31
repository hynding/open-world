//! Holes in the ground that open while the world is running, such as where a road has fallen
//! in. The server and every client cut the same hole out of the same tiles, from the figure
//! of the hole alone.

use crate::surprise_mesh::{sinkhole_outline, sinkhole_solid};
use ow_geo::{GeoRect, Geodetic, MEAN_RADIUS_M, TileId};
use ow_math::{DVec3, Transform, Vec3};
use ow_terrain::{Cut, cut_out};

/// How far over and under the plane of an opening what it is cut out of may lie, in metres:
/// more is another road over it or a tunnel under it.
const LEVEL_WITHIN_M: f32 = 2.5;

/// A hole in the ground.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Opening {
    /// Where its middle is on the ground, and how the ground lies there.
    at: Transform,
    size: Vec3,
    /// Its edge in metres right and ahead of the middle.
    edge: Vec<(f64, f64)>,
    /// What there is to stand on in it.
    solid: (Vec<[f32; 3]>, Vec<u32>),
}

impl Opening {
    /// The opening of a hole with its middle at a place, so wide and deep in metres.
    pub(crate) fn new(at: Transform, size: Vec3) -> Self {
        Self {
            at,
            size,
            edge: sinkhole_outline(size.x),
            solid: sinkhole_solid(size),
        }
    }

    /// Where its middle is, in Earth-centred metres.
    pub(crate) fn middle(&self) -> DVec3 {
        self.at.translation
    }

    /// What there is to stand on in it, about its middle, in the world's axes.
    pub(crate) fn solid(&self) -> (Vec<[f32; 3]>, Vec<u32>) {
        let turned = |at: &[f32; 3]| self.at.rotation.rotate(Vec3::from_array(*at)).to_array();
        (
            self.solid.0.iter().map(turned).collect(),
            self.solid.1.clone(),
        )
    }

    /// A place in Earth-centred metres in its own axes.
    fn local(&self, at: DVec3) -> Vec3 {
        let off = (at - self.at.translation).as_vec3();
        self.at.rotation.inverse().rotate(off)
    }

    /// How deep its floor is under the ground at a place, in metres, or `None` beside it.
    pub(crate) fn deep_m(&self, at: Geodetic) -> Option<f64> {
        let middle = Geodetic::from_ecef(self.at.translation);
        let level = Geodetic {
            height_m: middle.height_m,
            ..at
        };
        let local = self.local(level.to_ecef());
        if local.x.hypot(local.z) > self.size.x {
            return None;
        }
        deep_in(&self.solid, (local.x, local.z)).map(f64::from)
    }

    /// Whether any of it is in a tile, with a little to spare.
    pub(crate) fn is_in(&self, tile: TileId) -> bool {
        self.is_near(&tile.bounds())
    }

    fn is_near(&self, area: &GeoRect) -> bool {
        let middle = Geodetic::from_ecef(self.at.translation);
        let reach = f64::from(self.size.x) / MEAN_RADIUS_M;
        let aside = reach / middle.latitude_rad.cos().max(0.01);
        middle.latitude_rad > area.south_rad - reach
            && middle.latitude_rad < area.north_rad + reach
            && middle.longitude_rad > area.west_rad - aside
            && middle.longitude_rad < area.east_rad + aside
    }

    /// Whether all of it is in a tile.
    pub(crate) fn is_all_in(&self, tile: TileId) -> bool {
        let bounds = tile.bounds();
        self.edge.iter().all(|(right, ahead)| {
            let at = Vec3::new(*right as f32, 0.0, -*ahead as f32) * 1.2;
            let at = self.at.translation + self.at.rotation.rotate(at).as_dvec3();
            let at = Geodetic::from_ecef(at);
            bounds.contains(at.latitude_rad, at.longitude_rad)
        })
    }

    /// What is left of a mesh about `center`, in Earth-centred metres, once this is cut out of
    /// it. `None` when none of it is in the way.
    pub(crate) fn cut(
        &self,
        center: DVec3,
        positions: &[[f32; 3]],
        indices: &[u32],
    ) -> Option<Cut> {
        let own: Vec<Vec3> = positions
            .iter()
            .map(|at| self.local(center + Vec3::from_array(*at).as_dvec3()))
            .collect();
        let places: Vec<(f64, f64)> = own
            .iter()
            .map(|at| (f64::from(at.x), -f64::from(at.z)))
            .collect();
        // A deck over it and a tunnel under it are left alone: what lies wholly over or under
        // the plane it opens in.
        let is_past = |triangle: &[u32; 3]| {
            let up = triangle.map(|index| own.get(index as usize).map_or(0.0, |at| at.y));
            up.iter().all(|up| *up > LEVEL_WITHIN_M) || up.iter().all(|up| *up < -LEVEL_WITHIN_M)
        };
        let (kept, looked): (Vec<&[u32; 3]>, Vec<&[u32; 3]>) = indices
            .as_chunks::<3>()
            .0
            .iter()
            .partition(|triangle| is_past(triangle));
        let looked: Vec<u32> = looked.into_iter().flatten().copied().collect();
        let mut cut = cut_out(&places, &looked, &self.edge)?;
        cut.indices.extend(kept.into_iter().flatten());
        Some(cut)
    }
}

/// The values of a mesh by corner that a hole can be cut out of.
pub(crate) struct Skin<'a> {
    /// The place the corners are measured from, in Earth-centred metres.
    pub(crate) center: DVec3,
    pub(crate) positions: &'a mut Vec<[f32; 3]>,
    pub(crate) normals: &'a mut Vec<[f32; 3]>,
    pub(crate) colors: &'a mut Vec<[f32; 4]>,
    pub(crate) uvs: &'a mut Vec<[f32; 2]>,
    pub(crate) indices: &'a mut Vec<u32>,
}

/// Cuts every one of some openings out of a mesh.
pub(crate) fn open_in(openings: &[Opening], skin: Skin<'_>) {
    for opening in openings {
        let Some(cut) = opening.cut(skin.center, skin.positions, skin.indices) else {
            continue;
        };
        let added = mixed(&cut, skin.positions);
        let normals = mixed(&cut, skin.normals);
        if !skin.normals.is_empty() {
            skin.normals.extend(normals);
        }
        let colors = mixed(&cut, skin.colors);
        if !skin.colors.is_empty() {
            skin.colors.extend(colors);
        }
        let uvs = mixed(&cut, skin.uvs);
        if !skin.uvs.is_empty() {
            skin.uvs.extend(uvs);
        }
        skin.positions.extend(added);
        *skin.indices = cut.indices;
    }
}

/// How deep the floor of a hole is at a place right and back of its middle.
fn deep_in((positions, indices): &(Vec<[f32; 3]>, Vec<u32>), (x, z): (f32, f32)) -> Option<f32> {
    let at = |index: u32| positions.get(index as usize).copied().unwrap_or_default();
    let mut deepest: Option<f32> = None;
    for triangle in indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(at);
        let side = |from: [f32; 3], to: [f32; 3]| {
            (to[0] - from[0]) * (z - from[2]) - (to[2] - from[2]) * (x - from[0])
        };
        let (of_c, of_a, of_b) = (side(a, b), side(b, c), side(c, a));
        let whole = of_a + of_b + of_c;
        let is_within = (of_a <= 0.0 && of_b <= 0.0 && of_c <= 0.0)
            || (of_a >= 0.0 && of_b >= 0.0 && of_c >= 0.0);
        if !is_within || whole.abs() < 1e-6 {
            continue;
        }
        let up = (a[1] * of_a + b[1] * of_b + c[1] * of_c) / whole;
        deepest = Some(deepest.map_or(-up, |deep: f32| deep.max(-up)));
    }
    deepest
}

/// The values of the vertices that a cut adds, mixed from those there were.
pub(crate) fn mixed<const N: usize>(cut: &Cut, all: &[[f32; N]]) -> Vec<[f32; N]> {
    cut.added
        .iter()
        .map(|(triangle, shares)| {
            let mut sum = [0.0; N];
            for (index, share) in triangle.iter().zip(shares) {
                let from = all.get(*index as usize).copied().unwrap_or([0.0; N]);
                for (part, of) in sum.iter_mut().zip(from) {
                    *part += of * share;
                }
            }
            sum
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::LocalFrame;

    /// Level ground 60 m across in squares of 5 m, about a place 20 m from the middle.
    fn ground(frame: &LocalFrame) -> (DVec3, Vec<[f32; 3]>, Vec<u32>) {
        let center = frame.to_world(DVec3::new(20.0, 0.0, 0.0));
        let mut positions = Vec::new();
        for row in 0..13_u8 {
            for column in 0..13_u8 {
                let at = DVec3::new(
                    f64::from(column) * 5.0 - 30.0,
                    0.0,
                    f64::from(row) * 5.0 - 30.0,
                );
                positions.push((frame.to_world(at) - center).as_vec3().to_array());
            }
        }
        let mut indices = Vec::new();
        for square in (0..12_u32).flat_map(|row| (0..12).map(move |column| row * 13 + column)) {
            let (a, b, c, d) = (square, square + 1, square + 13, square + 14);
            indices.extend([a, c, b, b, c, d]);
        }
        (center, positions, indices)
    }

    #[test]
    fn the_ground_is_open_where_the_hole_is_and_nowhere_else() {
        let place = Geodetic::from_degrees(34.02, -118.49, 25.0);
        let frame = LocalFrame::at(place);
        let at =
            Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
        let hole = Opening::new(at, Vec3::new(6.0, 2.6, 6.0));
        let (center, mut positions, indices) = ground(&frame);
        let cut = hole.cut(center, &positions, &indices).unwrap();
        let added = mixed(&cut, &positions);
        positions.extend(added);
        let lies = |east: f64, north: f64| {
            let spot = Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)));
            let shifted: Vec<[f32; 3]> = positions
                .iter()
                .map(|at| {
                    let at = center + Vec3::from_array(*at).as_dvec3();
                    hole.local(at).to_array()
                })
                .collect();
            let is_there = deep_in(
                &(shifted, cut.indices.clone()),
                (east as f32, -north as f32),
            )
            .is_some();
            (is_there, hole.deep_m(spot))
        };
        let (is_there, deep_m) = lies(0.3, 0.2);
        assert!(!is_there && deep_m.is_some_and(|m| m > 1.0), "{deep_m:?}");
        for (east, north) in [(4.5, 0.0), (-4.0, 3.0), (20.0, -20.0)] {
            assert_eq!(lies(east, north), (true, None), "at {east}, {north}");
        }
        // Nothing of a deck 6 m over it is cut.
        let over: Vec<[f32; 3]> = positions
            .iter()
            .map(|at| (Vec3::from_array(*at) + frame.up.as_vec3() * 6.0).to_array())
            .collect();
        assert_eq!(hole.cut(center, &over, &indices), None);
        assert!(hole.is_in(TileId::containing(
            15,
            place.latitude_rad,
            place.longitude_rad
        )));
    }
}
