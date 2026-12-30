//! What a style puts on the wall of a house round its front door: an arch over the door, dark
//! shutters beside the windows, a strip of wood from the ground to the roof.
//!
//! All of it only shows, and only from near.

use crate::entrance::{Doors, Hung, STEP_M, door_ground_m};
use crate::facade::Front;
use crate::glass::{Walls, overlap};
use crate::mesh::{BuiltMesh, Hole, linear, tone_of, variation};
use crate::paint::Plan;
use crate::solid::half_round;
use crate::style::Style;
use crate::tile::Building;
use ow_math::DVec3;

/// How far the arch over a door and the frame round it stand out from the wall, in metres, and
/// how much wider than the door the frame is on each side.
const ARCH_OUT_M: Plan = (0.05, 0.03);
const ARCH_FRAME_M: f64 = 0.12;
/// How wide a shutter is, how far it is from the glass, how much it goes past that above and
/// below, and how far it stands out, in metres.
const SHUTTER_M: f64 = 0.4;
const FROM_GLASS_M: f64 = 0.17;
const PAST_GLASS_M: f64 = 0.1;
const SHUTTER_OUT_M: f64 = 0.04;
/// How far a strip of wood goes past the door on each side and stands out, in metres, how wide
/// the boards of it are and the gap between two.
const STRIP_ASIDE_M: f64 = 0.55;
const STRIP_OUT_M: f64 = 0.02;
const STRIP_BOARD_M: f64 = 0.21;
const STRIP_GAP_M: f64 = 0.02;
/// The share of houses of today with a strip, and its paints, as sRGB.
const WITH_STRIP: f64 = 0.7;
const STRIPS: [[u8; 3]; 3] = [[156, 106, 68], [120, 82, 56], [84, 86, 88]];

/// Whether a house of today has a strip of wood behind its door as high as its wall.
pub(crate) fn has_strip(building: &Building) -> bool {
    let draw = building
        .footprint
        .first()
        .map_or(0.0, |first| (f64::from(variation(*first)) * 271.0).fract());
    building.style == Style::Contemporary && draw < WITH_STRIP
}

/// Adds what the style of a house puts on the wall of its front door, which is shut. `corners`
/// are its own, counter-clockwise.
pub(crate) fn add_dressing(
    mesh: &mut BuiltMesh,
    hung: &Hung<'_>,
    doors: &Doors,
    (corners, taken): (&[Plan], &[(usize, Hole)]),
) {
    let building = hung.building;
    let Some(look) = building.style.look() else {
        return;
    };
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let draw = f64::from(variation(first));
    let Some(ground_m) = door_ground_m(building, hung.wall, hung.size_m.1) else {
        return;
    };
    if look.arched_door {
        let top_m = ground_m + STEP_M + hung.size_m.1;
        add_door_arch(mesh, hung, top_m, (doors.door_color, look.trim));
    }
    if has_strip(building) {
        let color = STRIPS[(draw * 89.0) as usize % STRIPS.len()];
        add_strip(mesh, hung, color);
    }
    let paints = look.shutters;
    if !paints.is_empty() {
        let color = linear(
            paints[(draw * 53.0) as usize % paints.len()],
            tone_of(first),
        );
        let reversed = crate::mesh::is_reversed(building, hung.site);
        let walls = Walls::of(building, corners, reversed, false);
        if walls.front() == Front::Boards {
            add_shutters(mesh, hung, (&walls, corners, taken), color);
        }
    }
}

/// The half round over a door whose top is so high, and the frame round it.
fn add_door_arch(
    mesh: &mut BuiltMesh,
    hung: &Hung<'_>,
    top_m: f64,
    (door, frame): ([u8; 3], [u8; 3]),
) {
    let half = hung.size_m.0 * 0.5;
    if top_m + half + ARCH_FRAME_M > f64::from(hung.building.height_m) {
        return;
    }
    let (door_out_m, frame_out_m) = ARCH_OUT_M;
    for (radius, out_m, color) in [
        (half + ARCH_FRAME_M, frame_out_m, frame),
        (half, door_out_m, door),
    ] {
        let color = linear(color, 1.0);
        let curve: Vec<Plan> = half_round(hung.middle_m, top_m, radius).collect();
        let corners: Vec<DVec3> = curve
            .iter()
            .map(|place| hung.at(place.0, place.1, out_m))
            .collect();
        mesh.fan(&corners, color);
    }
}

/// Boards from the ground to the top of the wall behind the door.
fn add_strip(mesh: &mut BuiltMesh, hung: &Hung<'_>, color: [u8; 3]) {
    let half = hung.size_m.0 * 0.5 + STRIP_ASIDE_M;
    let (left, right) = (
        (hung.middle_m - half).max(0.0),
        (hung.middle_m + half).min(hung.wall.length_m),
    );
    let count = ((right - left) / STRIP_BOARD_M).round().max(1.0);
    let wide_m = (right - left) / count;
    let high_m = f64::from(hung.building.height_m);
    let dark = linear([46, 38, 32], 1.0);
    hung.panel(mesh, (left, right, 0.0, high_m), STRIP_OUT_M * 0.5, dark);
    for board in 0..count as u32 {
        let start = left + f64::from(board) * wide_m;
        // No two boards are of quite the same wood.
        let tone = 0.88 + 0.24 * (f64::from(board) * 0.618_034).fract();
        let place = (start, start + wide_m - STRIP_GAP_M, 0.0, high_m);
        hung.panel(mesh, place, STRIP_OUT_M, linear(color, tone as f32));
    }
}

/// Shutters beside the windows of the wall of the front door.
fn add_shutters(
    mesh: &mut BuiltMesh,
    hung: &Hung<'_>,
    (walls, corners, taken): (&Walls<'_>, &[Plan], &[(usize, Hole)]),
    color: [f32; 4],
) {
    let Some(wall) = corners.iter().position(|corner| *corner == hung.wall.from) else {
        return;
    };
    for pane in walls.panes().iter().filter(|pane| pane.wall == wall) {
        let (left, right, low, high) = pane.hole;
        let (low, high) = (low - PAST_GLASS_M, high + PAST_GLASS_M);
        let sides = [
            (left - FROM_GLASS_M - SHUTTER_M, left - FROM_GLASS_M),
            (right + FROM_GLASS_M, right + FROM_GLASS_M + SHUTTER_M),
        ];
        let hole = (sides[0].0, sides[1].1, low, high);
        let is_free = hole.0 >= 0.0
            && hole.1 <= hung.wall.length_m
            && !taken
                .iter()
                .any(|(of, door)| *of == wall && overlap(*door, hole));
        if is_free {
            for (start, end) in sides {
                hung.panel(mesh, (start, end, low, high), SHUTTER_OUT_M, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::approach::tests::house;
    use crate::covering::Eaves;
    use crate::mesh::BuiltMesh;
    use crate::tile::{BuiltTile, Purpose, Roof};
    use crate::{Style, add_entrances, buildings_look_as, buildings_mesh};
    use ow_geo::Geodetic;
    use ow_math::DVec3;

    fn styled(style: Style, high_m: f32, roof: Roof) -> BuiltTile {
        let mut tile = house(3);
        tile.roads[0].width_m = 6.24;
        let building = &mut tile.buildings[0];
        building.style = style;
        building.height_m = high_m;
        building.roof = roof;
        building.roof_height_m = 2.0;
        tile
    }

    fn dressed(tile: &BuiltTile) -> BuiltMesh {
        let mut mesh = BuiltMesh::new(tile);
        add_entrances(&mut mesh, tile, &|_| 0);
        assert_eq!(mesh.uvs.len(), mesh.positions.len());
        assert!(mesh.positions.iter().flatten().all(|m| m.is_finite()));
        mesh
    }

    /// How far to the north and the south a mesh goes past the walls of its house, in metres.
    fn past_the_walls_m(tile: &BuiltTile) -> (f64, f64) {
        let mesh = buildings_mesh(tile);
        let north_m = |latitude_deg: f64| latitude_deg * 110_900.0;
        let corners = tile.buildings[0].footprint.iter();
        let walls: Vec<f64> = corners.map(|at| north_m(at.latitude_deg)).collect();
        let places: Vec<f64> = mesh
            .positions
            .iter()
            .map(|at| {
                let at = mesh.center + DVec3::new(at[0].into(), at[1].into(), at[2].into());
                north_m(Geodetic::from_ecef(at).latitude_rad.to_degrees())
            })
            .collect();
        let most = |of: &[f64]| of.iter().copied().fold(f64::MIN, f64::max);
        let least = |of: &[f64]| of.iter().copied().fold(f64::MAX, f64::min);
        (most(&places) - most(&walls), least(&walls) - least(&places))
    }

    #[test]
    fn a_house_in_a_style_has_more_on_its_front_than_a_plain_one() {
        let triangles = |style| dressed(&styled(style, 5.6, Roof::Gabled)).triangle_count();
        let plain = triangles(Style::Plain);
        for style in [Style::Spanish, Style::Traditional] {
            let own = triangles(style);
            assert!(
                own > plain && own < plain + 600,
                "{style:?}: {own}, not {plain}"
            );
        }
    }

    /// Rafters of five faces each once took more memory than all else on a street.
    #[test]
    fn a_house_in_a_style_is_not_much_heavier_than_a_plain_one() {
        let corners = |style| {
            let tile = styled(style, 5.6, Roof::Gabled);
            buildings_look_as(&tile, &|_| 0).positions.len()
        };
        let plain = corners(Style::Plain);
        for style in Style::ALL {
            let own = corners(style);
            assert!(own < plain + 400, "{style:?}: {own}, not {plain}");
        }
    }

    #[test]
    fn eaves_reach_as_far_as_the_style_has_them() {
        for style in Style::ALL {
            let (north_m, south_m) = past_the_walls_m(&styled(style, 5.6, Roof::Hipped));
            let eaves_m = style
                .look()
                .map_or(Eaves::PLAIN.out_m, |look| look.eaves_m.0);
            for reach_m in [north_m, south_m] {
                assert!(
                    (reach_m - eaves_m).abs() < 0.12,
                    "{style:?}: {reach_m} not {eaves_m}"
                );
            }
        }
    }

    #[test]
    fn flats_in_every_style_and_height_are_built_whole() {
        for style in Style::ALL {
            for (high_m, roof) in [(3.2, Roof::Flat), (12.0, Roof::Flat), (9.0, Roof::Gabled)] {
                for purpose in [Purpose::Flats, Purpose::House, Purpose::Other] {
                    let mut tile = styled(style, high_m, roof);
                    tile.buildings[0].purpose = purpose;
                    let mesh = buildings_mesh(&tile);
                    assert_eq!(mesh.uvs.len(), mesh.positions.len());
                    assert!(mesh.triangle_count() > 8, "{style:?} {high_m}");
                    dressed(&tile);
                }
            }
        }
    }
}
