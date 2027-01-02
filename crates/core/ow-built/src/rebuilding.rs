//! Houses that are torn down over the years, and others that are built where they stood.
//!
//! What has become of a house follows from its number and the day alone, as with the shops
//! ([`crate::Lets`]): on the day that counting begins with, every house is as the map has it.
//! After some decades a fence goes up round it, it is taken down, and a new one is built on
//! the same ground. The new one has the outline of the old, so that it has room wherever that
//! had, and is otherwise of its own time.
//!
//! Only houses for one household are rebuilt. What the map knows by name, what has a shop or a
//! hall in it and what has no room for a fence stays as it is for good. Coarser tiles, which do
//! not say all of that, keep the houses of the map, as they do with building sites.

use crate::letting::Lets;
use crate::lights::STREET_LIGHTS_FROM_LEVEL;
use crate::mesh::{BuiltMesh, Site, linear, local_corners};
use crate::style::Style;
use crate::tile::{
    Barrier, BarrierKind, Building, BuiltTile, GeoPoint, Purpose, Road, RoadKind, RoadPoint, Roof,
};
use crate::works::{CONCRETE, GATE_M, HOARDING_HIGH_M, Plan, distance_to_line, widened};
use ow_math::polygon::{holds_point, signed_area_m2};
use ow_math::{DVec3, SeededRng, hypot};
use ow_props::Prop;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// How much ground a house covers that may be rebuilt, least and most, in square metres.
const AREA_M2: (f64, f64) = (45.0, 700.0);
/// How high its walls are at most, in metres, and how many corners it has at most.
const HEIGHT_MOST_M: f32 = 12.0;
const CORNERS_AT_MOST: usize = 24;
/// How much higher the ground may be at one corner than at another, in metres: on steeper
/// slopes the floor of a new house would stand far out of the ground.
const SLOPES_MOST_M: f64 = 1.6;
/// How far outside the walls the fence stands, and how far from the edge of a road it stays, in
/// metres.
const FENCE_OUT_M: f64 = 1.3;
const FROM_ROADS_M: f64 = 0.4;
/// How far the houses, the roads and the names are looked at that may be in its way, in metres.
const LOOKS_M: f64 = 80.0;
/// How far the floor of a new house is over the highest ground at its walls, in metres.
const FLOOR_OVER_M: f32 = 0.18;
/// Mixed into the number of a house for how long it stands, and for what comes after it.
const STANDS_SALT: u64 = 0x686f_7573_6573;
const NEXT_SALT: u64 = 0x006e_6577_206f_6e65;
/// How high the walls of a new house are where the old one had one storey, and where it had
/// more, at least and at most, in metres.
const TWO_STOREYS_M: (f64, f64) = (5.9, 6.7);
const ONE_STOREY_BELOW_M: f32 = 4.8;
const STOREYS_MOST_M: f32 = 8.6;
/// The share of houses with one storey that are followed by one with two.
const GROWS_SHARE: f64 = 0.75;
/// How high the roof rises at most, in metres.
const RISES_MOST_M: f64 = 3.0;

/// How it goes with a house.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum HouseStage {
    /// It stands, and people live in it.
    #[default]
    Standing,
    /// It stands behind a fence and is to be taken down.
    ComingDown,
    /// It is gone, and what is left of it is being carted off.
    Cleared,
    /// The floor of the next one has been poured.
    Floored,
    /// Its frame is going up.
    Framed,
    /// It has its walls and its roof, and is being finished inside.
    Finishing,
}

impl HouseStage {
    /// Every stage, in the order a house goes through them.
    pub const ALL: [Self; 6] = [
        Self::Standing,
        Self::ComingDown,
        Self::Cleared,
        Self::Floored,
        Self::Framed,
        Self::Finishing,
    ];

    /// The share of the time between two houses that has passed when each of the stages after
    /// the first is over.
    const UNTIL: [(Self, f64); 5] = [
        (Self::ComingDown, 0.08),
        (Self::Cleared, 0.22),
        (Self::Floored, 0.34),
        (Self::Framed, 0.68),
        (Self::Finishing, 1.0),
    ];

    /// Whether a fence stands round it and a crew is at work there.
    pub fn is_site(self) -> bool {
        self != Self::Standing
    }

    /// Whether the house that is there has walls and a roof.
    pub fn has_walls(self) -> bool {
        matches!(self, Self::Standing | Self::ComingDown | Self::Finishing)
    }

    fn from_code(code: u8) -> Option<Self> {
        Self::ALL.get(usize::from(code)).copied()
    }
}

/// How houses are rebuilt.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rebuilding {
    /// How long a house stands, in the middle, in days.
    pub stands_days: f64,
    /// How long it takes from the fence round the old one to the last day of work on the new
    /// one, in the middle, in days.
    pub takes_days: f64,
    /// The houses that stay as they are, by their numbers ([`Building::number`]), each with how
    /// many stood there before it.
    pub kept: Vec<(u64, i64)>,
    /// Has every house that could be rebuilt be at this stage, for trying it out.
    pub everywhere: Option<HouseStage>,
}

/// What has become of a house: how many stood there before the one that stands or is being
/// built, and how it goes with that.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HouseNow {
    /// 0 for the house the map has.
    pub turn: i64,
    /// How it goes.
    pub stage: HouseStage,
}

impl Rebuilding {
    /// What has become by a day of the house the map has with a number.
    pub fn now(&self, number: u64, day: i64) -> HouseNow {
        if let Some((_, turn)) = self.kept.iter().find(|(kept, _)| *kept == number) {
            return HouseNow {
                turn: *turn,
                stage: HouseStage::Standing,
            };
        }
        let spell = Lets::spell_of(
            number ^ STANDS_SALT,
            day,
            [(self.stands_days, 1.0), (self.takes_days, 5.0)],
            (0.0, 0.0),
        );
        let works = spell.since - spell.trades;
        let gone = works as f64 / spell.empty.max(1) as f64;
        let by_day = if works < 0 {
            HouseStage::Standing
        } else {
            let mut stages = HouseStage::UNTIL.into_iter();
            let now = stages.find(|(_, until)| gone < *until);
            now.map_or(HouseStage::Finishing, |(stage, _)| stage)
        };
        // Before counting begins, what the map has stood there already.
        let (turn, by_day) = if spell.turn < 0 {
            (0, HouseStage::Standing)
        } else {
            (spell.turn, by_day)
        };
        let stage = self.everywhere.unwrap_or(by_day);
        HouseNow {
            turn: turn + i64::from(stage > HouseStage::ComingDown),
            stage,
        }
    }

    pub(crate) fn write(&self, w: &mut ByteWriter) {
        w.f64(self.stands_days);
        w.f64(self.takes_days);
        w.varint(self.kept.len() as u64);
        for (number, turn) in &self.kept {
            w.u64(*number);
            w.signed_varint(*turn);
        }
        w.u8(self.everywhere.map_or(u8::MAX, |stage| stage as u8));
    }

    pub(crate) fn read(r: &mut ByteReader<'_>, most_days: f64) -> Result<Self, WireError> {
        let mut days = || -> Result<f64, WireError> {
            let days = r.f64()?;
            Ok(if days.is_finite() {
                days.clamp(0.0, most_days)
            } else {
                0.0
            })
        };
        let (stands_days, takes_days) = (days()?, days()?);
        let mut kept = Vec::new();
        for _ in 0..r.count(9)? {
            kept.push((r.u64()?, r.signed_varint()?));
        }
        let everywhere = match r.u8()? {
            u8::MAX => None,
            code => Some(HouseStage::from_code(code).ok_or(WireError::UnknownTag(code))?),
        };
        Ok(Self {
            stands_days,
            takes_days,
            kept,
            everywhere,
        })
    }
}

/// What the houses of a style are like that are built now.
struct Design {
    style: Style,
    /// How many of a hundred new houses are like it.
    of_a_hundred: usize,
    roof: Roof,
    /// How far its roof rises for each metre that the house is wide.
    steep: f64,
    walls: &'static [[u8; 3]],
    roofs: &'static [[u8; 3]],
}

const DARK: &[[u8; 3]] = &[[72, 72, 76], [88, 86, 84], [60, 62, 68]];

/// What is built now.
const DESIGNS: [Design; 5] = [
    Design {
        style: Style::Contemporary,
        of_a_hundred: 44,
        roof: Roof::Flat,
        steep: 0.0,
        walls: &[
            [244, 244, 242],
            [236, 236, 234],
            [198, 196, 192],
            [96, 98, 102],
            [218, 212, 202],
        ],
        roofs: &[[190, 188, 184], [206, 204, 200]],
    },
    Design {
        style: Style::Traditional,
        of_a_hundred: 26,
        roof: Roof::Gabled,
        steep: 0.4,
        walls: &[
            [246, 245, 241],
            [240, 238, 232],
            [212, 216, 218],
            [72, 78, 86],
        ],
        roofs: DARK,
    },
    Design {
        style: Style::Spanish,
        of_a_hundred: 16,
        roof: Roof::Hipped,
        steep: 0.2,
        walls: &[[244, 240, 230], [240, 232, 214], [246, 244, 238]],
        roofs: &[[178, 100, 74], [166, 92, 68], [172, 108, 82]],
    },
    Design {
        style: Style::Craftsman,
        of_a_hundred: 8,
        roof: Roof::Gabled,
        steep: 0.24,
        walls: &[[112, 122, 96], [92, 104, 110], [168, 160, 130]],
        roofs: DARK,
    },
    Design {
        style: Style::Cottage,
        of_a_hundred: 6,
        roof: Roof::Gabled,
        steep: 0.33,
        walls: &[[176, 200, 208], [240, 238, 230], [152, 172, 188]],
        roofs: &[[128, 124, 118], [104, 102, 102]],
    },
];

fn one_of(paints: &[[u8; 3]], rng: &mut SeededRng) -> [u8; 3] {
    let paint = paints.get(rng.index(paints.len().max(1)));
    paint.copied().unwrap_or(CONCRETE)
}

/// How long and how wide an outline is along its longest side, in metres.
fn extent_m(corners: &[(f64, f64)]) -> (f64, f64) {
    let Some((from, to)) = longest_side(corners) else {
        return (0.0, 0.0);
    };
    let long = hypot(to.0 - from.0, to.1 - from.1).max(1e-6);
    let way = ((to.0 - from.0) / long, (to.1 - from.1) / long);
    let reach = |way: (f64, f64)| {
        let on = corners.iter().map(|at| at.0 * way.0 + at.1 * way.1);
        let (least, most) = on.fold((f64::INFINITY, f64::NEG_INFINITY), |range, at| {
            (range.0.min(at), range.1.max(at))
        });
        most - least
    };
    (reach(way), reach((-way.1, way.0)))
}

type Corner = (f64, f64);

fn sides(corners: &[Corner]) -> impl Iterator<Item = (Corner, Corner)> + '_ {
    let next = corners.iter().cycle().skip(1);
    corners.iter().copied().zip(next.copied())
}

fn longest_side(corners: &[Corner]) -> Option<(Corner, Corner)> {
    let long = |(from, to): &(Corner, Corner)| hypot(to.0 - from.0, to.1 - from.1);
    sides(corners).max_by(|a, b| long(a).total_cmp(&long(b)))
}

/// The house that stands where the map has `old`, after so many others.
fn house_of_turn(old: &Building, number: u64, turn: i64) -> Building {
    if turn == 0 {
        return old.clone();
    }
    let mut rng = SeededRng::new(number ^ NEXT_SALT).fork(turn as u64);
    let mut draw = rng.index(DESIGNS.iter().map(|it| it.of_a_hundred).sum());
    let [first, ..] = &DESIGNS;
    let design = DESIGNS
        .iter()
        .find(|design| {
            let is_it = draw < design.of_a_hundred;
            draw = draw.saturating_sub(design.of_a_hundred);
            is_it
        })
        .unwrap_or(first);
    let grows = rng.next_f64() < GROWS_SHARE;
    let two = rng.range(TWO_STOREYS_M.0, TWO_STOREYS_M.1) as f32;
    let height_m = if old.height_m < ONE_STOREY_BELOW_M && !grows {
        old.height_m
    } else {
        // The ground takes some of it on a slope.
        let high = two + old.highest_ground_m() as f32;
        high.max(old.height_m.min(STOREYS_MOST_M))
    };
    let corners: Vec<Corner> = (old.footprint.first())
        .map(|first| {
            let plan = Plan::at(*first);
            old.footprint.iter().map(|at| plan.metres(*at)).collect()
        })
        .unwrap_or_default();
    let (long_m, wide_m) = extent_m(&corners);
    let rise_m = (long_m.min(wide_m) * design.steep).min(RISES_MOST_M);
    Building {
        height_m,
        roof: design.roof,
        roof_height_m: rise_m as f32,
        wall_color: one_of(design.walls, &mut rng),
        roof_color: one_of(design.roofs, &mut rng),
        style: design.style,
        ..old.clone()
    }
}

/// A house of a tile that is being taken down or built.
#[derive(Debug, Clone, PartialEq)]
pub struct HouseSite {
    /// Which building of its tile it is.
    pub building: u32,
    /// How it goes.
    pub stage: HouseStage,
    /// The house as it stands, or as it is to be.
    pub house: Building,
}

/// Where somebody stands who is at work on a house.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SitePost {
    /// Where their feet are.
    pub point: GeoPoint,
    /// How high that is, in metres above the ellipsoid.
    pub height_m: f64,
    /// The compass direction they look, in radians clockwise from north.
    pub heading_rad: f64,
}

impl HouseSite {
    /// Where those at work stand, the first of them first: on the floor or the cleared ground,
    /// and before the gate of the fence while there are walls.
    pub fn posts(&self) -> Vec<SitePost> {
        let Some(first) = self.house.footprint.first() else {
            return Vec::new();
        };
        let plan = Plan::at(*first);
        let mut corners: Vec<Corner> = (self.house.footprint.iter())
            .map(|at| plan.metres(*at))
            .collect();
        if signed_area_m2(&corners) < 0.0 {
            corners.reverse();
        }
        let Some((from, to)) = longest_side(&corners) else {
            return Vec::new();
        };
        let long = hypot(to.0 - from.0, to.1 - from.1).max(1e-6);
        let way = ((to.0 - from.0) / long, (to.1 - from.1) / long);
        let inward = (-way.1, way.0);
        let mean_ground =
            (self.house.ground_m.iter()).sum::<f32>() / self.house.ground_m.len().max(1) as f32;
        let over_base = match self.stage {
            HouseStage::Floored | HouseStage::Framed => floor_m(&self.house),
            _ => mean_ground,
        };
        // How far along the longest side, as a share, how far in from it, in metres, and how
        // far they are turned from looking along it, in radians.
        let spots: &[(f64, f64, f64)] = if self.stage.has_walls() {
            &[(0.44, -2.3, 0.3), (0.56, -2.5, 2.6), (0.5, -0.7, 1.5)]
        } else {
            &[
                (0.16, 1.1, -1.5),
                (0.62, 2.4, 0.9),
                (0.36, 3.2, 2.8),
                (0.84, 1.3, -1.5),
            ]
        };
        spots
            .iter()
            .map(|(share, inside, turned)| {
                let along = long * share;
                let at = (
                    from.0 + way.0 * along + inward.0 * inside,
                    from.1 + way.1 * along + inward.1 * inside,
                );
                (at, turned)
            })
            .filter(|(at, _)| self.stage.has_walls() || holds_point(&corners, *at))
            .map(|(at, turned)| SitePost {
                point: plan.point(at),
                height_m: f64::from(self.house.base_m + over_base),
                // Against the clock from east to the way of the wall, and on from there.
                heading_rad: std::f64::consts::FRAC_PI_2 - (way.1.atan2(way.0) + turned),
            })
            .collect()
    }
}

impl BuiltTile {
    /// The number of the house that could be rebuilt with a wall within `within_m` metres of a
    /// place, and how many stood there before the one that stands now or stood last.
    pub fn house_by(&self, at: GeoPoint, within_m: f64) -> Option<(u64, i64)> {
        let plan = Plan::at(at);
        let rebuilt = &self.changed.rebuilt;
        let away_m = |known: &Known| {
            let site = (rebuilt.sites.iter()).find(|site| site.building == known.index);
            let house = match site {
                Some(site) => &site.house,
                None => self.buildings.get(known.index as usize)?,
            };
            let first = plan.metres(*house.footprint.first()?);
            if hypot(first.0, first.1) > LOOKS_M {
                return None;
            }
            let corners: Vec<Corner> = (house.footprint.iter())
                .map(|at| plan.metres(*at))
                .collect();
            let walls = sides(&corners).map(|(a, b)| distance_to_line((0.0, 0.0), a, b));
            walls.min_by(f64::total_cmp)
        };
        let all = (rebuilt.known.iter()).filter_map(|known| Some((known, away_m(known)?)));
        let (known, _) = all
            .filter(|(_, away_m)| *away_m < within_m)
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let is_next =
            known.was.stage > HouseStage::ComingDown && known.was.stage != HouseStage::Finishing;
        Some((known.number, known.was.turn - i64::from(is_next)))
    }
}

/// A house that could be rebuilt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Known {
    index: u32,
    number: u64,
    was: HouseNow,
    /// Whether there was no room to change it, so that the map's house stands there still.
    stays: bool,
}

/// What has become of the houses of one tile.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rebuilt {
    /// What they follow from, and the day.
    by: Option<(Rebuilding, i64)>,
    /// Those that could be rebuilt, each as it was when the tile was read.
    known: Vec<Known>,
    /// Those where work goes on.
    pub sites: Vec<HouseSite>,
}

impl Rebuilt {
    /// Whether some house would be another, or at another stage, by `lets`.
    pub(crate) fn is_otherwise(&self, lets: Option<&Lets>) -> bool {
        let houses = lets.and_then(|lets| Some((lets.houses.as_ref()?, lets.day)));
        if houses == self.by.as_ref().map(|(houses, day)| (houses, *day)) {
            return false;
        }
        self.known.iter().any(|known| {
            let now = houses.map(|(houses, day)| houses.now(known.number, day));
            now.unwrap_or_default() != known.was
        })
    }

    /// How many houses stood where that of an index stands before it.
    pub fn turn_of(&self, index: u32) -> Option<i64> {
        let known = self.known.iter().find(|known| known.index == index);
        known.map(|known| if known.stays { 0 } else { known.was.turn })
    }

    /// How many houses there are that could be rebuilt, and how many of them are others than
    /// the map has.
    pub fn count(&self) -> (usize, usize) {
        let others = self
            .known
            .iter()
            .filter(|known| known.was.turn != 0 && !known.stays);
        (self.known.len(), others.count())
    }
}

/// The ground of a house and where the fence round it would stand, in metres east and north,
/// counter-clockwise.
struct Lot {
    plan: Plan,
    ring: Vec<Corner>,
    /// How high the ground is at each corner of that, in metres above the base of the house.
    ground_m: Vec<f32>,
}

/// Whether a building is a house as people live in one household each.
fn is_house(building: &Building) -> bool {
    building.purpose == Purpose::House
        && building.roof != Roof::Deck
        && building.courts.is_empty()
        && building.stilts.is_none()
        && (4..=CORNERS_AT_MOST).contains(&building.footprint.len())
        && building.height_m <= HEIGHT_MOST_M
        && building.highest_ground_m() <= SLOPES_MOST_M
}

/// How far a road keeps a fence from its middle, in metres.
fn clear_of_m(road: &Road) -> f64 {
    let half_m = f64::from(road.width_m) * 0.5;
    match road.kind {
        RoadKind::Service | RoadKind::Path => half_m,
        _ => half_m + FROM_ROADS_M,
    }
}

/// The ground of a house, if nothing says that it stays and there is room round it.
fn lot_of(tile: &BuiltTile, index: u32) -> Option<Lot> {
    let building = tile.buildings.get(index as usize)?;
    let plan = Plan::at(*building.footprint.first()?);
    let mut corners: Vec<Corner> = (building.footprint.iter())
        .map(|point| plan.metres(*point))
        .collect();
    let mut ground_m = building.ground_m.clone();
    ground_m.resize(corners.len(), 0.0);
    let area = signed_area_m2(&corners);
    if !(AREA_M2.0..=AREA_M2.1).contains(&area.abs()) {
        return None;
    }
    if area < 0.0 {
        corners.reverse();
        ground_m.reverse();
    }
    let ring = widened(&corners, FENCE_OUT_M);
    let is_near = |at: Corner| hypot(at.0, at.1) < LOOKS_M;
    let holds = |point| {
        let at = plan.metres(point);
        is_near(at) && holds_point(&ring, at)
    };
    // Somebody trades in it, or it has a name.
    if tile.places.iter().any(|place| place.building == index)
        || tile.labels.iter().any(|label| holds(label.point))
        || tile.standing.iter().any(|thing| holds(thing.point))
    {
        return None;
    }
    let mut others = (0..)
        .zip(&tile.buildings)
        .filter(|(other, _)| *other != index);
    let is_beside = others.any(|(_, other)| {
        let Some(first) = other.footprint.first() else {
            return false;
        };
        if !is_near(plan.metres(*first)) {
            return false;
        }
        let outline: Vec<Corner> = other.footprint.iter().map(|at| plan.metres(*at)).collect();
        outline.iter().any(|at| holds_point(&ring, *at))
            || ring.iter().any(|at| holds_point(&outline, *at))
    });
    if is_beside {
        return None;
    }
    let is_by_road = tile.roads.iter().any(|road| {
        let keeps = clear_of_m(road);
        road.points.windows(2).any(|pair| {
            let [a, b] = pair else { return false };
            let (from, to) = (plan.metres(a.point), plan.metres(b.point));
            distance_to_line((0.0, 0.0), from, to) < LOOKS_M
                && sides(&ring).any(|(c, d)| {
                    // Looked along every couple of metres of the fence.
                    let steps = (hypot(d.0 - c.0, d.1 - c.1) / 2.0).ceil().max(1.0) as usize;
                    (0..steps).any(|step| {
                        let share = step as f64 / steps as f64;
                        let at = (c.0 + (d.0 - c.0) * share, c.1 + (d.1 - c.1) * share);
                        distance_to_line(at, from, to) < keeps
                    })
                })
        })
    });
    (!is_by_road).then_some(Lot {
        plan,
        ring,
        ground_m,
    })
}

impl Lot {
    /// The fence round it, with a gate in the middle of its longest side.
    fn fence(&self, base_m: f32) -> Barrier {
        let count = self.ring.len();
        let at = |index: usize| {
            let corner = self.ring.get(index % count).copied().unwrap_or_default();
            let ground = self.ground_m.get(index % count).copied().unwrap_or(0.0);
            (corner, ground)
        };
        let long = |index: usize| {
            let (a, b) = (at(index).0, at(index + 1).0);
            hypot(b.0 - a.0, b.1 - a.1)
        };
        let side = (0..count)
            .max_by(|a, b| long(*a).total_cmp(&long(*b)))
            .unwrap_or(0);
        let ((from, low), (to, high)) = (at(side), at(side + 1));
        let along = |metres: f64| {
            let share = 0.5 + metres / long(side).max(GATE_M * 1.6);
            let place = (
                from.0 + (to.0 - from.0) * share,
                from.1 + (to.1 - from.1) * share,
            );
            (place, low + (high - low) * share as f32)
        };
        let mut line = vec![along(GATE_M / 2.0)];
        line.extend((1..=count).map(|on| at(side + on)));
        line.push(along(-GATE_M / 2.0));
        Barrier {
            kind: BarrierKind::Fence,
            points: line
                .into_iter()
                .map(|(place, ground)| RoadPoint {
                    point: self.plan.point(place),
                    height_m: base_m + ground,
                })
                .collect(),
            height_m: HOARDING_HIGH_M,
        }
    }
}

impl BuiltTile {
    /// Has the houses be those that stand by `lets`. A house keeps its place in the list
    /// whatever becomes of it: one that is gone has no corners, and the floor of one that is
    /// being built is a slab.
    pub(crate) fn rebuild_houses(&mut self, lets: Option<&Lets>) -> Rebuilt {
        let mut rebuilt = Rebuilt::default();
        if self.id.level < STREET_LIGHTS_FROM_LEVEL {
            return rebuilt;
        }
        let houses = lets.and_then(|lets| Some((lets.houses.as_ref()?, lets.day)));
        rebuilt.by = houses.map(|(houses, day)| (houses.clone(), day));
        let known = (0..).zip(&self.buildings).filter(|(_, it)| is_house(it));
        rebuilt.known = known
            .map(|(index, house)| {
                let number = house.number();
                let was = houses.map(|(houses, day)| houses.now(number, day));
                Known {
                    index,
                    number,
                    was: was.unwrap_or_default(),
                    stays: false,
                }
            })
            .collect();
        // Where there is room is looked at before anything is changed.
        let mut changed: Vec<(Known, Lot)> = Vec::new();
        for known in &mut rebuilt.known {
            if known.was == HouseNow::default() {
                continue;
            }
            match lot_of(self, known.index) {
                Some(lot) => changed.push((*known, lot)),
                None => known.stays = true,
            }
        }
        for (known, lot) in changed {
            let HouseNow { turn, stage } = known.was;
            let Some(building) = self.buildings.get_mut(known.index as usize) else {
                continue;
            };
            let house = house_of_turn(building, known.number, turn);
            match stage {
                HouseStage::Standing | HouseStage::ComingDown | HouseStage::Finishing => {
                    *building = house.clone();
                }
                HouseStage::Cleared => {
                    building.footprint.clear();
                    building.ground_m.clear();
                }
                HouseStage::Floored | HouseStage::Framed => {
                    *building = Building {
                        height_m: floor_m(&house),
                        roof: Roof::Deck,
                        roof_height_m: 0.0,
                        wall_color: CONCRETE,
                        roof_color: CONCRETE,
                        purpose: Purpose::Other,
                        style: Style::Plain,
                        ..house.clone()
                    };
                }
            }
            if stage.is_site() {
                self.barriers.push(lot.fence(house.base_m));
                rebuilt.sites.push(HouseSite {
                    building: known.index,
                    stage,
                    house,
                });
            }
        }
        rebuilt
    }
}

/// How high the floor of a new house is over its base, in metres.
fn floor_m(house: &Building) -> f32 {
    house.highest_ground_m() as f32 + FLOOR_OVER_M
}

/// Timber, earth and what is left of a house, as sRGB.
const TIMBER: [u8; 3] = [214, 178, 122];
const BOARDS: [u8; 3] = [198, 160, 108];
const EARTH: [u8; 3] = [134, 108, 80];
const RUBBLE: [u8; 3] = [168, 158, 146];
const SKIP: [u8; 3] = [52, 92, 70];
/// How far apart the posts of a frame stand, and how wide and how thick they are, in metres.
const STUDS_EVERY_M: f64 = 0.61;
const STUD_M: (f64, f64) = (0.14, 0.045);
/// From one floor to the next, how far apart rafters are, and how wide the way in is, in metres.
const STOREY_M: f64 = 2.9;
const RAFTERS_EVERY_M: f64 = 1.22;
const WAY_IN_M: f64 = 1.3;
/// The share of the sides of a frame that have their boards on already.
const BOARDED_SHARE: f64 = 0.3;
const BOARDS_SALT: u64 = 0x626f_6172_6473;

/// A place by a site, in metres east, north and up.
type Spot = (f64, f64, f64);

/// Adds a length of timber from one place to another: `wide` metres across, level and at right
/// angles to its way, and `deep` the other way.
fn add_timber(
    mesh: &mut BuiltMesh,
    site: &Site,
    (from, to): (Spot, Spot),
    (wide, deep): (f64, f64),
    aside: Corner,
    color: [f32; 4],
) {
    let way = DVec3::new(to.0 - from.0, to.1 - from.1, to.2 - from.2);
    let side = DVec3::new(aside.0, aside.1, 0.0);
    let Some(other) = way.cross(side).try_normalize() else {
        return;
    };
    let (a, b) = (side * (wide * 0.5), other * (deep * 0.5));
    let corners = [a * -1.0 - b, a - b, a + b, b - a];
    let at = |foot: Spot, out: DVec3| site.world(foot.0 + out.x, foot.1 + out.y, foot.2 + out.z);
    for index in 0..corners.len() {
        let (one, next) = (corners[index], corners[(index + 1) % corners.len()]);
        mesh.quad(
            [at(from, next), at(from, one), at(to, one), at(to, next)],
            color,
        );
    }
}

/// Adds the frame of a house: posts round its walls, a plate at every floor, and rafters.
fn add_frame(mesh: &mut BuiltMesh, house: &Building) {
    let Some(first) = house.footprint.first() else {
        return;
    };
    let site = Site::at(*first, f64::from(house.base_m));
    let corners = local_corners(house, &site);
    let (foot, top) = (f64::from(floor_m(house)), f64::from(house.height_m));
    let high = top - foot;
    if high < 1.0 || corners.len() < 3 {
        return;
    }
    let timber = linear(TIMBER, 1.0);
    let boards = linear(BOARDS, 1.0);
    let storeys = (high / STOREY_M).round().max(1.0);
    let storey_m = high / storeys;
    let mut rng = SeededRng::new(house.number() ^ BOARDS_SALT);
    let front = longest_side(&corners);
    for (from, to) in sides(&corners) {
        let long = hypot(to.0 - from.0, to.1 - from.1);
        if long < 0.3 {
            continue;
        }
        let way = ((to.0 - from.0) / long, (to.1 - from.1) / long);
        // Inwards, as the corners run counter-clockwise.
        let inward = (-way.1, way.0);
        let on = |metres: f64, up: f64| {
            let (along, inside) = (metres.clamp(0.0, long), STUD_M.0 * 0.5);
            (
                from.0 + way.0 * along + inward.0 * inside,
                from.1 + way.1 * along + inward.1 * inside,
                up,
            )
        };
        let is_front = front == Some((from, to));
        for storey in 0..storeys as u32 {
            let low = foot + f64::from(storey) * storey_m;
            let plate = low + storey_m - STUD_M.1 * 0.5;
            add_timber(
                mesh,
                &site,
                (on(0.0, plate), on(long, plate)),
                STUD_M,
                inward,
                timber,
            );
            let has_way_in = is_front && storey == 0 && long > WAY_IN_M * 2.0;
            // The boards go on from below.
            if !has_way_in && rng.next_f64() < BOARDED_SHARE / f64::from(storey + 1) {
                let out = |metres: f64, up: f64| {
                    site.world(from.0 + way.0 * metres, from.1 + way.1 * metres, up)
                };
                let (l, h) = (low, low + storey_m);
                mesh.quad(
                    [out(0.0, l), out(long, l), out(long, h), out(0.0, h)],
                    boards,
                );
                mesh.quad(
                    [out(long, l), out(0.0, l), out(0.0, h), out(long, h)],
                    boards,
                );
            }
            let count = (long / STUDS_EVERY_M).round().max(1.0) as u32;
            for stud in 0..count {
                let along = f64::from(stud) * long / f64::from(count) + STUD_M.1 * 0.5;
                if has_way_in && (along - long * 0.5).abs() < WAY_IN_M * 0.5 {
                    continue;
                }
                add_timber(
                    mesh,
                    &site,
                    (on(along, low), on(along, plate)),
                    STUD_M,
                    inward,
                    timber,
                );
            }
        }
    }
    add_rafters(mesh, &site, &corners, (top, f64::from(house.roof_height_m)));
}

/// Adds what carries the roof: pairs of rafters over four walls, and joists from wall to wall
/// over more and under a flat roof. `top` is how high the walls are and `rise` how far the roof
/// goes up over them, in metres.
fn add_rafters(mesh: &mut BuiltMesh, site: &Site, corners: &[Corner], (top, rise): (f64, f64)) {
    let Some((from, to)) = longest_side(corners) else {
        return;
    };
    let timber = linear(TIMBER, 1.0);
    let long = hypot(to.0 - from.0, to.1 - from.1).max(1e-6);
    let way = ((to.0 - from.0) / long, (to.1 - from.1) / long);
    let aside = (-way.1, way.0);
    let on = |at: &Corner, way: Corner| (at.0 - from.0) * way.0 + (at.1 - from.1) * way.1;
    let (least, most) = (corners.iter().map(|at| on(at, way)))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |range, at| {
            (range.0.min(at), range.1.max(at))
        });
    let count = ((most - least) / RAFTERS_EVERY_M).floor().max(1.0) as u32;
    let mut ridge: Option<(Spot, Spot)> = None;
    for index in 0..=count {
        let along = least + 0.1 + (most - least - 0.2) * f64::from(index) / f64::from(count);
        // Where a line across the house meets its walls.
        let mut crossed: Vec<f64> = sides(corners)
            .filter_map(|(a, b)| {
                let (at_a, at_b) = (on(&a, way), on(&b, way));
                let share = (along - at_a) / (at_b - at_a);
                let is_met = (at_a > along) != (at_b > along);
                is_met.then(|| on(&a, aside) + (on(&b, aside) - on(&a, aside)) * share)
            })
            .collect();
        crossed.sort_by(f64::total_cmp);
        for pair in crossed.as_chunks::<2>().0 {
            let [near, far] = *pair;
            let at = |over: f64, up: f64| {
                (
                    from.0 + way.0 * along + aside.0 * over,
                    from.1 + way.1 * along + aside.1 * over,
                    up,
                )
            };
            let size = (STUD_M.1, STUD_M.0);
            add_timber(mesh, site, (at(near, top), at(far, top)), size, way, timber);
            if rise > 0.0 && corners.len() == 4 {
                let peak = at((near + far) * 0.5, top + rise);
                for eave in [near, far] {
                    add_timber(mesh, site, (at(eave, top), peak), size, way, timber);
                }
                ridge = Some((ridge.map_or(peak, |(first, _)| first), peak));
            }
        }
    }
    if let Some((first, last)) = ridge {
        add_timber(mesh, site, (first, last), STUD_M, aside, timber);
    }
}

/// Adds a heap as round as a cake, in metres.
fn add_heap(
    mesh: &mut BuiltMesh,
    site: &Site,
    (east, north, up): Spot,
    (round_m, high_m): (f64, f64),
    color: [f32; 4],
    rng: &mut SeededRng,
) {
    const AROUND: usize = 9;
    let ring = |share: f64, high: f64, rng: &mut SeededRng| -> Vec<DVec3> {
        (0..AROUND)
            .map(|index| {
                let turn = index as f64 / AROUND as f64 * std::f64::consts::TAU;
                let out = round_m * share * rng.range(0.82, 1.15);
                let high = high * rng.range(0.85, 1.15);
                site.world(east + turn.cos() * out, north + turn.sin() * out, up + high)
            })
            .collect()
    };
    let rings = [
        ring(1.0, -0.25, rng),
        ring(0.62, high_m * 0.6, rng),
        ring(0.25, high_m * 0.95, rng),
    ];
    for pair in rings.windows(2) {
        let [low, high] = pair else { continue };
        for index in 0..AROUND {
            let next = (index + 1) % AROUND;
            mesh.quad([low[index], low[next], high[next], high[index]], color);
        }
    }
    mesh.fan(&rings[2], color);
}

/// Adds what stands and lies about where houses are taken down and built.
pub(crate) fn add_house_sites(mesh: &mut BuiltMesh, tile: &BuiltTile) {
    for it in &tile.changed.rebuilt.sites {
        if it.stage == HouseStage::Framed {
            add_frame(mesh, &it.house);
        }
        if it.stage.has_walls() {
            continue;
        }
        let Some(first) = it.house.footprint.first() else {
            continue;
        };
        let site = Site::at(*first, f64::from(it.house.base_m));
        let corners = local_corners(&it.house, &site);
        let Some((from, to)) = longest_side(&corners) else {
            continue;
        };
        let count = corners.len().max(1) as f64;
        let sum = (corners.iter()).fold((0.0, 0.0), |sum, at| (sum.0 + at.0, sum.1 + at.1));
        let middle = (sum.0 / count, sum.1 / count);
        let long = hypot(to.0 - from.0, to.1 - from.1).max(1e-6);
        let way = ((to.0 - from.0) / long, (to.1 - from.1) / long);
        let ground = it.house.ground_m.iter().sum::<f32>() / it.house.ground_m.len().max(1) as f32;
        let up = if it.stage == HouseStage::Cleared {
            f64::from(ground)
        } else {
            f64::from(floor_m(&it.house))
        };
        let mut rng = SeededRng::new(it.house.number() ^ it.stage as u64);
        // Somewhere along the house and across it, if that is inside its walls.
        let spot = |along: f64, across: f64| {
            let at = (
                middle.0 + way.0 * along - way.1 * across,
                middle.1 + way.1 * along + way.0 * across,
            );
            holds_point(&corners, at).then_some((at.0, at.1, up))
        };
        let mut stand = |prop: Prop, at: Option<Spot>, turned: f64, color: [u8; 3]| {
            let Some(at) = at else { return };
            let (sin, cos) = (way.1.atan2(way.0) + turned).sin_cos();
            let model = prop.solid(linear(color, 1.0));
            mesh.model(&model, &|[x, y, z]| {
                let (x, y, z) = (f64::from(x), f64::from(y), f64::from(z));
                site.world(at.0 + x * cos + z * sin, at.1 + x * sin - z * cos, at.2 + y)
            });
        };
        let quarter = long * 0.25;
        match it.stage {
            HouseStage::Cleared => {
                stand(Prop::Dumpster, spot(quarter, 0.6), 0.1, SKIP);
                stand(Prop::Wheelbarrow, spot(quarter * 0.2, 1.8), 0.9, SKIP);
                stand(
                    Prop::TrafficCone,
                    spot(quarter * 0.3, -2.0),
                    0.0,
                    [226, 96, 30],
                );
                for (at, size, color) in [
                    (spot(-quarter, 0.0), (2.0, 1.1), RUBBLE),
                    (spot(-quarter * 0.2, -0.8), (1.3, 0.7), EARTH),
                ] {
                    if let Some(at) = at {
                        add_heap(mesh, &site, at, size, linear(color, 1.0), &mut rng);
                    }
                }
            }
            HouseStage::Floored | HouseStage::Framed => {
                stand(Prop::Pallet, spot(quarter, 0.4), 0.0, TIMBER);
                stand(Prop::StepLadder, spot(-quarter, 1.0), 1.1, [196, 198, 200]);
                stand(
                    Prop::Toolbox,
                    spot(-quarter * 0.5, -1.0),
                    0.4,
                    [170, 40, 34],
                );
                // Timber that waits on the pallet and beside it.
                for (layer, across) in (0..4).flat_map(|up| (0..4).map(move |on| (up, on))) {
                    let Some(at) = spot(quarter, 0.4 - 0.33 + f64::from(across) * 0.22) else {
                        continue;
                    };
                    let high = at.2 + 0.17 + f64::from(layer) * 0.055;
                    let end = |by: f64| (at.0 + way.0 * by, at.1 + way.1 * by, high);
                    let aside = (-way.1, way.0);
                    let size = (STUD_M.0, STUD_M.1);
                    let color = linear(TIMBER, 1.0);
                    add_timber(mesh, &site, (end(-1.2), end(1.2)), size, aside, color);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::changes::Changes;
    use crate::mesh::{buildings_mesh_as, buildings_solid};
    use crate::tile::{Label, LabelKind, Place};
    use std::sync::Arc;

    /// Monday, 1 January 2024.
    const FROM: i64 = 19_723;

    fn houses() -> Rebuilding {
        Rebuilding {
            stands_days: 20_000.0,
            takes_days: 400.0,
            ..Rebuilding::default()
        }
    }

    fn lets(houses: Rebuilding, day: i64) -> Changes {
        Changes {
            lets: Some(Arc::new(Lets {
                day,
                houses: Some(houses),
                ..Lets::default()
            })),
            ..Changes::default()
        }
    }

    fn at_stage(stage: HouseStage) -> Changes {
        let everywhere = Some(stage);
        lets(
            Rebuilding {
                everywhere,
                ..houses()
            },
            FROM,
        )
    }

    /// Two houses with room round them beside a street, on a slope.
    fn street() -> BuiltTile {
        let plan = Plan::at(GeoPoint::new(-118.49, 34.01));
        let id = ow_geo::TileId::containing(15, 34.01_f64.to_radians(), (-118.49_f64).to_radians());
        let mut tile = BuiltTile::empty(id);
        for east in [0.0, 30.0] {
            let corners = [(0.0, 0.0), (0.0, 9.0), (14.0, 9.0), (14.0, 0.0)];
            tile.buildings.push(Building {
                footprint: corners
                    .iter()
                    .map(|at| plan.point((east + at.0, at.1)))
                    .collect(),
                base_m: 20.0,
                height_m: 3.4,
                roof: Roof::Hipped,
                roof_height_m: 1.4,
                wall_color: [200, 190, 180],
                roof_color: [120, 120, 120],
                purpose: Purpose::House,
                style: Style::Ranch,
                ground_m: vec![0.0, 0.6, 0.6, 0.0],
                courts: Vec::new(),
                stilts: None,
            });
        }
        let on = |east: f64| RoadPoint {
            point: plan.point((east, -12.0)),
            height_m: 20.0,
        };
        tile.roads.push(Road {
            points: vec![on(-50.0), on(80.0)],
            width_m: 9.0,
            ..Road::default()
        });
        tile
    }

    #[test]
    fn at_first_every_house_is_the_map_s_and_over_the_years_each_goes_through_the_stages() {
        for number in 0..3_000 {
            assert_eq!(houses().now(number, FROM), HouseNow::default());
            assert_eq!(houses().now(number, FROM - 9_000), HouseNow::default());
        }
        for number in 0..6 {
            let mut runs: Vec<(HouseNow, i64)> = Vec::new();
            for day in 0..90_000 {
                let now = houses().now(number, FROM + day);
                match runs.last_mut() {
                    Some((was, days)) if *was == now => *days += 1,
                    _ => runs.push((now, 1)),
                }
            }
            assert!(runs.len() > 12, "{runs:?}");
            for pair in runs.windows(2) {
                let ((was, _), (is, _)) = (pair[0], pair[1]);
                assert_eq!((was.stage as usize + 1) % 6, is.stage as usize);
                let is_next = is.stage == HouseStage::Cleared;
                assert_eq!(is.turn, was.turn + i64::from(is_next), "{runs:?}");
            }
        }
    }

    #[test]
    fn about_one_in_a_hundred_changes_in_a_year_and_a_kept_one_never() {
        let after = |days: i64| {
            let numbers = 0..10_000;
            numbers
                .filter(|number| houses().now(*number, FROM + days) != HouseNow::default())
                .count()
        };
        assert!((60..260).contains(&after(365)), "{}", after(365));
        assert!((1_200..2_600).contains(&after(3_650)), "{}", after(3_650));
        let mut all = houses();
        all.kept.push((7, 1));
        for day in [0, 30_000, 90_000] {
            let now = all.now(7, FROM + day);
            assert_eq!((now.turn, now.stage), (1, HouseStage::Standing));
        }
    }

    #[test]
    fn a_house_keeps_its_place_and_its_ground_through_every_stage() {
        let before = street();
        let mut drawn = Vec::new();
        for stage in HouseStage::ALL {
            let mut tile = street();
            tile.change(&at_stage(stage));
            assert_eq!(tile.buildings.len(), 2, "{stage:?}");
            let house = &tile.buildings[0];
            assert_eq!(house.footprint.is_empty(), stage == HouseStage::Cleared);
            if stage != HouseStage::Cleared {
                assert_eq!(house.number(), before.buildings[0].number());
            }
            assert_eq!(house.roof == Roof::Deck, {
                matches!(stage, HouseStage::Floored | HouseStage::Framed)
            });
            let sites = &tile.changed.rebuilt.sites;
            for site in sites {
                assert!(site.posts().len() >= 3, "{stage:?}: {:?}", site.posts());
            }
            let plan = Plan::at(before.buildings[0].footprint[0]);
            let (number, turn) = tile.house_by(plan.point((7.0, -0.2)), 1.0).unwrap();
            assert_eq!(number, before.buildings[0].number());
            assert_eq!(turn, i64::from(stage == HouseStage::Finishing));
            assert_eq!(tile.house_by(plan.point((7.0, -4.0)), 1.0), None);
            assert_eq!(sites.len(), if stage.is_site() { 2 } else { 0 });
            assert_eq!(tile.barriers.len(), sites.len());
            if stage == HouseStage::Standing || stage == HouseStage::ComingDown {
                assert_eq!(tile.buildings, before.buildings);
            }
            if stage == HouseStage::Finishing {
                assert_ne!(house.style, Style::Plain);
                assert!(house.height_m >= 3.4 && house.height_m < HEIGHT_MOST_M);
            }
            drawn.push(buildings_mesh_as(&tile, &|_| 0).triangle_count());
            // What is seen of a frame is what one runs into.
            let solid = buildings_solid(&tile, &|_| 0);
            let highest = |mesh: &BuiltMesh| {
                let ups = mesh.positions.iter();
                let ecef = ups.map(|at| {
                    let at = mesh.center + ow_math::Vec3::from_array(*at).as_dvec3();
                    ow_geo::Geodetic::from_ecef(at).height_m
                });
                ecef.fold(f64::NEG_INFINITY, f64::max)
            };
            if stage == HouseStage::Framed {
                assert!(highest(&solid) > 20.0 + 3.0, "{}", highest(&solid));
            }
            if stage == HouseStage::Floored {
                // The floor is over the highest ground.
                assert!((house.height_m - 0.78).abs() < 1e-4);
            }
            // The same whoever reads it, and nothing to do again.
            let mut again = street();
            again.change(&at_stage(stage));
            assert_eq!(again, tile);
            assert!(!tile.would_change(&at_stage(stage)));
            assert_eq!(tile.would_change(&Changes::default()), stage.is_site());
        }
        // A frame is the most there is to draw, and still no more than some houses.
        assert!(drawn[4] > drawn[3] && drawn[4] < 8_000, "{drawn:?}");
    }

    #[test]
    fn a_named_house_one_with_a_shop_and_one_without_room_stay() {
        let stays = |change: &dyn Fn(&mut BuiltTile)| {
            let mut tile = street();
            change(&mut tile);
            let before = tile.clone();
            tile.change(&at_stage(HouseStage::Framed));
            tile.buildings[0] == before.buildings[0]
        };
        assert!(!stays(&|_| ()));
        let middle = |tile: &BuiltTile| {
            let plan = Plan::at(tile.buildings[0].footprint[0]);
            plan.point((7.0, 4.0))
        };
        assert!(stays(&|tile| tile.labels.push(Label {
            point: middle(tile),
            height_m: 20.0,
            text: "Some House".to_owned(),
            kind: LabelKind::Landmark,
            rank: 1,
        })));
        assert!(stays(&|tile| tile.places.push(Place {
            building: 0,
            edge: 0,
            along: 0.5,
            floor_m: 20.0,
            kind: 0,
            seed: 1,
            letting: Default::default(),
        })));
        assert!(stays(&|tile| tile.roads[0].width_m = 24.0));
        assert!(stays(&|tile| tile.buildings[0].purpose = Purpose::Flats));
        assert!(stays(&|tile| tile.buildings[0].height_m = 20.0));
        assert!(stays(&|tile| {
            let mut next = tile.buildings[0].clone();
            next.height_m = 5.0;
            tile.buildings.push(next);
        }));
        assert!(stays(&|tile| tile.buildings[0].ground_m[1] = 3.0));
        // Coarser tiles keep the map's.
        assert!(stays(&|tile| {
            tile.id = ow_geo::TileId::containing(13, 0.59, -2.07);
        }));
    }

    #[test]
    fn a_house_somebody_took_from_the_map_is_gone_whatever_became_of_it() {
        let at = street().buildings[0].known_at().unwrap();
        let taken = crate::changes::Taken {
            kind: crate::changes::TakenKind::Building,
            at,
        };
        let mut changes = at_stage(HouseStage::Finishing);
        changes.taken.push(taken);
        let mut tile = street();
        tile.change(&changes);
        assert!(tile.buildings[0].footprint.is_empty());
        assert!(!tile.buildings[1].footprint.is_empty());
        assert!(!tile.would_change(&changes));
    }
}
