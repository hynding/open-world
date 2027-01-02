//! The built world: what people put on the ground, and what grows there.
//!
//! A built tile lists the buildings, roads, trees and place labels whose
//! anchor falls inside one quadtree tile. It holds meaning, not triangles: a
//! footprint and a height, a centre line and a width. The meshes are made
//! from that when the tile loads, so the same tile can be drawn in different
//! styles and stays small on the wire.
//!
//! Heights are metres above the ellipsoid and are baked by whoever writes
//! the tile, from the same ground the terrain tiles hold, so that nothing
//! floats or sinks.

mod approach;
mod awnings;
mod barrier;
mod bays;
mod bike_lane;
mod billboard;
mod bridge;
mod burials;
mod car_park;
mod car_park_gate;
mod car_ramps;
mod ceilings;
mod changes;
mod cladding;
mod collection;
mod corners;
mod court;
mod covering;
mod display;
mod dock_things;
mod docks;
mod drains;
mod dressing;
mod entrance;
mod escalator;
mod facade;
mod finish;
mod fittings;
mod flats;
mod foot_shade;
mod forecourt;
mod garage;
mod garden;
mod glass;
mod golf;
mod goods;
mod grounds;
mod grove;
mod hall;
mod hedge;
mod hillside;
mod holes;
mod home;
mod house_number;
mod household;
mod interior;
mod islands;
mod ladder;
mod lawns;
mod leaves;
mod lettering;
mod letting;
mod lights;
mod machines;
mod manholes;
mod mesh;
mod mural;
mod nearby;
mod notices;
mod on_tops;
mod outdoors;
mod own_walls;
mod pads;
mod paint;
mod parking;
mod piles;
mod playground;
mod prune;
mod put_down;
mod raised_ways;
mod rebuilding;
mod rings;
mod roof;
mod roof_things;
mod room;
mod ruin;
mod runoff;
mod shine;
mod shop_doors;
mod shopfront;
mod solar;
mod solar_tables;
mod solid;
mod span;
mod species;
mod speed_sign;
mod steps;
mod stock;
mod street_room;
mod street_sign;
mod style;
mod sun_roof;
mod supply;
mod tall_walls;
mod terrace;
mod tile;
mod tree;
mod trim;
mod turn_lanes;
mod uses;
mod verge;
mod wares;
mod wings;
mod works;
mod worn;
mod yards;

pub use approach::{
    Frontages, PavedWay, WayKind, add_porches, front_paths, front_paths_of_houses, frontages,
    paved_ways,
};
pub use awnings::Awnings;
pub use barrier::{
    Panel, RAIL_DEEP_M, barriers_mesh, barriers_mesh_as, is_of_a_line, panels, timber_poles,
};
pub use bays::{BAY_DEEP_M, BAYS_ASIDE_M, BAYS_HIGH_M, StationBay, station_bays};
pub use billboard::lit_billboards;
#[cfg(test)]
pub(crate) use bridge::deck_height_m;
pub use bridge::{bridges_mesh, deck_half_width_m};
pub use burials::{BURIAL_SQUARE_M, BurialSquare, Burials, Headstone};
pub use car_park::{AircraftStand, aircraft_stands, paved_areas};
pub use car_park_gate::{CarParkGate, car_park_gates, car_park_gates_in};
pub use car_ramps::lay_car_ramps;
pub use changes::{
    Added, BadChanges, Changed, Changes, Inside, Listed, MOST_CORNERS, MOST_INSIDE, MapThing,
    OUTLINE_REACHES_M, Shell, Taken, TakenKind,
};
pub use cladding::{CladdingPicture, cladding_picture};
pub use collection::{
    BINS_APART_M, KerbBins, WHEELED_BIN_M, kerb_bins, kerb_bins_before, kerb_bins_in,
};
pub use court::{Court, Planned, SEAM_M, stand_round};
pub use display::{Goods, Sells, add_displays};
pub use dock_things::{DockThing, dock_things, floats};
pub use docks::{
    BerthedBoat, BoatPiece, OpenBoat, berthed_boats, boat_under_way, dock_piles, docks_mesh,
    docks_solid, has_docks, is_a_boat, is_under_dock, moored_masts, open_boat, open_boat_in_pieces,
};
pub use drains::{
    CHAMBER_HIGH_M, CHAMBER_M, DRAIN_HIGH_M, DRAIN_WIDE_M, Drains, Leg, Shaft, WALKS_OFF_WALL_M,
};
pub use entrance::{
    ENTRANCE_PARTS, HouseDoor, Lift, add_entrances, add_entrances_part, door_steps, door_treads,
    flat_doors, home_deep_m, house_doors, lifts,
};
pub use escalator::{ESCALATOR_STEP_M, Escalator, escalators};
pub use facade::{
    BARE_WALL_UV, CLEAR, FACADE_CELLS, FacadePictures, PICTURE_CELLS, RELIEF_M, WALL_STANDS,
    facade_pictures,
};
pub use fittings::{
    FLAGPOLE_M, Fitting, FittingKind, FittingPart, TABLE_SEAT_OUT_M, add_fitting_models,
    add_fittings, fittings, fittings_in,
};
pub use flats::{
    FLATS_ON_A_STOREY, Flat, FlatsInside, FlatsStorey, MOST_OPEN_FLATS, OPEN_HALL, flats_inside,
    open_flats, with_hall,
};
pub use foot_shade::{cornice_shade_mesh, foot_shade_mesh};
pub use forecourt::{Forecourt, PumpBay, forecourts};
pub use garage::{
    DoorPart, GARAGE_RISE_M, GARAGE_UP, GaragePart, HomeParts, MOST_GARAGE_UP, OPEN_GARAGE,
    RAMP_DOWN, Spot, TapKind, TapPart, home_parts, with_garage,
};
pub use garden::{Blossom, Flower, gardens_look_alike};
pub use glass::{WindowPane, reach_of, window_panes};
pub use golf::{GolfGround, golf_grounds, golf_pin};
pub use goods::{
    Good, Island, MOST_GOODS, RoomThing, ShopStand, ShopStands, comes_off, furniture_number,
    good_number, next_shop_stand, room_thing, stand_number,
};
pub use grounds::{GameCourt, RunningTrack, game_courts, running_tracks};
pub use grove::{Grove, GroveChange, PlantedBy, Young, grown_share, settle, trees_with};
pub use hall::{
    Furniture, HALL_FLOOR_LIFT_M, Hall, HallDesk, HallDoor, HallInside, HallSeat, hall_furniture,
    hall_inside, hall_looks, hall_room_m, halls,
};
pub use hedge::{blossoms, hedges_mesh};
pub use hillside::{Stilts, stand_on_stilts};
pub use holes::{Pothole, add_puddles, potholes};
pub use home::{HomeRoom, InnerWall, home_rooms};
pub use house_number::{MailStop, add_house_numbers, house_numbers, mail_stops, mail_stops_before};
pub use household::{HomeInside, HomeSpot, HomeSpotKind, home_inside};
pub use islands::add_solid_islands;
pub use ladder::{Ladder, ladders};
pub use lawns::{Lawn, MEETS_IN_M, lawns};
pub use leaves::{LeafPicture, leaf_picture};
pub use lettering::{add_shop_names, sign_letters};
pub use letting::{Held, Lets, Letting, Stage, Terms};
pub use lights::{
    POST_RADIUS_M, STREET_LIGHTS_FROM_LEVEL, StreetLight, StreetLightMeshes, street_lights,
    street_lights_in, street_lights_meshes,
};
pub use machines::{Machine, machines};
pub use manholes::{MANHOLE_M, MOST_LINKS, Manhole, Pipe, drains_between, manholes};
pub use mesh::linear as linear_color;
pub use mesh::{
    BUILDING_PARTS, Breach, BuiltMesh, DOOR_HEIGHT_M, DOOR_STEP_M, DOOR_WIDTH_M, Door,
    EIGHT_STEPS_UP, LESS_DEEP, OPEN_DOOR, ROAD_LIFT_M, ROOM_HEIGHT_M, SHOP_GLASS, TreeLook,
    WALL_SECTIONS, add_buildings_part, add_trees_look, breach_of, buildings_look_as,
    buildings_mesh, buildings_mesh_as, buildings_solid, door_of, roads_mesh, solid_as,
    trees_look_as, trees_mesh, trees_mesh_as, trunk_of, wall_section_near,
};
pub use nearby::Nearby;
pub use notices::add_shop_notices;
pub use outdoors::OutdoorKind;
pub use ow_math::polygon::{signed_area_m2, triangulate};
pub use own_walls::bells;
pub use pads::PAD_RADIUS_M;
pub use paint::{
    ASPHALT_TO_U, BOARD_M, BOARDED_DECK, PAVED_FROM_U, RoadMark, SLAB_M, is_paving_beside,
    is_street_on_foot, laid_over_m, streets_mesh,
};
pub use parking::{
    PARKED_CAR_M, ParkingPlace, ParkingRoom, loading_places_near, parked_out_m, parking_places,
    parking_places_beside, parking_places_near,
};
pub use piles::{Pile, is_a_pile, lost_piles, pier_piles};
pub use playground::{
    BARS_ASIDE_M, BARS_HALF_M, BARS_UP_M, DOME_RINGS_M, Plaything, PlaythingKind, SEESAW_PIVOT_M,
    SEESAW_SEAT_M, SLIDE_END_M, SLIDE_FOOT_M, SLIDE_HALF_M, SLIDE_LEDGE_M, SLIDE_PLATFORM_M,
    SWING_ASIDE_M, SWING_BEAM_M, SWING_SEAT_M, playthings,
};
pub use raised_ways::RaisedWays;
pub use rebuilding::{HouseNow, HouseSite, HouseStage, Rebuilding, Rebuilt, SitePost};
pub use roof_things::{is_on_roof_of, roof_things};
pub use room::{hall_places, home_places, room_places};
pub use ruin::{FALLEN, clear_of, clear_ruins, footprint_m2, is_fallen, sections_in_bays};
pub use runoff::runoff_mesh;
pub use shine::{LampFront, shine_mesh};
pub use shop_doors::shop_door_things;
pub use shopfront::{Awning, ShopWindow, shop_awnings, shop_windows};
pub use span::{BridgePart, bridge_parts};
pub use species::{Dress, Fruit, TreeSpecies};
pub use speed_sign::{SpeedSign, add_speed_signs, speed_limit_mph, speed_signs, speed_signs_in};
pub use stock::{Stocking, add_next_stand, add_stock};
pub use street_room::StreetRoom;
pub use street_sign::{StreetSign, add_street_signs, street_signs, street_signs_in};
pub use style::Style;
pub use sun_roof::add_sun_roofs;
pub use supply::{Supply, lay_supplies};
pub use tall_walls::{TallWall, tall_walls};
pub use terrace::{CHAIR_OUT_M, parasols, street_tables, street_tables_in};
pub use tile::{
    BUILT_TILE_FORMAT_VERSION, Barrier, BarrierKind, Building, BuiltTile, BuiltTileError,
    Crossroads, GeoPoint, LEANS_MOST, Label, LabelKind, PavedArea, PavedKind, Place, Pole,
    PoleKind, Purpose, Road, RoadKind, RoadPoint, Roof, Round, SiteCrane, Standing, Trains, Tree,
    TreeKind,
};
pub use tree::{Perch, TREE_LIMBS, hides_climbers, limb_at, perch_in, trunk_tapers};
pub use trim::balconies;
pub use turn_lanes::{LeftLane, Pocket, Ways};
pub use uses::{Use, use_of};
pub use verge::{Planting, planting_at, verge_beside_m};
pub use wares::Wares;
pub use wings::{
    ComingDown, Wing, Wings, coming_down, has_wings_down, is_down_at, is_large, standing_parts,
    wings_down, wings_of,
};
pub use works::{begin_sites, standing_cranes};
pub use yards::{CAR_WASH_LEG_AT_M, CAR_WASH_LEG_HALF_M, YardThing, yard_things};
