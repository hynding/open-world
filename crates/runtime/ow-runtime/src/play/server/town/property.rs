//! Houses that players buy, and what they keep in them.
//!
//! Any house whose front door is drawn is for sale. Whoever owns one rests
//! there, puts away what they carry and takes it out again, and finds a car
//! they left outside where they left it. A house is known by where its door
//! is, so that it is the same one in a save and on a neighbouring server.

use super::flats::HomeKey;
use super::shelves::{NEXT_PAGE, OTHER_USE, PER_PAGE, page_after, page_of};
use super::sleep::Until;
use super::{Panel, REACH_HEIGHT_M, apart, apart_within, is_within};
use crate::ServerContext;
use crate::play::ground::{Open, Opened};
use crate::play::near_tiles::NearTiles;
use crate::play::server::breach::BuildingKey;
use crate::play::server::offered::Sight;
use crate::play::server::{PlayServer, Player};
use ow_agents::compass_words;
use ow_built::{
    DOOR_STEP_M, FlatsInside, GeoPoint, MOST_GARAGE_UP, door_treads, flats_inside, home_deep_m,
    home_parts, home_places, with_garage, with_hall,
};
use ow_destruction::{Condition, MOST_DOOR_STEPS, MOST_OPEN_FLATS, ObjectKey, ObjectKind};
use ow_economy::PropertyRules;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::{Inventory, money_text};
use ow_math::{DVec3, hypot};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::KeptHome;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

/// How often tiles that have come are looked through for doors, in ticks.
const LOOK_EVERY_TICKS: u64 = 20;
/// How far before a front door the ground that must not be over its floor is
/// measured, in metres.
const BEFORE_DOOR_M: f64 = 1.5;
/// How far over the ground the lowest step before a front door may end, in
/// metres: people step up that far.
const STEP_UP_M: f64 = 0.15;
/// About half the width of those steps, and how far from them people stand, in
/// metres.
const STEPS_HALF_WIDE_M: f64 = 0.8;
const STANDS_CLEAR_M: f64 = 0.5;
/// How many metres less deep the rooms of a house may be than most where the
/// ground rises behind it: less than that is no room.
const LESS_DEEP_AT_MOST_M: u32 = 5;
/// A front door is not shut while somebody is within this of it, in metres:
/// they may be inside.
const SHUT_BEYOND_M: f64 = 35.0;
/// Someone who carries on this near their own front door is at home, in
/// metres.
const AT_HOME_WITHIN_M: f64 = 25.0;
/// How near a player front doors are that checks and tools are told of, in metres.
const BELLS_WITHIN_M: f64 = 60.0;
/// The line of the list at the door of a flat that takes the lift, from 0, and that of the list
/// at a street door with halls behind it.
const LIFT_LINE: usize = 2;
const LIFT_LINE_AT_HALLS: usize = 1;
/// How near the door of a flat off a hall somebody has to stand, in metres, and how much nearer
/// what they look at counts than what is at their back.
const FLAT_REACH_M: f64 = 1.7;
pub(super) const LOOKS_AT_M: f64 = 0.6;
/// Two doors nearer than this are the same one, in metres.
const SAME_DOOR_M: f64 = 1.0;
/// How far over the ground the ramp before a garage may end, in metres: wheels go up that far.
const RAMP_STEP_M: f64 = 0.12;

/// A house as it stands on the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct House {
    tile: TileId,
    /// The step before its front door.
    pub(super) door: Geodetic,
    /// Whether it is no house but a flat of a larger building, which is not for sale.
    pub(super) is_flat: bool,
    /// The number of a flat off a hall, and what is written over its door. 0 for a home, or
    /// halls, behind a street door.
    pub(super) flat: u8,
    pub(super) name: u32,
    /// The compass direction the door looks, in radians.
    pub(super) outward_rad: f64,
    /// How much floor it has, in square metres.
    floor_m2: f64,
    /// Which building of its tile it is.
    building: u32,
    /// How much higher its doorway could be, in metres.
    rises_m: f64,
    /// How much higher than its painted door its garage is once it is a room, in the steps the
    /// record of the house has, or that it is none. `None` until the ground there has come.
    garage: Option<Option<u32>>,
    /// How people walk in. `None` until the ground there has come.
    way_in: Option<WayIn>,
}

impl House {
    /// Which building of which tile it is.
    pub(super) fn key(&self) -> BuildingKey {
        (self.tile, self.building)
    }

    /// Which home of which building it is.
    pub(super) fn home_key(&self) -> HomeKey {
        (self.key(), self.flat)
    }

    /// Whether its street door is known to lead into halls with flats off them.
    fn leads_to_halls(&self) -> bool {
        matches!(self.way_in, Some(WayIn::Halls(..)))
    }

    /// A flat off a hall of this building.
    pub(super) fn with_flat(&self, flat: &ow_built::Flat) -> Self {
        Self {
            door: Geodetic::from_ecef(flat.door),
            is_flat: true,
            flat: flat.number,
            name: flat.name,
            outward_rad: flat.outward_rad,
            floor_m2: flat.floor_m2,
            rises_m: 0.0,
            garage: Some(None),
            ..*self
        }
    }
}

/// How people walk into a house.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WayIn {
    /// Up this many steps more than its shut door has, into rooms this many metres less deep
    /// than most.
    Up(u32, u32),
    /// The same, into halls with stairs, a lift and flats off them.
    Halls(u32, u32),
    /// Not at all: it stands on too steep ground.
    None,
}

/// What a player is doing at the door of a house.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::play::server) enum AtHome {
    /// Looking the house over.
    Door,
    /// Putting things away, on this page of what they carry.
    PutAway(usize),
    /// Taking things out, on this page of what is kept there.
    TakeOut(usize),
}

/// The houses near the players and who owns one, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HouseWatch {
    /// The front doors in the tiles that are held: where each is and the
    /// compass direction it looks, in radians.
    pub doors: Vec<(Geodetic, f64)>,
    /// How many houses the players here own.
    pub owned: usize,
    /// How many houses can be walked into.
    pub open: usize,
}

/// The houses of the tiles the session holds.
pub(in crate::play::server) struct Houses {
    pub(in crate::play::server) rules: PropertyRules,
    found: BTreeMap<TileId, Vec<House>>,
    /// The flats off the halls of the buildings that stand open.
    pub(super) flats: BTreeMap<BuildingKey, Vec<House>>,
    /// The buildings that lie in a heap.
    fallen: BTreeSet<(TileId, u32)>,
    ticks: u64,
}

impl Houses {
    pub(in crate::play::server) fn new(rules: PropertyRules) -> Self {
        Self {
            rules,
            found: BTreeMap::new(),
            flats: BTreeMap::new(),
            fallen: BTreeSet::new(),
            ticks: 0,
        }
    }

    /// The houses and buildings of flats, by their street doors.
    pub(super) fn in_street(&self) -> impl Iterator<Item = &House> + '_ {
        self.found.values().flatten()
    }

    /// Whether these tiles have been looked through for doors.
    pub(super) fn are_known(&self, mut tiles: impl Iterator<Item = TileId>) -> bool {
        tiles.all(|tile| self.found.contains_key(&tile))
    }

    /// Has the houses of a tile be looked for again.
    pub(in crate::play::server) fn forget(&mut self, tile: TileId) {
        self.found.remove(&tile);
    }

    /// The houses that have not come down.
    fn standing(&self) -> impl Iterator<Item = &House> + '_ {
        self.standing_in(|_| true)
    }

    /// Those of them in some of the tiles.
    fn standing_in<'a>(
        &'a self,
        is_asked_for: impl Fn(TileId) -> bool + 'a,
    ) -> impl Iterator<Item = &'a House> + 'a {
        let tiles = self
            .found
            .iter()
            .filter(move |(tile, _)| is_asked_for(**tile));
        tiles.flat_map(|(tile, houses)| {
            let houses = houses.iter();
            houses.filter(|house| !self.fallen.contains(&(*tile, house.building)))
        })
    }

    /// Those of them with their front door within so many metres of one of `places`, where `near`
    /// are the tiles round each of these. Only who may be near a tile is asked about its houses.
    fn standing_by(
        &self,
        places: &[Geodetic],
        near: &[NearTiles],
        within_m: f64,
    ) -> impl Iterator<Item = &House> {
        self.found.iter().flat_map(move |(tile, houses)| {
            let there = places.iter().zip(near);
            let there = there.filter(|(_, near)| near.has(*tile));
            let there: Vec<Geodetic> = there.map(|(place, _)| *place).collect();
            let houses = if there.is_empty() {
                &[][..]
            } else {
                houses.as_slice()
            };
            houses.iter().filter(move |house| {
                let mut there = there.iter();
                there.any(|place| is_within(*place, house.door, within_m))
                    && !self.fallen.contains(&(*tile, house.building))
            })
        })
    }

    /// Every house there is: its tile, which building of it it is, and its front door.
    pub(super) fn all(&self) -> impl Iterator<Item = (TileId, u32, Geodetic)> + '_ {
        self.found.iter().flat_map(|(tile, houses)| {
            let houses = houses.iter();
            houses.map(|house| (*tile, house.building, house.door))
        })
    }

    /// The house whose front door is nearest a place and in reach of whoever looks so. A street
    /// door with open halls behind it is none.
    fn near(&self, place: Geodetic, facing_rad: f64) -> Option<House> {
        if self.rules.enabled < 0.5 {
            return None;
        }
        let near = NearTiles::new(place, self.rules.reach_m);
        let in_street = self
            .standing_in(move |tile| near.has(tile))
            .filter(|house| !self.flats.contains_key(&house.key()))
            .filter_map(|house| {
                let away = apart_within(place, house.door, self.rules.reach_m)?;
                Some((house, away))
            })
            .filter(|(_, (_, up))| up.abs() <= REACH_HEIGHT_M)
            .map(|(house, (away_m, _))| (house, away_m));
        let off_halls = self
            .flats
            .values()
            .flatten()
            .filter_map(|flat| Some((flat, counts_as_m(place, facing_rad, flat.door)?)));
        in_street
            .chain(off_halls)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(house, _)| *house)
    }
}

/// How far a door in a hall counts for whoever stands and looks so, in metres: farther when it
/// is at their back. `None` when they do not reach it.
pub(super) fn counts_as_m(place: Geodetic, facing_rad: f64, door: Geodetic) -> Option<f64> {
    let (away_m, up_m) = apart_within(place, door, FLAT_REACH_M)?;
    if up_m.abs() > REACH_HEIGHT_M * 0.5 {
        return None;
    }
    let to = LocalFrame::at(place).to_local(door.to_ecef());
    let ahead = to.x * facing_rad.sin() - to.z * facing_rad.cos();
    let share = ahead / hypot(to.x, to.z).max(1e-3);
    Some(away_m + LOOKS_AT_M * (1.0 - share))
}

/// The place so far before the wall of a house's front door, in metres, as high as its floor.
fn before_door(house: &House, out_m: f64) -> Geodetic {
    let (east, north) = house.outward_rad.sin_cos();
    let frame = LocalFrame::at(house.door);
    super::offset(&frame, east * out_m, north * out_m, house.door.height_m)
}

pub(super) fn door_of_home(home: &KeptHome) -> Geodetic {
    Geodetic::new(home.latitude_rad, home.longitude_rad, home.height_m)
}

fn is_at(home: &KeptHome, door: Geodetic) -> bool {
    apart(door_of_home(home), door).0 < SAME_DOOR_M
}

fn home_at(player: &Player, door: Geodetic) -> Option<&KeptHome> {
    player.homes.iter().find(|home| is_at(home, door))
}

impl PlayServer {
    /// Takes up the doors of the houses in tiles that have come, and forgets
    /// those of tiles that have gone.
    pub(in crate::play::server) fn step_houses(&mut self, context: &mut ServerContext<'_>) {
        self.houses.ticks += 1;
        if self.houses.rules.enabled < 0.5 || !self.houses.ticks.is_multiple_of(LOOK_EVERY_TICKS) {
            return;
        }
        let held: BTreeSet<TileId> = self.ground.built_tiles().map(|tile| tile.id).collect();
        let found = &mut self.houses.found;
        found.retain(|tile, _| held.contains(tile));
        for (tile, worked) in self.ground.built_worked() {
            found.entry(tile.id).or_insert_with(|| {
                let houses = worked.doors.iter().map(|door| (door, false));
                let flats = worked.flats.iter().map(|door| (door, true));
                houses
                    .chain(flats)
                    .map(|(door, is_flat)| House {
                        tile: tile.id,
                        is_flat,
                        flat: 0,
                        name: 0,
                        door: Geodetic::from_degrees(
                            door.point.latitude_deg,
                            door.point.longitude_deg,
                            door.step_m,
                        ),
                        outward_rad: door.outward_rad,
                        floor_m2: door.floor_m2,
                        building: door.building,
                        rises_m: door.rises_m,
                        garage: None,
                        way_in: None,
                    })
                    .collect()
            });
        }
        self.houses.fallen = self.ground.fallen().collect();
        self.open_homes(context);
        context.world.insert_resource(HouseWatch {
            doors: self
                .houses
                .standing()
                .filter(|house| !house.is_flat)
                .map(|house| (house.door, house.outward_rad))
                .collect(),
            owned: self.players.values().map(|player| player.homes.len()).sum(),
            open: self
                .houses
                .found
                .iter()
                .flat_map(|(tile, houses)| houses.iter().map(|house| (*tile, house.building)))
                .filter(|(tile, building)| self.ground.stands_open(*tile, *building))
                .count(),
        });
    }

    /// How many steps the front door of a house must be higher for its floor
    /// to lie over the ground, or that nobody could walk in. Where the ground
    /// rises behind the house its rooms are less deep. `None` while some of
    /// that ground has not come.
    fn steps_to(&self, tile: TileId, house: &House) -> Option<WayIn> {
        let building = self
            .ground
            .built_tile(tile)?
            .buildings
            .get(house.building as usize)?;
        let door = GeoPoint::new(
            house.door.longitude_rad.to_degrees(),
            house.door.latitude_rad.to_degrees(),
        );
        let before = before_door(house, BEFORE_DOOR_M);
        let by_door_m = self
            .ground
            .height_m(before.latitude_rad, before.longitude_rad)?;
        let floor_m = house.door.height_m;
        for less_deep_m in 0..=LESS_DEEP_AT_MOST_M {
            let mut highest_m = by_door_m;
            let mut deep = Condition::AS_BUILT;
            deep.open_door(0, less_deep_m);
            let deep_m = home_deep_m(deep.lost_walls);
            for place in home_places(building, door, house.outward_rad + PI, deep_m) {
                let (latitude, longitude) = (
                    place.latitude_deg.to_radians(),
                    place.longitude_deg.to_radians(),
                );
                highest_m = highest_m.max(self.ground.height_m(latitude, longitude)?);
            }
            let steps = ((highest_m - floor_m) / DOOR_STEP_M).ceil().max(0.0) as u32;
            let rises_m = f64::from(steps) * DOOR_STEP_M;
            if steps > MOST_DOOR_STEPS || rises_m > house.rises_m {
                continue;
            }
            // Its steps have to come down to the ground.
            if self.foot_of_steps(house, steps)?.is_some() {
                return Some(WayIn::Up(steps, less_deep_m));
            }
        }
        Some(WayIn::None)
    }

    /// How many steps the street door of a building of flats must be higher for the halls behind
    /// it to lie over the ground, with the same for how deep its flats are, or that there is no
    /// room for halls. `None` while some of that ground has not come.
    fn halls_of(&self, tile: TileId, house: &House) -> Option<WayIn> {
        let built = self.ground.built_tile(tile)?;
        let before = before_door(house, BEFORE_DOOR_M);
        let by_door_m = self
            .ground
            .height_m(before.latitude_rad, before.longitude_rad)?;
        for less_deep_m in 0..=LESS_DEEP_AT_MOST_M {
            let mut steps = ((by_door_m - house.door.height_m) / DOOR_STEP_M)
                .ceil()
                .max(0.0) as u32;
            while steps <= MOST_DOOR_STEPS && f64::from(steps) * DOOR_STEP_M <= house.rises_m {
                let mut open = Condition::AS_BUILT;
                open.open_door(steps, less_deep_m);
                let inside = flats_inside(built, house.building, with_hall(open.lost_walls, &[]));
                let Some(inside) = inside else {
                    // Its lowest storey may be too high for stairs with its door so low.
                    steps += 1;
                    continue;
                };
                let under_m = self.under_ground_m(&inside)?;
                if under_m > 0.0 {
                    steps += (under_m / DOOR_STEP_M).ceil().max(1.0) as u32;
                    continue;
                }
                // Its steps have to come down to the ground.
                if self.foot_of_steps(house, steps)?.is_some() {
                    return Some(WayIn::Halls(steps, less_deep_m));
                }
                break;
            }
        }
        Some(WayIn::None)
    }

    /// How far the lowest storey of a building of flats lies under the ground where it does most,
    /// in metres, or 0. `None` while some of that ground has not come.
    fn under_ground_m(&self, inside: &FlatsInside) -> Option<f64> {
        let mut under_m: f64 = 0.0;
        for at in &inside.ground {
            let at = Geodetic::from_ecef(*at);
            let ground_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
            under_m = under_m.max(ground_m - at.height_m);
        }
        Some(under_m)
    }

    /// How people walk into a house or a building of flats. `None` while some of the ground
    /// there has not come.
    fn way_into(&self, house: &House) -> Option<WayIn> {
        if house.is_flat {
            let halls = self.halls_of(house.tile, house)?;
            if halls != WayIn::None {
                return Some(halls);
            }
        }
        self.steps_to(house.tile, house)
    }

    /// How much higher than its painted door the garage of a house whose door stands open so
    /// has to be to lie over the ground, with a ramp that comes down to that, or that it is no
    /// room to drive into. `None` while some of that ground has not come.
    fn garage_of(&self, tile: TileId, house: &House, record: u64) -> Option<Option<u32>> {
        let built = self.ground.built_tile(tile)?;
        // How far a place is over the ground, in metres.
        let over_m = |at: &DVec3| {
            let at = Geodetic::from_ecef(*at);
            let ground_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
            Some(at.height_m - ground_m)
        };
        for up in 0..=MOST_GARAGE_UP {
            let parts = home_parts(built, house.building, with_garage(record, up), 0);
            let Some(garage) = parts.and_then(|parts| parts.garage) else {
                // It has none, or there is no room under its roof so high up.
                return Some(None);
            };
            let mut is_over = true;
            for at in &garage.floor {
                is_over &= over_m(at)? >= 0.0;
            }
            if !is_over {
                continue;
            }
            for at in &garage.ramp {
                if over_m(at)? <= RAMP_STEP_M {
                    return Some(Some(up));
                }
            }
        }
        Some(None)
    }

    /// How far before the wall the steps to a front door so many steps up end on the ground, in
    /// metres, with 0 at the wall: `Some(None)` where they hang over it. `None` while some of
    /// that ground has not come.
    fn foot_of_steps(&self, house: &House, steps: u32) -> Option<Option<f64>> {
        let floor_m = house.door.height_m + f64::from(steps) * DOOR_STEP_M;
        for (out_m, down_m) in door_treads(steps) {
            let at = before_door(house, out_m);
            let ground_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
            if floor_m - down_m <= ground_m + STEP_UP_M {
                return Some(Some(out_m));
            }
        }
        Some(None)
    }

    /// Has whoever stands where the steps to a front door are about to be stand before them.
    fn clear_steps(&mut self, house: &House, steps: u32) {
        let Some(Some(foot_m)) = self.foot_of_steps(house, steps) else {
            return;
        };
        let floor_m = house.door.height_m + f64::from(steps) * DOOR_STEP_M;
        let frame = LocalFrame::at(house.door);
        let (out_east, out_north) = house.outward_rad.sin_cos();
        let ground = &self.ground;
        for player in self.players.values_mut() {
            if player.driving.is_some() || player.riding.is_some() || player.air.is_some() {
                continue;
            }
            let at = frame.to_local(player.place.to_ecef());
            let out_m = at.x * out_east - at.z * out_north;
            let aside_m = at.x * out_north + at.z * out_east;
            let is_by_them = (0.0..foot_m + STANDS_CLEAR_M).contains(&out_m)
                && aside_m.abs() < STEPS_HALF_WIDE_M + STANDS_CLEAR_M;
            // The step over them, or the one at the foot for whoever is just before it.
            let step_m = door_treads(steps)
                .find(|(end_m, _)| *end_m + STANDS_CLEAR_M > out_m)
                .map_or(0.0, |(_, down_m)| floor_m - down_m + DOOR_STEP_M);
            if !is_by_them || step_m <= player.place.height_m + STEP_UP_M {
                continue;
            }
            let to = before_door(house, foot_m + STANDS_CLEAR_M);
            if let Some(height_m) = ground.height_m(to.latitude_rad, to.longitude_rad) {
                player.place = Geodetic { height_m, ..to };
                player.put_by_steps = Some(player.place);
            }
        }
    }

    /// Opens the front doors of the houses that players own, and shuts those
    /// of the others once nobody is near.
    fn open_homes(&mut self, context: &mut ServerContext<'_>) {
        let owned: Vec<Geodetic> = self
            .players
            .values()
            .flat_map(|player| &player.homes)
            .chain(self.parked.values().flat_map(|parked| &parked.homes))
            .map(door_of_home)
            .collect();
        let visited: BTreeSet<HomeKey> = self.households.open_homes().collect();
        let mut open: BTreeMap<TileId, Open> = BTreeMap::new();
        let mut found = std::mem::take(&mut self.houses.found);
        for (tile, houses) in &mut found {
            for house in houses {
                let key = ObjectKey::new(ObjectKind::Building, house.building);
                let mut condition = self.damage.book.condition(*tile, key);
                let stands = condition.door_steps().zip(condition.less_deep_m());
                let garage_stands = condition.garage_up();
                let flats_stand = condition.hall_flats();
                let mut doors = owned.iter();
                let is_owned = doors.any(|door| apart(*door, house.door).0 < SAME_DOOR_M);
                let is_visited = !is_owned
                    && (visited.contains(&house.home_key()) || self.blocks.is_asked(house.key()));
                if !is_owned && !is_visited && stands.is_none() {
                    continue;
                }
                if house.way_in.is_none() {
                    house.way_in = self.way_into(house);
                }
                // Nobody is shut in.
                let stays = is_owned
                    || is_visited
                    || self
                        .players
                        .values()
                        .map(|player| player.place)
                        .chain(self.town.officers_inside())
                        .any(|at| apart(at, house.door).0 < SHUT_BEYOND_M);
                let wanted = match house.way_in {
                    _ if !stays => None,
                    Some(WayIn::Up(steps, less_deep_m) | WayIn::Halls(steps, less_deep_m)) => {
                        Some((steps, less_deep_m))
                    }
                    Some(WayIn::None) => None,
                    None => stands,
                };
                let flats = match house.way_in {
                    _ if wanted.is_none() => None,
                    Some(WayIn::Halls(..)) => {
                        Some(self.flats_to_open(house.key(), &visited, flats_stand))
                    }
                    None => flats_stand,
                    _ => None,
                };
                let mut garage = None;
                if let Some((steps, less_deep_m)) = wanted {
                    let mut door = Condition::AS_BUILT;
                    door.open_door(steps, less_deep_m);
                    // The garages of other people stay shut.
                    if is_visited || house.is_flat {
                        house.garage = garage_stands.is_none().then_some(None);
                    }
                    if house.garage.is_none() {
                        house.garage = self.garage_of(*tile, house, door.lost_walls);
                    }
                    garage = house.garage.unwrap_or(garage_stands);
                    door.set_garage(garage);
                    if let Some(flats) = flats {
                        door.open_hall(flats);
                    }
                    let open = open.entry(*tile).or_default();
                    open.push(Opened {
                        building: house.building,
                        record: door.lost_walls,
                        ..Opened::default()
                    });
                }
                if wanted == stands && garage == garage_stands && flats == flats_stand {
                    continue;
                }
                condition.shut_door();
                condition.set_garage(garage);
                if let Some((steps, less_deep_m)) = wanted {
                    condition.open_door(steps, less_deep_m);
                }
                if let Some(flats) = flats {
                    condition.open_hall(flats);
                }
                if wanted.is_some() && stands.is_none() {
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        if is_owned {
                            "the front door of a player's house stands open"
                        } else if flats.is_some() {
                            "the street door of a building of flats stands open"
                        } else {
                            "the front door of somebody's home stands open"
                        },
                    );
                }
                self.damage.book.set(*tile, key, condition);
                if let Some((steps, _)) = wanted.filter(|_| stands.is_none()) {
                    self.clear_steps(house, steps);
                }
            }
        }
        self.houses.found = found;
        self.blocks.note_asked();
        self.ground.stand_open(open);
    }

    /// The numbers of the flats of a building that are to stand open: those that are visited, and
    /// those that somebody who plays is in.
    fn flats_to_open(
        &self,
        key: BuildingKey,
        visited: &BTreeSet<HomeKey>,
        stand: Option<[u8; MOST_OPEN_FLATS]>,
    ) -> [u8; MOST_OPEN_FLATS] {
        let mut flats = [0; MOST_OPEN_FLATS];
        let stand = stand.unwrap_or_default();
        let stay = stand.into_iter().filter(|flat| {
            *flat != 0 && (visited.contains(&(key, *flat)) || self.is_somebody_in((key, *flat)))
        });
        let more = visited
            .iter()
            .filter(|(building, flat)| *building == key && *flat != 0 && !stand.contains(flat));
        // Those that stand open keep their places, so that the record changes no more than it has
        // to.
        for (slot, flat) in flats
            .iter_mut()
            .zip(stay.chain(more.map(|(_, flat)| *flat)))
        {
            *slot = flat;
        }
        flats
    }

    /// Whether one more flat of the building of a home may stand open, or this one does. A home
    /// behind a street door always may.
    pub(super) fn block_has_room(&self, (building, flat): HomeKey) -> bool {
        let key = ObjectKey::new(ObjectKind::Building, building.1);
        let stand = self.damage.book.condition(building.0, key).hall_flats();
        let known = self.households.open_homes();
        let mut open: BTreeSet<u8> = known
            .filter(|(other, _)| *other == building)
            .map(|(_, flat)| flat)
            .collect();
        open.extend(stand.into_iter().flatten());
        open.remove(&0);
        flat == 0 || open.contains(&flat) || open.len() < MOST_OPEN_FLATS
    }

    fn house_of(&self, (tile, building): BuildingKey) -> Option<&House> {
        let mut houses = self.houses.found.get(&tile)?.iter();
        houses.find(|house| house.building == building)
    }

    /// The front door of a house and the compass direction out of it, in radians.
    pub(in crate::play::server) fn house_door(&self, key: BuildingKey) -> Option<(Geodetic, f64)> {
        self.door_of(key).filter(|_| !self.is_a_flat(key))
    }

    /// The same for a house or the flat of a building.
    pub(super) fn door_of(&self, key: BuildingKey) -> Option<(Geodetic, f64)> {
        let house = self.house_of(key)?;
        Some((house.door, house.outward_rad))
    }

    /// Whether what a building has a front door to is a flat.
    pub(super) fn is_a_flat(&self, key: BuildingKey) -> bool {
        self.house_of(key).is_some_and(|house| house.is_flat)
    }

    /// Whether people could walk into a home once its door stood open.
    pub(super) fn can_walk_in(&mut self, (key, flat): HomeKey) -> bool {
        if flat != 0 {
            return self.houses.flats.contains_key(&key);
        }
        let Some(house) = self.house_of(key).copied() else {
            return false;
        };
        let way_in = house.way_in.or_else(|| self.way_into(&house));
        let houses = self.houses.found.get_mut(&key.0).into_iter().flatten();
        for known in houses.filter(|known| known.building == key.1) {
            known.way_in = way_in;
        }
        matches!(way_in, Some(WayIn::Up(..) | WayIn::Halls(..)))
    }

    /// The homes with a bell near the players that are nobody's who plays.
    pub(super) fn bells_near(&self) -> Vec<House> {
        let places: Vec<Geodetic> = self.players.values().map(|player| player.place).collect();
        let tiles: Vec<NearTiles> = places
            .iter()
            .map(|place| NearTiles::new(*place, BELLS_WITHIN_M))
            .collect();
        let is_near = |house: &&House| {
            let mut players = places.iter();
            players.any(|place| is_within(*place, house.door, BELLS_WITHIN_M))
        };
        let flats = self.houses.flats.values().flatten().filter(is_near);
        let in_street = (self.houses.standing_by(&places, &tiles, BELLS_WITHIN_M))
            .filter(|house| !self.houses.flats.contains_key(&house.key()));
        in_street
            .chain(flats)
            .filter(|house| !self.is_owned(house.door))
            .copied()
            .collect()
    }

    /// Whether somebody who plays here, or will be back soon, owns the house with this door.
    pub(in crate::play::server) fn is_owned(&self, door: Geodetic) -> bool {
        self.players
            .values()
            .flat_map(|player| &player.homes)
            .chain(self.parked.values().flat_map(|parked| &parked.homes))
            .any(|home| is_at(home, door))
    }

    /// Whether a place, in Earth-centred metres, is by the house of someone
    /// who plays here or will be back soon.
    pub(in crate::play::server) fn is_by_a_home(&self, at: ow_math::DVec3) -> bool {
        let within_m = self.houses.rules.keeps_cars_m;
        self.players
            .values()
            .flat_map(|player| &player.homes)
            .chain(self.parked.values().flat_map(|parked| &parked.homes))
            .any(|home| door_of_home(home).to_ecef().distance(at) <= within_m)
    }

    /// Whether a player is where the rooms of a player's house may be.
    pub(in crate::play::server) fn is_in_a_home(&self, peer: PeerId) -> bool {
        let Some(at) = self.players.get(&peer).map(|player| player.place) else {
            return false;
        };
        self.players
            .values()
            .flat_map(|player| &player.homes)
            .chain(self.parked.values().flat_map(|parked| &parked.homes))
            .any(|home| apart(door_of_home(home), at).0 <= AT_HOME_WITHIN_M)
    }

    /// Whether a player is where the halls of a building of flats stood open, by its record.
    pub(in crate::play::server) fn is_in_open_flats(&self, peer: PeerId) -> bool {
        let Some(at) = self.players.get(&peer).map(|player| player.place) else {
            return false;
        };
        let mut near = self.houses.in_street().filter(|house| house.is_flat);
        near.any(|house| {
            let key = ObjectKey::new(ObjectKind::Building, house.building);
            apart(house.door, at).0 <= AT_HOME_WITHIN_M
                && (self.damage.book.condition(house.tile, key).hall_flats()).is_some()
        })
    }

    /// Whether the session is carried on from a save made at home.
    pub(in crate::play::server) fn starts_at_home(&self) -> bool {
        self.config.load.as_ref().is_some_and(|save| {
            save.homes
                .iter()
                .any(|home| apart(door_of_home(home), self.config.start).0 <= AT_HOME_WITHIN_M)
        })
    }

    /// Whether anyone but this player owns the house with this door.
    fn is_someone_elses(&self, peer: PeerId, door: Geodetic) -> bool {
        self.players
            .iter()
            .filter(|(other, _)| **other != peer)
            .flat_map(|(_, player)| &player.homes)
            .chain(self.parked.values().flat_map(|parked| &parked.homes))
            .any(|home| is_at(home, door))
    }

    /// The house, or the flat off a hall, whose door a player stands at.
    fn house_near(&self, player: &Player) -> Option<House> {
        let facing_rad = player.character.facing_rad;
        self.houses.near(player.place, facing_rad)
    }

    /// What the use control would do at the door of a house.
    pub(super) fn house_prompt(&self, player: &Player) -> Option<String> {
        let house = self.house_near(player)?;
        Some(if home_at(player, house.door).is_some() {
            "Press E to rest, sleep, store things or sell the house".to_owned()
        } else if house.is_flat {
            // Without bells there is nothing to do there.
            let has_bell = !self.bell_lines(&house).is_empty();
            return has_bell.then(|| match house.flat {
                0 => "Press E at the door of these flats".to_owned(),
                _ => format!("Press E at the door of flat {}", house.name),
            });
        } else {
            "Press E to look this house over".to_owned()
        })
    }

    /// The front door those words are about.
    pub(in crate::play::server) fn house_sight(&self, player: &Player) -> Option<Sight> {
        let house = self.house_near(player)?;
        Some(Sight::door(house.door, house.outward_rad))
    }

    /// Whether a player stands at the front door of a flat whose people can be rung for.
    /// A lift behind the same door is then a line of the list there.
    pub(in crate::play::server) fn has_flat_bells(&self, player: &Player) -> bool {
        self.house_near(player)
            .is_some_and(|house| house.is_flat && !self.bell_lines(&house).is_empty())
    }

    /// The use control at the door of a house. Returns whether the press was
    /// used up.
    pub(super) fn use_house(&mut self, peer: PeerId) -> bool {
        let player = self.players.get(&peer);
        let Some(mut house) = player.and_then(|player| self.house_near(player)) else {
            return false;
        };
        if house.is_flat && self.bell_lines(&house).is_empty() {
            return false;
        }
        if house.is_flat && house.flat == 0 {
            // Whether there are halls behind it says what can be done here.
            let _ = self.can_walk_in(house.home_key());
            house = self.house_of(house.key()).copied().unwrap_or(house);
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        player.panel = Panel::House {
            house,
            doing: AtHome::Door,
            said: String::new(),
        };
        true
    }

    /// Whether a player still stands where they can use a house.
    pub(super) fn is_at_house(player: &Player, house: &House, rules: &PropertyRules) -> bool {
        let (away_m, up_m) = apart(player.place, house.door);
        let was_put = |place: Geodetic| apart(player.place, place).0 <= STANDS_CLEAR_M;
        (away_m <= rules.reach_m + 1.0 && (house.flat == 0 || up_m.abs() <= REACH_HEIGHT_M))
            || (house.flat == 0 && player.put_by_steps.is_some_and(was_put))
    }

    /// The lines a player sees at the door of a house.
    pub(super) fn house_lines(
        &self,
        player: &Player,
        house: &House,
        doing: AtHome,
        said: &str,
    ) -> Vec<String> {
        let rules = &self.houses.rules;
        let money = money_text(player.inventory.money_cents);
        let floor = format!("{:.0} square metres", house.floor_m2);
        let Some(home) = home_at(player, house.door) else {
            if house.is_flat {
                let heading = match house.flat {
                    0 if house.leads_to_halls() => "The street door of these flats.".to_owned(),
                    0 => "The front door of a flat on the ground floor.".to_owned(),
                    _ => format!("The front door of flat {}.", house.name),
                };
                let mut lines = vec![heading];
                lines.extend((!said.is_empty()).then(|| said.to_owned()));
                let lift = if house.leads_to_halls() && house.flat == 0 {
                    lines.push("1 Go in".to_owned());
                    LIFT_LINE_AT_HALLS
                } else {
                    lines.extend(self.bell_lines(house));
                    LIFT_LINE
                };
                let up = self.lift_line(player).filter(|_| house.flat == 0);
                lines.extend(up.map(|line| format!("{} {line}", lift + 1)));
                lines.push("0 Leave".to_owned());
                return lines;
            }
            let price = rules.price_cents(house.floor_m2);
            let mut lines = vec![format!("A house of {floor}. You have {money}.")];
            if !said.is_empty() {
                lines.push(said.to_owned());
            }
            let cannot = if player.inventory.money_cents < price {
                " (you cannot pay)"
            } else {
                ""
            };
            lines.push(format!("1 Buy it: {}{cannot}", money_text(price)));
            lines.extend(self.bell_lines(house));
            lines.push("0 Leave".to_owned());
            return lines;
        };
        let names = |stacks: Vec<(&str, u32)>| -> Vec<String> {
            stacks
                .into_iter()
                .map(|(item, count)| {
                    let name = self.name_of(item);
                    if count > 1 {
                        format!("{name}, {count} of them")
                    } else {
                        name.to_owned()
                    }
                })
                .collect()
        };
        let stored_kg = self.store_of(home).mass_kg(&self.town.catalogue);
        let holds = format!("It holds {stored_kg:.1} of {:.0} kg.", rules.stores_kg);
        let carried = || {
            names(
                player
                    .inventory
                    .stacks()
                    .iter()
                    .map(|stack| (stack.item.as_str(), stack.count))
                    .collect(),
            )
        };
        let kept = || {
            names(
                home.stored
                    .iter()
                    .map(|(item, count)| (item.as_str(), *count))
                    .collect(),
            )
        };
        let (heading, listed, other) = match doing {
            AtHome::Door => {
                let mut lines = vec![
                    format!("Your house, {floor}. You have {money}."),
                    if said.is_empty() {
                        holds
                    } else {
                        said.to_owned()
                    },
                    "1 Rest".to_owned(),
                    "2 Put something away".to_owned(),
                    "3 Take something out".to_owned(),
                    format!(
                        "4 Sell the house: {}",
                        money_text(rules.sells_for_cents(home.paid_cents))
                    ),
                ];
                lines.extend(self.sleep_lines());
                lines.push("0 Leave".to_owned());
                return lines;
            }
            AtHome::PutAway(page) => (
                "What will you put away?",
                page_of(&carried(), page),
                "9 Take something out",
            ),
            AtHome::TakeOut(page) => (
                "What will you take out?",
                page_of(&kept(), page),
                "9 Put something away",
            ),
        };
        let mut lines = vec![
            holds,
            if said.is_empty() {
                heading.to_owned()
            } else {
                said.to_owned()
            },
        ];
        lines.extend(listed);
        lines.push(other.to_owned());
        lines.push("0 Leave".to_owned());
        lines
    }

    /// What is kept in a house, as something that can be weighed. What the
    /// catalogue does not know stays in the house and weighs nothing.
    fn store_of(&self, home: &KeptHome) -> Inventory {
        let mut store = Inventory::new(0, f64::INFINITY);
        for (item, count) in &home.stored {
            let _ = store.add(item, *count, &self.town.catalogue);
        }
        store
    }

    /// Acts on a line chosen at the door of a house.
    pub(super) fn choose_at_house(
        &mut self,
        peer: PeerId,
        (house, doing): (House, AtHome),
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let home = home_at(player, house.door);
        let listed = match doing {
            AtHome::Door => 0,
            AtHome::PutAway(_) => player.inventory.stacks().len(),
            AtHome::TakeOut(_) => home.map_or(0, |home| home.stored.len()),
        };
        let owned = home.is_some();
        let (doing, said) = match (doing, line) {
            (AtHome::Door, 0) if !owned && !house.is_flat => {
                (doing, self.buy_house(peer, &house, context))
            }
            (AtHome::Door, 0) if house.flat == 0 && house.leads_to_halls() => {
                self.go_into_block(peer, house.key());
                return;
            }
            (AtHome::Door, line)
                if house.is_flat
                    && house.flat == 0
                    && line
                        == if house.leads_to_halls() {
                            LIFT_LINE_AT_HALLS
                        } else {
                            LIFT_LINE
                        } =>
            {
                if self.ride_up(peer)
                    && let Some(player) = self.players.get_mut(&peer)
                {
                    player.panel = Panel::Closed;
                }
                return;
            }
            (AtHome::Door, 0..=2) if !owned && !(house.flat == 0 && house.leads_to_halls()) => {
                let line = line - usize::from(!house.is_flat);
                match self.choose_at_bell(peer, &house, line, context) {
                    Some(said) => (doing, said),
                    None => return,
                }
            }
            _ if !owned => return,
            (AtHome::Door, 0) => (doing, self.rest_at_home(peer)),
            (AtHome::Door, 1) => (AtHome::PutAway(0), String::new()),
            (AtHome::Door, 2) => (AtHome::TakeOut(0), String::new()),
            (AtHome::Door, 3) => (doing, self.sell_house(peer, &house, context)),
            (AtHome::Door, 4 | 5) if self.has_nights() => {
                let until = if line == 4 {
                    Until::Morning
                } else {
                    Until::Evening
                };
                match self.falls_asleep(peer, until, self.bed_behind(house.door)) {
                    Some(cannot) => (doing, cannot),
                    None => return,
                }
            }
            (AtHome::PutAway(page), NEXT_PAGE) if listed > PER_PAGE => {
                (AtHome::PutAway(page_after(page, listed)), String::new())
            }
            (AtHome::TakeOut(page), NEXT_PAGE) if listed > PER_PAGE => {
                (AtHome::TakeOut(page_after(page, listed)), String::new())
            }
            (AtHome::PutAway(_), OTHER_USE) => (AtHome::TakeOut(0), String::new()),
            (AtHome::TakeOut(_), OTHER_USE) => (AtHome::PutAway(0), String::new()),
            // The last of a page leaves a shorter list.
            (AtHome::PutAway(page), line) if line < PER_PAGE => {
                let chosen = page * PER_PAGE + line;
                let said = self.put_away(peer, house.door, chosen);
                let page = if chosen + 1 < listed || line > 0 {
                    page
                } else {
                    0
                };
                (AtHome::PutAway(page), said)
            }
            (AtHome::TakeOut(page), line) if line < PER_PAGE => {
                let chosen = page * PER_PAGE + line;
                let said = self.take_back(peer, house.door, chosen);
                let page = if chosen + 1 < listed || line > 0 {
                    page
                } else {
                    0
                };
                (AtHome::TakeOut(page), said)
            }
            _ => return,
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::House { house, doing, said };
        }
    }

    fn buy_house(
        &mut self,
        peer: PeerId,
        house: &House,
        context: &mut ServerContext<'_>,
    ) -> String {
        if self.is_someone_elses(peer, house.door) {
            return "It is somebody's home already.".to_owned();
        }
        let rules = self.houses.rules;
        let price = rules.price_cents(house.floor_m2);
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        if player.homes.len() as f64 >= rules.most {
            return "You own as many houses as anyone may.".to_owned();
        }
        if player.inventory.pay(price).is_err() {
            return "You cannot pay for it yet.".to_owned();
        }
        player.homes.push(KeptHome {
            latitude_rad: house.door.latitude_rad,
            longitude_rad: house.door.longitude_rad,
            height_m: house.door.height_m,
            paid_cents: price,
            stored: Vec::new(),
        });
        self.moves_out(house.home_key());
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player bought a house for {}", money_text(price)),
        );
        "It is yours. Welcome home.".to_owned()
    }

    fn sell_house(
        &mut self,
        peer: PeerId,
        house: &House,
        context: &mut ServerContext<'_>,
    ) -> String {
        let rules = self.houses.rules;
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        let Some(index) = player.homes.iter().position(|home| is_at(home, house.door)) else {
            return String::new();
        };
        if !player.homes[index].stored.is_empty() {
            return "Take your things out first.".to_owned();
        }
        let home = player.homes.remove(index);
        let back = rules.sells_for_cents(home.paid_cents);
        player.inventory.money_cents = player.inventory.money_cents.saturating_add(back);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player sold a house for {}", money_text(back)),
        );
        format!("Sold for {}.", money_text(back))
    }

    /// A rest at home puts right whatever hurts.
    fn rest_at_home(&mut self, peer: PeerId) -> String {
        self.rest_up(peer);
        "You sit down for a while, and feel as good as new.".to_owned()
    }

    /// Puts all of one kind of thing away.
    fn put_away(&mut self, peer: PeerId, door: Geodetic, chosen: usize) -> String {
        let Some(player) = self.players.get(&peer) else {
            return String::new();
        };
        let (Some(home), Some(stack)) = (
            home_at(player, door),
            player.inventory.stacks().get(chosen).cloned(),
        ) else {
            return String::new();
        };
        if player.keeps_lent(&stack.item) {
            return crate::play::server::practice::ONLY_LENT.to_owned();
        }
        let name = self.name_of(&stack.item).to_owned();
        let mut store = self.store_of(home);
        store.capacity_kg = self.houses.rules.stores_kg;
        if store
            .add(&stack.item, stack.count, &self.town.catalogue)
            .is_err()
        {
            return format!("{name}: there is no room for that.");
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        if player.inventory.remove(&stack.item, stack.count).is_err() {
            return String::new();
        }
        if let Some(home) = player.homes.iter_mut().find(|home| is_at(home, door)) {
            match home.stored.iter_mut().find(|(item, _)| *item == stack.item) {
                Some((_, count)) => *count = count.saturating_add(stack.count),
                None => home.stored.push((stack.item, stack.count)),
            }
        }
        format!("{name}: put away.")
    }

    /// Takes all of one kind of thing out.
    fn take_back(&mut self, peer: PeerId, door: Geodetic, chosen: usize) -> String {
        let taken = self
            .players
            .get(&peer)
            .and_then(|player| home_at(player, door))
            .and_then(|home| home.stored.get(chosen).cloned());
        let Some((item, count)) = taken else {
            return String::new();
        };
        let name = self.name_of(&item).to_owned();
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        if player
            .inventory
            .add(&item, count, &self.town.catalogue)
            .is_err()
        {
            return format!("{name}: you cannot carry that as well.");
        }
        if let Some(home) = player.homes.iter_mut().find(|home| is_at(home, door)) {
            home.stored.retain(|(other, _)| *other != item);
        }
        format!("{name}: you have it with you.")
    }

    /// Where the nearest of a player's houses is, in words, if they own one.
    pub(super) fn way_home(player: &Player) -> Option<String> {
        let frame = LocalFrame::at(player.place);
        player
            .homes
            .iter()
            .map(|home| {
                let local = frame.to_local(door_of_home(home).to_ecef());
                (hypot(local.x, local.z), local.x.atan2(-local.z))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(far_m, bearing_rad)| {
                let far = if far_m < 1_000.0 {
                    format!("{:.0} m", (far_m / 10.0).round() * 10.0)
                } else {
                    format!("{:.1} km", far_m / 1_000.0)
                };
                format!(
                    "Your house is {far} {} of here.",
                    compass_words(bearing_rad)
                )
            })
    }
}
