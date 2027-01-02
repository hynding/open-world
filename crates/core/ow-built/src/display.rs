//! What stands in the windows of shops, for whoever is near enough to see it.
//!
//! The map only says what kind of shop there is, so the goods are ours, the same for
//! everybody who holds the same tile. They stand on a sill before the pane, in a frame
//! that comes out from the wall as far as they do, and only show: nobody runs into them.

use crate::mesh::{BuiltMesh, linear};
use crate::paint::PAINT_FROM_LEVEL;
use crate::ruin::clear_ruins;
use crate::shopfront::{FRAME_COLOR, FRAME_M, Front, HEIGHT_M, OUT_M, each_front, is_broken};
use crate::tile::{BuiltTile, Place};
use crate::wares::{Counter, Wares};
use ow_math::SeededRng;

/// What the windows of a shop show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goods {
    /// Shirts and trousers on stands.
    Clothes,
    /// Boxes, books and bottles on shelves.
    Shelves,
    /// Bread and cakes on a counter, under lamps.
    Food,
    /// Crates of fruit, one step above the other.
    Fruit,
    /// Boards that lean side by side, and balls.
    Boards,
}

/// How far the frame of a window comes out from the wall, and how thick its boards are, in
/// metres.
pub(crate) const FRAME_OUT_M: f64 = 0.24;
const BOARD_M: f64 = 0.05;
/// How far out goods begin and end, in metres: before the pane and behind the front of the
/// frame.
const GOODS_OUT_M: (f64, f64) = (OUT_M.1 + 0.01, FRAME_OUT_M - 0.03);
/// How wide one stand with clothes, one lamp and one crate has room, in metres.
const STAND_M: f64 = 0.62;
const LAMP_M: f64 = 0.8;
const CRATE_M: f64 = 0.44;
/// How thick a shelf is and how high the room over each is, in metres.
pub(crate) const SHELF_M: f64 = 0.025;
const SHELF_ROOM_M: f64 = 0.42;

/// Colours of cloth and packing, of bread and cake, of fruit, and of wood and stands, as sRGB.
pub(crate) const CLOTH: [[u8; 3]; 9] = [
    [196, 58, 52],
    [232, 226, 212],
    [44, 78, 122],
    [226, 176, 62],
    [62, 118, 92],
    [214, 122, 142],
    [48, 48, 54],
    [122, 168, 196],
    [150, 96, 62],
];
pub(crate) const BREAD: [[u8; 3]; 5] = [
    [196, 142, 82],
    [168, 108, 56],
    [236, 214, 180],
    [112, 66, 42],
    [222, 150, 158],
];
pub(crate) const FRUIT: [[u8; 3]; 6] = [
    [226, 128, 36],
    [196, 44, 38],
    [122, 168, 56],
    [236, 204, 70],
    [92, 52, 104],
    [74, 122, 50],
];
pub(crate) const WOOD: [u8; 3] = [146, 108, 70];
const STAND: [u8; 3] = [206, 202, 194];
const LAMP: [u8; 3] = [30, 30, 32];

/// A box before a wall: from left to right, from low to high, and from the wall outwards, in
/// metres.
#[derive(Clone, Copy)]
pub(crate) struct Block {
    pub(crate) across: (f64, f64),
    pub(crate) up: (f64, f64),
    pub(crate) out: (f64, f64),
}

impl Block {
    /// Adds the box without its back, narrowed at the top to `narrows` of its width.
    pub(crate) fn add(
        self,
        mesh: &mut BuiltMesh,
        front: &Front<'_>,
        narrows: f64,
        color: [f32; 4],
    ) {
        let ((left, right), (low, high), (near, far)) = (self.across, self.up, self.out);
        let middle = f64::midpoint(left, right);
        let (from, to) = (
            middle + (left - middle) * narrows,
            middle + (right - middle) * narrows,
        );
        let at = |across: f64, up: f64, out: f64| front.at(across, up, out);
        let faces = [
            [
                at(left, low, far),
                at(right, low, far),
                at(to, high, far),
                at(from, high, far),
            ],
            [
                at(left, low, near),
                at(left, low, far),
                at(from, high, far),
                at(from, high, near),
            ],
            [
                at(right, low, far),
                at(right, low, near),
                at(to, high, near),
                at(to, high, far),
            ],
            [
                at(from, high, far),
                at(to, high, far),
                at(to, high, near),
                at(from, high, near),
            ],
            [
                at(left, low, near),
                at(right, low, near),
                at(right, low, far),
                at(left, low, far),
            ],
        ];
        for face in faces {
            mesh.quad(face, color);
        }
    }
}

/// What a place sells, and whether somebody is near enough to tell one thing from another.
pub type Sells<'a> = &'a dyn Fn(&Place) -> (Wares, bool);

/// Adds what the windows of the shops in a tile show, and the frames it stands in: models of
/// what is sold to whoever is near, and boxes of the same colours to the rest. Broken windows
/// show nothing.
pub fn add_displays(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    sells: Sells<'_>,
) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    let from_index = mesh.indices.len();
    each_front(tile, lost_walls, |building, site, places, fronts| {
        let lost = lost_walls(building);
        for (index, layout) in fronts {
            let Some(place) = places.get(*index).filter(|it| it.letting.stage.trades()) else {
                continue;
            };
            let front = layout.front(site);
            for (side, window) in layout.windows.into_iter().enumerate() {
                let Some(across) = window.filter(|_| *index != 0 || !is_broken(lost, side)) else {
                    continue;
                };
                let mut rng = SeededRng::new(u64::from(place.seed) * 2 + side as u64);
                add_frame(mesh, &front, across);
                let inside = (across.0 + FRAME_M, across.1 - FRAME_M);
                let (wares, is_near) = sells(place);
                if is_near {
                    let counter = Counter {
                        wall: &front,
                        across: inside,
                    };
                    counter.add_window(mesh, wares, &mut rng);
                } else {
                    add_goods(mesh, &front, inside, wares.from_afar(), &mut rng);
                }
            }
        }
    });
    mesh.bare_from_here();
    clear_ruins(mesh, from_index, tile, lost_walls);
}

/// Adds the four boards of a window's frame.
pub(crate) fn add_frame(mesh: &mut BuiltMesh, front: &Front<'_>, (left, right): (f64, f64)) {
    let (low, high) = HEIGHT_M;
    let out = (0.0, FRAME_OUT_M);
    let boards = [
        ((left - BOARD_M, right + BOARD_M), (low - BOARD_M, low)),
        ((left - BOARD_M, right + BOARD_M), (high, high + BOARD_M)),
        ((left - BOARD_M, left), (low, high)),
        ((right, right + BOARD_M), (low, high)),
    ];
    for (across, up) in boards {
        Block { across, up, out }.add(mesh, front, 1.0, linear(FRAME_COLOR, 1.0));
    }
}

/// One of some colours.
fn one_of(colors: &[[u8; 3]], rng: &mut SeededRng) -> [f32; 4] {
    let color = colors.get(rng.index(colors.len().max(1)));
    linear(color.copied().unwrap_or(STAND), 1.0)
}

/// The middles of as many places `each_m` wide as fit side by side.
pub(crate) fn side_by_side(
    (left, right): (f64, f64),
    each_m: f64,
) -> impl Iterator<Item = (f64, f64)> {
    let count = ((right - left) / each_m).floor().max(1.0);
    let room = (right - left) / count;
    (0..count as u32).map(move |at| (left + room * (f64::from(at) + 0.5), room.min(each_m)))
}

pub(crate) fn add_goods(
    mesh: &mut BuiltMesh,
    front: &Front<'_>,
    window: (f64, f64),
    goods: Goods,
    rng: &mut SeededRng,
) {
    let (low, high) = HEIGHT_M;
    let (near, far) = GOODS_OUT_M;
    let mut block = |middle: f64, wide: f64, up: (f64, f64), out: (f64, f64), narrows, color| {
        let across = (middle - wide * 0.5, middle + wide * 0.5);
        Block { across, up, out }.add(mesh, front, narrows, color);
    };
    let out = (near, far);
    match goods {
        Goods::Clothes => {
            let thin = (near + 0.05, near + 0.08);
            for (middle, _) in side_by_side(window, STAND_M) {
                let foot = low + 0.18 + 0.2 * rng.next_f64();
                let (stand, shirt) = (linear(STAND, 1.0), one_of(&CLOTH, rng));
                block(middle, 0.34, (low, foot - 0.12), out, 1.0, stand);
                block(middle, 0.03, (foot - 0.12, foot + 0.4), thin, 1.0, stand);
                if rng.next_f64() < 0.5 {
                    let legs = one_of(&CLOTH, rng);
                    for side in [-0.085, 0.085] {
                        let up = (foot - 0.08, foot + 0.46);
                        block(middle + side, 0.15, up, out, 1.1, legs);
                    }
                } else {
                    block(middle, 0.46, (foot, foot + 0.46), out, 0.6, shirt);
                }
                // A waist, the chest, sleeves and the neck.
                block(middle, 0.29, (foot + 0.44, foot + 0.7), out, 1.25, shirt);
                block(middle, 0.363, (foot + 0.7, foot + 0.95), out, 0.75, shirt);
                for side in [-0.2, 0.2] {
                    let up = (foot + 0.66, foot + 0.91);
                    block(middle + side, 0.1, up, out, 0.7, shirt);
                }
                block(middle, 0.09, (foot + 0.95, foot + 1.02), thin, 1.0, stand);
            }
        }
        Goods::Shelves => {
            let mut shelf = low;
            while shelf + SHELF_ROOM_M <= high {
                let middle = f64::midpoint(window.0, window.1);
                let wide = window.1 - window.0;
                let wood = linear(WOOD, 1.0);
                block(middle, wide, (shelf, shelf + SHELF_M), out, 1.0, wood);
                let mut from = window.0 + 0.04;
                loop {
                    let wide = 0.07 + 0.2 * rng.next_f64();
                    if from + wide > window.1 - 0.04 {
                        break;
                    }
                    let tall = 0.12 + 0.2 * rng.next_f64();
                    // Bottles have necks; the rest are boxes.
                    let narrows = if wide < 0.12 { 0.45 } else { 1.0 };
                    let foot = shelf + SHELF_M;
                    let color = one_of(&CLOTH, rng);
                    block(
                        from + wide * 0.5,
                        wide,
                        (foot, foot + tall),
                        out,
                        narrows,
                        color,
                    );
                    from += wide + 0.02 + 0.06 * rng.next_f64();
                }
                shelf += SHELF_ROOM_M;
            }
        }
        Goods::Food => {
            for (step, back) in [(0.3, 0.0), (0.55, 0.06)] {
                let middle = f64::midpoint(window.0, window.1);
                let deep = (near, far - back);
                let wood = linear(WOOD, 1.0);
                block(
                    middle,
                    window.1 - window.0,
                    (low, low + step),
                    deep,
                    1.0,
                    wood,
                );
                for (middle, room) in side_by_side(window, 0.24) {
                    let tall = 0.05 + 0.1 * rng.next_f64();
                    let up = (low + step, low + step + tall);
                    block(middle, room * 0.75, up, deep, 0.75, one_of(&BREAD, rng));
                }
            }
            for (middle, _) in side_by_side(window, LAMP_M) {
                let thin = (near + 0.05, near + 0.06);
                let (lamp, hangs) = (linear(LAMP, 1.0), high - 0.45);
                block(middle, 0.012, (hangs, high), thin, 1.0, lamp);
                block(middle, 0.26, (hangs - 0.12, hangs), out, 0.3, lamp);
            }
        }
        Goods::Fruit => {
            for (step, back) in [(0.0, 0.0), (0.32, 0.04), (0.64, 0.08)] {
                for (middle, room) in side_by_side(window, CRATE_M) {
                    let (foot, wide) = (low + step, room * 0.92);
                    let deep = (near, far - back);
                    let wood = linear(WOOD, 1.0);
                    block(middle, wide, (foot, foot + 0.16), deep, 1.0, wood);
                    let color = one_of(&FRUIT, rng);
                    for (middle, room) in
                        side_by_side((middle - wide * 0.46, middle + wide * 0.46), 0.1)
                    {
                        let top = foot + 0.21 + 0.03 * rng.next_f64();
                        block(middle, room * 0.95, (foot + 0.16, top), deep, 0.55, color);
                    }
                }
            }
        }
        Goods::Boards => {
            for (middle, _) in side_by_side(window, 0.5) {
                let color = one_of(&CLOTH, rng);
                if rng.next_f64() < 0.3 {
                    // A ball on a stand.
                    let stand = linear(STAND, 1.0);
                    block(middle, 0.3, (low, low + 0.3), out, 0.8, stand);
                    block(middle, 0.16, (low + 0.3, low + 0.4), out, 1.5, color);
                    block(middle, 0.24, (low + 0.4, low + 0.52), out, 0.6, color);
                    continue;
                }
                let tall = 1.25 + 0.35 * rng.next_f64();
                let (widest, stripe) = (low + tall * 0.4, one_of(&CLOTH, rng));
                block(middle, 0.24, (low, widest), (near, near + 0.06), 1.6, color);
                let up = (widest, low + tall);
                block(middle, 0.384, up, (near, near + 0.06), 0.35, color);
                let up = (low + 0.05, low + tall * 0.9);
                block(middle, 0.04, up, (near, near + 0.065), 1.0, stripe);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use crate::wares::MOST_TRIANGLES;
    use ow_math::Vec3;

    fn shown((wares, is_near): (Wares, bool), lost: u64) -> BuiltMesh {
        let mut tile = sample();
        tile.id.level = PAINT_FROM_LEVEL;
        let mut mesh = BuiltMesh::new(&tile);
        add_displays(&mut mesh, &tile, &|_| lost, &|_| (wares, is_near));
        assert_eq!(mesh.uvs.len(), mesh.positions.len());
        mesh
    }

    #[test]
    fn every_kind_of_goods_stands_in_its_frame() {
        let looks = Wares::ALL.map(|wares| [(wares, false), (wares, true)]);
        for goods in looks.into_iter().flatten() {
            let mesh = shown(goods, 0);
            // Two frames of four boards with five faces, and something in them; and no more
            // than a street of shops has room for.
            let count = mesh.triangle_count();
            let most = if goods.1 {
                2 * MOST_TRIANGLES.0 + 400
            } else {
                1800
            };
            assert!(
                (2 * 4 * 5 * 2 + 60..most).contains(&count),
                "{goods:?} {count}"
            );
            let again = shown(goods, 0);
            assert_eq!(mesh.positions, again.positions);
            let at = |i: u32| Vec3::from_array(mesh.positions[i as usize]).as_dvec3();
            for face in mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = face.map(at);
                let is_flat = (b - a).cross(c - a).length() > 0.0;
                assert!(goods.1 || is_flat, "{goods:?}");
            }
        }
    }

    #[test]
    fn a_broken_window_shows_nothing_and_neither_does_a_tile_far_off() {
        use crate::mesh::SHOP_GLASS;
        let whole = shown((Wares::General, false), 0).triangle_count();
        let one = shown((Wares::General, false), 1 << SHOP_GLASS).triangle_count();
        assert!(one > 0 && one < whole, "{one} of {whole}");
        assert_eq!(
            shown((Wares::General, false), 3 << SHOP_GLASS).triangle_count(),
            0
        );
        let mut far = sample();
        far.id.level = PAINT_FROM_LEVEL - 1;
        let mut mesh = BuiltMesh::new(&far);
        add_displays(&mut mesh, &far, &|_| 0, &|_| (Wares::Bakery, true));
        assert_eq!(mesh.triangle_count(), 0);
    }
}
