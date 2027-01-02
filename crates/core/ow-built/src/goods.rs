//! Goods in shops that can be taken, and the furniture of halls that can be knocked over: what
//! number each has, and what is left of it.
//!
//! None of it is stored in a tile. It follows from the building, and only what has become of it is
//! kept: a record for each stand of a shop and each piece of furniture that somebody has touched,
//! among those of a tile's street things. Whoever draws a room or makes it solid asks for those
//! records as for the lost walls of a building, by [`stand_number`] and [`furniture_number`].

use crate::mesh::Site;
use crate::put_down::Put;
use crate::ruin::FALLEN;
use crate::stock::{Stocking, in_shop};
use crate::tile::BuiltTile;
use crate::wares::{Stood, Wares};
use ow_math::{DVec3, Vec3};
use ow_props::{Prop, Solid};
use std::collections::BTreeMap;

/// Where the numbers of stands begin, and where those of furniture do.
const STANDS_FROM: u32 = 1 << 28;
const FURNITURE_FROM: u32 = 1 << 29;
const FURNITURE_TO: u32 = 1 << 30;
/// How many stands of one building have numbers, and how many pieces of furniture.
pub const MOST_STANDS: u32 = 16;
pub const MOST_FURNITURE: u32 = 256;
/// A stand has two records, each for this many goods.
const GOODS_IN_A_RECORD: u32 = 32;
/// The most goods of one stand that can be taken.
pub const MOST_GOODS: u32 = 2 * GOODS_IN_A_RECORD;
/// How many goods come off a model that shows many: a table of jeans, a rack of shoes.
pub(crate) const FROM_A_DISPLAY: u32 = 16;

/// Something in a room that has a record of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RoomThing {
    /// Some of the goods of a stand of a shop.
    Stand {
        /// The stand, as [`ShopStand::stand`].
        stand: u32,
        /// The first of the goods the record is about.
        first: u32,
    },
    /// A piece of the furniture of a hall, as [`crate::Furniture::index`].
    Furniture(u32),
}

/// The number of the first record of a stand in the shop of a building. The next number is that
/// of its second.
pub fn stand_number(building: u32, stand: u32) -> Option<u32> {
    let number = building.checked_mul(MOST_STANDS * 2)?;
    let number = number.checked_add(STANDS_FROM + stand * 2)?;
    (stand < MOST_STANDS && number < FURNITURE_FROM).then_some(number)
}

/// The number of a good's record, and the section of it that says it is gone.
pub fn good_number(building: u32, stand: u32, good: u32) -> Option<(u32, u32)> {
    let first = stand_number(building, stand).filter(|_| good < MOST_GOODS)?;
    Some((first + good / GOODS_IN_A_RECORD, good % GOODS_IN_A_RECORD))
}

/// The number of a piece of furniture in a hall.
pub fn furniture_number(building: u32, index: u32) -> Option<u32> {
    let number = building.checked_mul(MOST_FURNITURE)?;
    let number = number.checked_add(FURNITURE_FROM + index)?;
    (index < MOST_FURNITURE && number < FURNITURE_TO).then_some(number)
}

/// The building a number belongs to, and what it is the number of there, if it is that of
/// something in a room.
pub fn room_thing(number: u32) -> Option<(u32, RoomThing)> {
    match number {
        STANDS_FROM..FURNITURE_FROM => {
            let (all, each) = (number - STANDS_FROM, MOST_STANDS * 2);
            let stand = RoomThing::Stand {
                stand: all % each / 2,
                first: all % 2 * GOODS_IN_A_RECORD,
            };
            Some((all / each, stand))
        }
        FURNITURE_FROM..FURNITURE_TO => {
            let all = number - FURNITURE_FROM;
            let index = RoomThing::Furniture(all % MOST_FURNITURE);
            Some((all / MOST_FURNITURE, index))
        }
        _ => None,
    }
}

/// What is left of a stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Left {
    gone: u64,
    /// Whether it has been knocked over.
    pub(crate) is_down: bool,
}

impl Left {
    /// What the records say about a stand.
    pub(crate) fn of(lost: &dyn Fn(u32) -> u64, building: u32, stand: u32) -> Self {
        let Some(number) = stand_number(building, stand) else {
            return Self::default();
        };
        let (first, second) = (lost(number), lost(number + 1));
        let goods = (1 << GOODS_IN_A_RECORD) - 1;
        Self {
            gone: first & goods | (second & goods) << GOODS_IN_A_RECORD,
            is_down: first >> FALLEN & 1 == 1,
        }
    }

    /// Whether a good is gone.
    pub(crate) fn has_lost(self, good: u32) -> bool {
        good < MOST_GOODS && self.gone >> good & 1 == 1
    }

    /// Which are gone of those that come off the display whose first is `good`, one bit each.
    pub(crate) fn off_display(self, good: u32) -> u32 {
        let gone = self.gone.checked_shr(good).unwrap_or(0);
        gone as u32 & ((1 << FROM_A_DISPLAY) - 1)
    }
}

/// Which pieces of the furniture of a hall are gone, one bit each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Gone([u64; (MOST_FURNITURE / u64::BITS) as usize]);

impl Gone {
    /// What the records say about the furniture of a building.
    pub(crate) fn of(lost: &dyn Fn(u32) -> u64, building: u32) -> Self {
        let is_gone = |index: u32| {
            let number = furniture_number(building, index);
            number.is_some_and(|number| lost(number) >> FALLEN & 1 == 1)
        };
        let mut bits = [0; 4];
        for (word, from) in bits.iter_mut().zip((0..).step_by(u64::BITS as usize)) {
            for bit in 0..u64::BITS {
                *word |= u64::from(is_gone(from + bit)) << bit;
            }
        }
        Self(bits)
    }

    /// Whether the piece with a number is gone.
    pub(crate) fn has(&self, index: u32) -> bool {
        let word = self.0.get((index / u64::BITS) as usize);
        word.is_some_and(|word| word >> (index % u64::BITS) & 1 == 1)
    }
}

/// What can be taken off a model that shows many things: each of these in turn.
pub fn comes_off(display: Prop) -> &'static [Prop] {
    match display {
        Prop::TableOfJeans => &[Prop::Jeans],
        Prop::TableOfSweaters => &[Prop::FoldedShirts],
        Prop::RingOfDresses => &[Prop::Dress, Prop::Skirt],
        Prop::ThreeOnAStep => &[Prop::Coat, Prop::Dress, Prop::Hoodie],
        Prop::HatsOnATree => &[Prop::Cap, Prop::CowboyHat, Prop::SunHat],
        Prop::ShoesOnSteps => &[Prop::HighHeels, Prop::Trainers, Prop::Boots, Prop::Sandals],
        Prop::BagsOnBlocks | Prop::HandbagShelves => &[Prop::Handbag],
        Prop::JewelleryIsland => &[Prop::Necklace, Prop::Sunglasses],
        Prop::JewelleryCase => &[Prop::Necklace],
        Prop::BinsOfSocks => &[Prop::Socks],
        Prop::IslandOfFruit => &[
            Prop::Pear,
            Prop::Bananas,
            Prop::Pineapple,
            Prop::Strawberries,
        ],
        Prop::IslandOfVegetables => &[Prop::Peppers, Prop::Broccoli, Prop::Lettuce, Prop::Avocados],
        Prop::AisleOfCrisps => &[Prop::Crisps],
        Prop::AisleOfTins => &[Prop::SoupTin, Prop::FishTin],
        Prop::AisleOfCereal => &[Prop::CerealBox],
        Prop::DrinksOnAPallet => &[Prop::SixPack, Prop::SodaCan],
        Prop::IslandOfCheese => &[Prop::Cheese],
        Prop::IslandFreezer => &[Prop::BagOfFrozenPeas, Prop::IceCreamTub],
        Prop::WineInOpenCrates | Prop::WineWall | Prop::BackBar => &[Prop::WineBottle],
        Prop::TableOfWarmBread | Prop::BreadShelves => &[Prop::Loaf, Prop::Baguettes],
        Prop::HairAndSkinCare => &[Prop::Shampoo, Prop::SoapBottle],
        Prop::CageOfBalls => &[Prop::Basketball, Prop::SoccerBall, Prop::GridironBall],
        Prop::RacketIsland => &[Prop::TennisRacket],
        Prop::WeightsOnAStand => &[Prop::Dumbbells, Prop::Kettlebell],
        Prop::SurfIsland => &[Prop::SwimFins, Prop::SnorkelSetInABox],
        Prop::TrainersOnAnIsland | Prop::TrainersWall => &[Prop::Trainers],
        Prop::MatsAndRollers => &[Prop::YogaMat],
        Prop::PyramidOfPaint => &[Prop::PaintTin],
        Prop::AisleOfScrews => &[Prop::NailDrawers, Prop::Screwdrivers],
        Prop::PowerToolsOnShow => &[Prop::PowerDrill, Prop::CircularSaw, Prop::Sander],
        Prop::ToolsForTheGarden | Prop::WallOfGardenTools => {
            &[Prop::GardenShovel, Prop::GardenRake]
        }
        Prop::AisleOfLamps => &[Prop::TableLamp, Prop::DeskLamp],
        Prop::SeedsAndPots => &[Prop::FlowerPots, Prop::Seedlings],
        Prop::IslandOfToys => &[
            Prop::TeddyBear,
            Prop::ToyCar,
            Prop::ToyRobot,
            Prop::KitOfBricks,
        ],
        Prop::TableOfNewBooks | Prop::MagazineRack => &[Prop::Book],
        Prop::PhonesToTry => &[Prop::MobilePhone, Prop::Tablet],
        Prop::CandlesAndScents => &[Prop::ScentedCandles, Prop::Perfume],
        Prop::PotsAndPansIsland => &[Prop::CookingPot, Prop::FryingPan],
        Prop::AisleOfPaper => &[Prop::BoxOfCrayons, Prop::StackOfPostcards],
        Prop::SouvenirsOnAnIsland => &[Prop::Mug, Prop::StackOfPostcards, Prop::Cap],
        Prop::PlantsOnATable => &[Prop::Cactus, Prop::Bonsai],
        Prop::CardWall | Prop::GreetingCards | Prop::PostcardRack => &[Prop::StackOfPostcards],
        Prop::ClothesRail => &[Prop::Hoodie, Prop::Skirt],
        Prop::DrinksCooler => &[Prop::SodaCan, Prop::JuiceBottle, Prop::EnergyDrinks],
        Prop::FlowerStand => &[Prop::Bouquet],
        Prop::FridgeWall => &[Prop::MilkCarton, Prop::IceCreamTub, Prop::Cheese],
        Prop::GuitarWall => &[Prop::Guitar, Prop::ElectricGuitar],
        Prop::PolishRack => &[Prop::Perfume],
        Prop::SauceStand => &[Prop::SauceBottle],
        Prop::ShoeStand => &[Prop::Trainers, Prop::Sandals],
        Prop::SportsRack => &[Prop::Basketball, Prop::TennisRacket],
        Prop::SunglassesRack => &[Prop::Sunglasses],
        Prop::TelevisionWall => &[Prop::Television],
        Prop::ToolBoard => &[Prop::Hammer, Prop::Screwdrivers],
        Prop::BeerFridge => &[Prop::RowOfBeerBottles],
        Prop::BoardRack => &[Prop::Surfboard],
        _ => &[],
    }
}

/// A part of a model that lies loose on it is at least this far up, as a share of the model's
/// height, and at most this large, as a share of the model each way.
const LOOSE_FROM: f32 = 0.3;
const LOOSE_WIDE: f32 = 0.4;
const LOOSE_HIGH: f32 = 0.5;
/// What stands on its end may be higher if it is no post: at least so wide, in metres.
const ROLLED_HIGH: f32 = 0.95;
const ROLLED_WIDE_M: f32 = 0.1;
/// Corners this near each other are one, in metres.
const ONE_CORNER_M: f32 = 1e-4;
/// Corners of one shape in one place come at most this many after each other.
const ONE_SHAPE: u32 = 26;
/// Loose parts are put in order by where they are to this, in metres, so that what a machine makes
/// of the last digits does not matter.
const IN_ORDER_M: f32 = 0.02;

/// The loose things on a display: each triangle's, for those that are part of one, and the middle
/// of each.
struct Loose {
    of_triangle: Vec<Option<u32>>,
    middles: Vec<Vec3>,
}

fn find(parents: &mut [u32], of: u32) -> u32 {
    let mut at = of;
    while let Some(up) = parents.get(at as usize).copied().filter(|up| *up != at) {
        let next = parents.get(up as usize).copied().unwrap_or(up);
        if let Some(slot) = parents.get_mut(at as usize) {
            *slot = next;
        }
        at = next;
    }
    at
}

fn join(parents: &mut [u32], one: u32, other: u32) {
    let (one, other) = (find(parents, one), find(parents, other));
    if let Some(slot) = parents.get_mut(other as usize) {
        *slot = one;
    }
}

impl Loose {
    /// Finds the parts of a model that touch nothing else, and makes as many things of them as
    /// come off a display.
    fn on(solid: &Solid) -> Self {
        // The sides of a shape have corners of their own in the same places, one soon after the
        // other. Those of two shapes that only touch are farther apart.
        let mut corners: BTreeMap<[i32; 3], u32> = BTreeMap::new();
        let mut parents: Vec<u32> = (0..solid.positions.len() as u32).collect();
        for (vertex, at) in (0_u32..).zip(&solid.positions) {
            let place = at.map(|m| (m / ONE_CORNER_M).round() as i32);
            let before = corners.insert(place, vertex);
            if let Some(before) = before.filter(|before| vertex - before <= ONE_SHAPE) {
                join(&mut parents, before, vertex);
            }
        }
        for [one, others @ ..] in solid.indices.as_chunks::<3>().0 {
            for other in others {
                join(&mut parents, *one, *other);
            }
        }
        // How far each part reaches.
        let mut reaches: BTreeMap<u32, (Vec3, Vec3)> = BTreeMap::new();
        for (vertex, at) in (0_u32..).zip(&solid.positions) {
            let at = Vec3::from_array(*at);
            let part = find(&mut parents, vertex);
            let reach = reaches.entry(part).or_insert((at, at));
            *reach = (reach.0.min(at), reach.1.max(at));
        }
        let (low, high) = solid.bounds();
        let whole = high - low;
        let mut parts: Vec<(u32, Vec3)> = reaches
            .into_iter()
            .filter(|(_, (from, to))| {
                let size = *to - *from;
                size.x < whole.x * LOOSE_WIDE
                    && (size.y < whole.y * LOOSE_HIGH
                        || size.y < whole.y * ROLLED_HIGH && size.x.min(size.z) > ROLLED_WIDE_M)
                    && (from.y + to.y) * 0.5 > low.y + whole.y * LOOSE_FROM
            })
            .map(|(part, (from, to))| (part, (from + to) * 0.5))
            .collect();
        // From the top down, and from one side to the other: those next to each other are one.
        parts.sort_by_key(|(_, at)| {
            let place = |m: f32| (m / IN_ORDER_M).round() as i32;
            (-place(at.y) / 4, place(at.x), place(at.z))
        });
        let count = parts.len().min(FROM_A_DISPLAY as usize);
        let mut things: BTreeMap<u32, u32> = BTreeMap::new();
        let mut middles = vec![(Vec3::ZERO, 0.0_f32); count];
        for (index, (part, at)) in parts.iter().enumerate() {
            let thing = index * count / parts.len().max(1);
            things.insert(*part, thing as u32);
            if let Some((sum, many)) = middles.get_mut(thing) {
                *sum += *at;
                *many += 1.0;
            }
        }
        let of_triangle = solid
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|[one, ..]| {
                let part = find(&mut parents, *one);
                things.get(&part).copied()
            })
            .collect();
        Self {
            of_triangle,
            middles: middles
                .into_iter()
                .map(|(sum, many)| sum * (1.0 / many.max(1.0)))
                .collect(),
        }
    }
}

/// Where the goods are that come off a display, from the middle of its foot as the model has it.
pub(crate) fn places_on(solid: &Solid) -> Vec<Vec3> {
    Loose::on(solid).middles
}

/// Takes what is gone off a display, one bit each.
pub(crate) fn take_off(solid: &mut Solid, gone: u32) {
    if gone == 0 {
        return;
    }
    let loose = Loose::on(solid);
    let mut of_triangle = loose.of_triangle.into_iter();
    let indices = std::mem::take(&mut solid.indices);
    solid.indices = indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|_| {
            let thing = of_triangle.next().flatten();
            thing.is_none_or(|thing| gone >> thing & 1 == 0)
        })
        .flatten()
        .copied()
        .collect();
}

/// Something in a shop that can be taken.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Good {
    /// Which of its stand it is: see [`good_number`].
    pub number: u32,
    /// What it is.
    pub prop: Prop,
    /// Its main colour, as sRGB.
    pub color: [u8; 3],
    /// Its middle, in Earth-centred metres.
    pub at: DVec3,
}

/// A stand of a shop, or something that shows goods on its floor.
#[derive(Debug, Clone, PartialEq)]
pub struct ShopStand {
    /// Which of the shop it is, from 0.
    pub stand: u32,
    /// What can be taken from it, when nothing has been.
    pub goods: Vec<Good>,
    /// What it is if it stands free on the floor, where it can be knocked over.
    pub island: Option<Island>,
}

/// Something that stands free on the floor of a shop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Island {
    /// What it is.
    pub prop: Prop,
    /// Its main colour, as sRGB.
    pub color: [u8; 3],
    /// The middle of its foot, in Earth-centred metres.
    pub foot: DVec3,
    /// The compass direction its front looks, in radians.
    pub heading_rad: f64,
}

/// How far the stands of a shop have been worked out, see [`next_shop_stand`].
#[derive(Default)]
pub struct ShopStands(Stocking);

/// The next stand of the shop in a building that sells `wares`, with all its goods, or `None`
/// after the last. They come one at a time because the models of each have to be made for it.
/// A building with no shop, several, or one that is shut has none.
pub fn next_shop_stand(
    tile: &BuiltTile,
    building: u32,
    lost_walls: &dyn Fn(u32) -> u64,
    wares: Wares,
    so_far: &mut ShopStands,
) -> Option<ShopStand> {
    in_shop(tile, building, lost_walls, wares, &mut so_far.0)
}

/// The goods among what has been set out on a stand, and how the wall maps to the world.
pub(crate) fn goods_of(stood: &[Stood], at: &dyn Fn([f64; 3]) -> DVec3) -> Vec<Good> {
    let mut goods = Vec::new();
    for thing in stood {
        let Stood::One { thing, place, good } = thing else {
            continue;
        };
        let middle = |[x, y, z]: [f64; 3]| at([place.0 - x, place.1 + y, place.2 - z]);
        let sold = comes_off(thing.prop);
        let mut add = |number: u32, prop: Prop, from: Vec3| {
            if number < MOST_GOODS {
                goods.push(Good {
                    number,
                    prop,
                    color: thing.color,
                    at: middle([from.x, from.y, from.z].map(f64::from)),
                });
            }
        };
        if sold.is_empty() {
            let (low, high) = thing.solid.bounds();
            add(*good, thing.prop, (low + high) * 0.5);
            continue;
        }
        let places = places_on(&thing.solid).into_iter();
        for ((number, from), prop) in (*good..).zip(places).zip(sold.iter().cycle()) {
            add(number, *prop, from);
        }
    }
    goods
}

/// The goods that come off something on the floor of a shop.
pub(crate) fn goods_on(put: &Put, site: &Site) -> Vec<Good> {
    let (display, color) = put.look;
    let sold = comes_off(display);
    if sold.is_empty() {
        return Vec::new();
    }
    let places = places_on(&display.solid([1.0; 4]));
    (0..)
        .zip(places)
        .zip(sold.iter().cycle())
        .map(|((number, at), prop)| Good {
            number,
            prop: *prop,
            color,
            at: put.world(site, at.to_array()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BuiltMesh, add_stock};

    #[test]
    fn a_number_says_whose_it_is() {
        for (building, stand) in [(0, 0), (7, 12), (40_000, 15)] {
            let number = stand_number(building, stand).unwrap();
            let first = |first| Some((building, RoomThing::Stand { stand, first }));
            assert_eq!(room_thing(number), first(0));
            assert_eq!(room_thing(number + 1), first(32));
            assert_eq!(good_number(building, stand, 33), Some((number + 1, 1)));
            let number = furniture_number(building, 200).unwrap();
            let thing = RoomThing::Furniture(200);
            assert_eq!(room_thing(number), Some((building, thing)));
        }
        assert_eq!(stand_number(0, MOST_STANDS), None);
        assert_eq!(stand_number(1 << 30, 0), None);
        assert_eq!(good_number(0, 0, MOST_GOODS), None);
        assert_eq!(room_thing(STANDS_FROM - 1), None);
        assert_eq!(room_thing(FURNITURE_TO), None);
    }

    #[test]
    fn what_shows_many_things_has_loose_ones_and_they_come_off() {
        let mut poor = Vec::new();
        for display in Prop::ALL
            .iter()
            .filter(|prop| !comes_off(**prop).is_empty())
        {
            let whole = display.solid([1.0; 4]);
            let count = places_on(&whole).len() as u32;
            if count < 3 {
                poor.push(format!("{} {count}", display.word()));
                continue;
            }
            assert!(count <= FROM_A_DISPLAY);
            let mut one_less = whole.clone();
            take_off(&mut one_less, 1);
            assert!(one_less.triangle_count() < whole.triangle_count());
            let mut bare = whole.clone();
            take_off(&mut bare, u32::MAX);
            let left = bare.triangle_count() as f32 / whole.triangle_count() as f32;
            assert!((0.001..0.9).contains(&left), "{}: {left}", display.word());
        }
        assert!(poor.is_empty(), "{poor:?}");
    }

    #[test]
    fn the_goods_of_a_shop_are_those_that_are_drawn() {
        let tile = crate::tile::tests::sample();
        let (mut most, mut all) = (0, 0);
        for wares in Wares::ALL {
            let drawn = |lost: &dyn Fn(u32) -> u64| {
                let mut mesh = BuiltMesh::new(&tile);
                add_stock(&mut mesh, &tile, lost, &|_| (wares, true));
                mesh.triangle_count()
            };
            let whole = drawn(&|_| 0);
            let building = tile.places[0].building;
            let mut so_far = ShopStands::default();
            let mut stands = Vec::new();
            while let Some(stand) = next_shop_stand(&tile, building, &|_| 0, wares, &mut so_far) {
                stands.push(stand);
            }
            assert!(stands.len() > 2, "{wares:?}");
            for stand in &stands {
                most = most.max(stand.goods.len());
                all += stand.goods.len();
                for (good, next) in stand.goods.iter().zip(stand.goods.iter().skip(1)) {
                    assert!(good.number < next.number);
                }
                let Some(good) = stand.goods.last() else {
                    continue;
                };
                let (number, section) = good_number(building, stand.stand, good.number).unwrap();
                let one = drawn(&|at| if at == number { 1 << section } else { 0 });
                assert!(one < whole, "{wares:?} {good:?}");
                if stand.island.is_some() {
                    let first = stand_number(building, stand.stand);
                    let down = drawn(&|at| if Some(at) == first { 1 << FALLEN } else { 0 });
                    assert!(down < one, "{wares:?}");
                }
            }
        }
        assert!(most > 20 && all > 400, "{most} {all}");
        // A shop with a wall knocked in has none.
        let shut = next_shop_stand(&tile, 0, &|_| 1, Wares::Tools, &mut ShopStands::default());
        assert_eq!(shut, None);
    }
}
