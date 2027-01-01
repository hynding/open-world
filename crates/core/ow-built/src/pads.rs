//! The places marked for helicopters to land, most of them on roofs.

use crate::fittings::FittingKind;
use crate::mesh::{BuiltMesh, Site, linear};
use crate::tile::BuiltTile;
use std::f64::consts::TAU;

/// The radius of a landing place, in metres.
pub const PAD_RADIUS_M: f64 = 6.5;
/// How high the pad is over what it lies on, and its marks over the pad, in
/// metres.
const LIFTS_M: (f64, f64) = (0.05, 0.02);
/// The inner and outer radius of the ring painted on it, as shares of the
/// pad's.
const RING_SHARE: (f64, f64) = (0.8, 0.9);
/// The letter on it: how wide and high it is and how wide its strokes are, in
/// metres.
const LETTER_M: (f64, f64, f64) = (2.6, 3.6, 0.6);
/// How many sides the round shapes have.
const SIDES: u32 = 28;
const PAD: [u8; 3] = [86, 88, 90];
const PAINT: [u8; 3] = [232, 232, 226];
const RING: [u8; 3] = [214, 176, 52];

/// Adds the landing places in a tile, each with its ring and its letter, which
/// reads from the south.
pub(crate) fn add_pads(mesh: &mut BuiltMesh, tile: &BuiltTile) {
    let pads = tile
        .standing
        .iter()
        .filter(|thing| thing.kind == FittingKind::Helipad);
    for pad in pads {
        let site = Site::at(pad.point, f64::from(pad.base_m));
        let on_pad = LIFTS_M.0 + LIFTS_M.1;
        let rim = |step: u32, radius_m: f64, up_m: f64| {
            let angle = f64::from(step % SIDES) / f64::from(SIDES) * TAU;
            site.world(radius_m * angle.cos(), radius_m * angle.sin(), up_m)
        };
        let middle = site.world(0.0, 0.0, LIFTS_M.0);
        let (inner, outer) = (PAD_RADIUS_M * RING_SHARE.0, PAD_RADIUS_M * RING_SHARE.1);
        for step in 0..SIDES {
            let edge = [step, step + 1].map(|step| rim(step, PAD_RADIUS_M, LIFTS_M.0));
            let foot = [step, step + 1].map(|step| rim(step, PAD_RADIUS_M, 0.0));
            mesh.triangle([middle, edge[0], edge[1]], linear(PAD, 1.0));
            mesh.quad([foot[0], foot[1], edge[1], edge[0]], linear(PAD, 0.8));
            mesh.quad(
                [
                    rim(step, inner, on_pad),
                    rim(step, outer, on_pad),
                    rim(step + 1, outer, on_pad),
                    rim(step + 1, inner, on_pad),
                ],
                linear(RING, 1.0),
            );
        }
        let (wide, high, stroke) = LETTER_M;
        let upright = (wide - stroke) / 2.0;
        for (east, half_wide, half_high) in [
            (-upright, stroke / 2.0, high / 2.0),
            (upright, stroke / 2.0, high / 2.0),
            (0.0, upright - stroke / 2.0, stroke / 2.0),
        ] {
            let corner = |x: f64, y: f64| site.world(east + x * half_wide, y * half_high, on_pad);
            mesh.quad(
                [
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                linear(PAINT, 1.0),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{buildings_mesh, buildings_mesh_as};
    use crate::tile::Standing;
    use crate::tile::tests::sample;
    use ow_geo::Geodetic;
    use ow_math::Vec3;

    #[test]
    fn a_pad_is_drawn_flat_and_facing_up_and_is_nothing_to_run_into() {
        let mut tile = sample();
        let (solid, before) = (buildings_mesh(&tile), buildings_mesh_as(&tile, &|_| 0));
        let point = tile.buildings[0].footprint[0];
        tile.standing = vec![Standing {
            kind: FittingKind::Helipad,
            point,
            base_m: 80.0,
            heading_rad: None,
        }];
        assert_eq!(buildings_mesh(&tile).positions.len(), solid.positions.len());
        assert!(
            crate::fittings(&tile, &[])
                .iter()
                .all(|thing| thing.kind != FittingKind::Helipad)
        );
        let with = buildings_mesh_as(&tile, &|_| 0);
        let up = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 80.0)
            .to_ecef()
            .normalize_or(ow_math::DVec3::Y);
        let mut faces_up = 0;
        for (at, normal) in with.positions[before.positions.len()..]
            .iter()
            .zip(&with.normals[before.positions.len()..])
        {
            let height =
                Geodetic::from_ecef(with.center + Vec3::from_array(*at).as_dvec3()).height_m;
            assert!((79.9..80.2).contains(&height), "{height}");
            let turned = Vec3::from_array(*normal).as_dvec3().dot(up);
            assert!(turned > -0.1, "{turned}");
            faces_up += u32::from(turned > 0.9);
        }
        assert!(faces_up > 100);
    }
}
