//! Shops and the people who keep them, people on the streets, and what a
//! player carries.
//!
//! Shops come from the places in the built tiles around the players. Each
//! has a door in a wall of its building; its keeper stands at a counter a
//! little way inside. People walk the sides of the roads in the same
//! tiles. Both are put out when a tile arrives and taken away when it
//! goes, while a shop's stock is remembered for the whole session.

mod aim;
mod asking;
mod bay_doors;
mod block;

mod booths;
mod bounds;
mod brawl;
mod buskers;
mod camp;
mod chats;
mod company;
mod concert;
mod crossing;
mod crowd;
mod deliveries;
mod doings;
mod drivers;
mod fares;
mod festival;
pub(super) mod festive;
mod film;
pub(super) mod fitting;
mod fixtures;
mod flats;
mod gates;
pub(super) mod goods;
mod greeting;
mod grip;
pub(super) mod guises;
mod halls;
mod homes;
mod households;
mod indoors;
mod inspected;
mod knock;
mod lately;
pub(super) mod law;
mod lookout;
mod mail;
mod mail_trucks;
pub(super) mod market;
mod missions;
mod moving;
mod nights;
mod onlook;
mod onward;
mod overheard;
mod parties;
mod patrol;
mod property;
mod quarrels;
pub(super) mod race;
mod reacting;
mod residents;
mod riders;
mod rounds;
mod shelves;
mod shutters;
mod sites;
mod sitters;
mod sleep;
mod street_turns;
mod streets;
mod tables;
mod tenancy;
mod thieves;
mod till;
mod trade;
mod treats;
mod trucks;
mod visits;
mod wheel;
mod work;
mod yard_sales;

pub(super) use aim::{Arrival, Target};
pub use asking::AskingWatch;
pub(super) use asking::{AskPage, Whom};
pub(crate) use asking::{InTalk, OWN_WORDS, SaidInTalk};
pub use bay_doors::BayWatch;
pub(super) use brawl::Fighter;
pub use brawl::StrikeWatch;
pub use buskers::StreetWatch;
pub(super) use camp::Camp;
pub use camp::CampWatch;
pub use company::CompanyWatch;
pub use crossing::CrossingWatch;
pub use deliveries::DeliveryWatch;
pub(super) use deliveries::GOODS;
pub use doings::DailyWatch;
pub use fares::FareWatch;
pub(super) use fares::Shift;
pub(super) use film::Extra;
pub use fixtures::FixtureWatch;
pub(super) use fixtures::Fixtures;
pub(super) use flats::Blocks;
pub use flats::{FlatsWatch, OpenFlats};
pub use goods::GoodsWatch;
pub(super) use greeting::{kept_met, regard_of};
pub use halls::HallWatch;
pub(super) use households::Households;
pub use households::{VisitWatch, VisitedHome};
pub use knock::ConflictWatch;
pub(super) use knock::{Limp, stumble};
pub use law::{LawWatch, LookFrom, Seek, SeenFrom};
pub(in crate::play) use mail::mail_on_foot;
pub(super) use missions::{Jobs, Missions};
pub use missions::{MissionState, MissionWatch};
pub use nights::NightWatch;
pub use overheard::OverheardWatch;
pub use parties::GroupWatch;
pub use property::HouseWatch;
pub(super) use property::{AtHome, House, Houses};
pub(super) use quarrels::PROMPT as QUARREL_PROMPT;
pub use quarrels::QuarrelWatch;
pub(super) use race::Entrant;
pub use race::RunWatch;
pub use reacting::ReactionWatch;
pub use riders::RiderWatch;
pub(super) use rounds::ORDER;
pub use rounds::RoundWatch;
pub use shutters::ShutterWatch;
pub(crate) use sites::BUILDER_COLORS;
pub use sites::SiteWatch;
pub use sleep::SleepWatch;
pub(super) use sleep::{Asleep, Bed, Lived, sleep_prompt};
pub use tenancy::TurnoverWatch;
pub use thieves::TheftWatch;
pub use till::TillWatch;
pub(super) use trade::Work;
pub(crate) use wheel::WHEEL_HEADING;
pub(super) use work::{Errand, PARCEL};

use self::street_turns::StreetTurns;
use super::offered::{PERSON_M, Sight};
use super::open_ground::from_side_m;
use super::ragdoll::{Fall, Ragdoll};
use super::traffic::{Stop, stops_of};
use super::trail::Trail;
use super::{PlayServer, Player};
use crate::play::GroundTiles;
use crate::play::ground::BuiltWork;
use crate::{ServerContext, spawn_replicated};
use buskers::Music;
pub(super) use company::on_foot;
use company::{Hired, Passenger};
use concert::Concert;
use crossing::{Crossed, EXPECTED_AFTER_S, Streets};
use crowd::Crowd;
pub(super) use inspected::Around;
use lately::Lately;
use market::Market;
use onward::Onward;
use ow_agents::{
    Composure, ConflictRules, Crossing, DailyRules, Deed, FestivalRules, Group, GroupRules, Habit,
    Identity, LawRules, LivingRules, NightRules, QuarrelRules, RegardRules, RunRules, Stance,
    StreetRules, Thrown, Topic, Walker, going_round, identity, say,
};
use ow_agents::{LifeRules, TheftRules};
use ow_bodies::StrikeRules;
use ow_built::{BuiltTile, Place, RoadKind, Stage, door_of};
use ow_character::Mode;
use ow_destruction::{Material, comes_to_circle_m};
use ow_economy::{
    Customer, DeliveryRules, EconomyRules, FareRules, GoodsRules, HallRules, HireRules,
    RebuildRules, RoundRules, Shop, ShopKind, SupplyRules, TenancyRules, TillRules, TradeError,
    TradeRules, WorkRules,
};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::{Catalogue, Effect, GearKind, Inventory, InventoryError, money_text};
use ow_math::{DVec3, SeededRng, Transform, Vec3, hypot};
use ow_port_dialogue::{DialogueRequest, DialogueRequestId};
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, PlayerInput, PrimitiveShape, ServerArea, StandIn};
use ow_sound::NoiseKind;
use parties::Party;
use riders::{AtStop, Rider};
pub(super) use shelves::{NEXT_PAGE, PER_PAGE, page_after, page_of};
use std::collections::{BTreeMap, BTreeSet};
use streets::StreetMap;
pub(super) use treats::{ICE_CREAM_M, ice_cream_color};
pub(super) use trucks::CLEAR_OF_CARS_M;
use trucks::FoodTruck;
pub(super) use work::way;
use yard_sales::YardSale;

/// How long a player is told that a shop does not serve them, in seconds.
const REFUSED_FOR_S: f64 = 4.0;
/// How near a player must be to a shopkeeper to be served, in metres.
const KEEPER_REACH_M: f64 = 3.0;
/// How near a player must be to someone on the street to talk, in metres.
const TALK_REACH_M: f64 = 3.0;
/// How far a player may walk from a counter or a person before the panel
/// they opened there closes, in metres.
const PANEL_REACH_M: f64 = 6.0;
/// How far above or below a player someone may be and still be in reach,
/// in metres: the next floor is out of reach.
const REACH_HEIGHT_M: f64 = 2.5;
/// How far from the middle of a car that stands nobody stops, in metres.
const CLEAR_OF_CAR_M: f64 = 2.9;
/// How far above or below a filling station's door a car may stand and be
/// filled up, in metres.
const PUMP_HEIGHT_M: f64 = 6.0;
/// How far inside the door the keeper stands, in metres, trying the
/// deepest first so the counter fits in a shallow shop.
const KEEPER_DEPTHS_M: [f64; 3] = [2.6, 2.0, 1.5];
/// How far inside the door the keeper of a shop too shallow for a counter
/// stands, in metres.
const DOORWAY_KEEPER_M: f64 = 0.8;
/// How far in front of the keeper the counter is, in metres.
const COUNTER_AHEAD_M: f64 = 0.8;
/// The counter's colour: wood.
const COUNTER_COLOR: [f32; 4] = [0.42, 0.27, 0.14, 1.0];
/// A shopkeeper's colour: a green apron.
pub(crate) const KEEPER_COLOR: [f32; 4] = [0.1, 0.42, 0.22, 1.0];
/// The colours people on the street wear.
pub(crate) const STREET_COLORS: [[f32; 4]; 6] = [
    [0.7, 0.2, 0.2, 1.0],
    [0.85, 0.75, 0.3, 1.0],
    [0.35, 0.35, 0.4, 1.0],
    [0.8, 0.45, 0.15, 1.0],
    [0.5, 0.25, 0.55, 1.0],
    [0.85, 0.85, 0.85, 1.0],
];
/// How far apart along a road the places are where someone may be out
/// walking, in metres. With everyone out there is one person to each.
const WALKER_EVERY_M: f64 = 30.0;
/// The same in a street for people on foot, which is as wide as several pavements.
const WALKER_ON_FOOT_STREET_EVERY_M: f64 = 8.0;
/// How readily people there stay in when few are about, as a share of what others do: such a
/// street is where a town goes out in the evening.
const ON_FOOT_STREET_STAYS_IN: f64 = 0.4;
/// How near a player someone's place on a road must be for them to be
/// put out, in metres.
const APPEAR_WITHIN_M: f64 = 150.0;
/// How far from every player someone must be to be taken away, in metres.
const VANISH_BEYOND_M: f64 = 200.0;
/// How much farther off somebody may be who has just come that way, in metres.
const COMES_IN_M: f64 = 20.0;
/// Mixed into the number of a place on the street for who walks there next.
const NEXT_SALT: u64 = 0x6e65_7874;
/// How far from every player someone must be to go indoors when the hour
/// calls fewer people out, in metres.
const INDOORS_BEYOND_M: f64 = 60.0;
/// A shop this near to a wing of its building that has come down is shut, in metres.
const SHOP_DEEP_M: f64 = 4.0;
/// How often the streets are looked over for people to put out and take
/// away, in ticks.
const POPULATE_EVERY_TICKS: u64 = 30;
/// How far from people somebody who runs keeps as they pass, in metres, and how many times as
/// fast as those who walk they step aside.
const PASSES_M: f64 = 0.95;
/// From how far off people on foot see that a wall somebody built shuts off their way, in metres,
/// and how far to either side of their middle it does.
const BOARDS_SEEN_M: f64 = 1.5;
const BOARDS_ASIDE_M: f64 = 0.7;
/// What is lower than this over somebody's feet is stepped over, and what is higher than that
/// is walked under, in metres.
const UNDERFOOT_M: f64 = 0.25;
const OVERHEAD_M: f64 = 1.9;
/// How near tape people on foot come, in metres.
const TAPE_OFF_M: f64 = 1.5;
const RUNS_ASIDE_TIMES: f64 = 2.5;
/// The least path each runner in a race has, in metres.
const LEAST_BETWEEN_RUNNERS_M: f64 = 2.0;
/// The shortest piece of a road people walk along, in metres.
const SHORTEST_STRETCH_M: f64 = 1.0;
/// The shortest road people are put on, in metres.
const SHORTEST_WALK_M: f64 = 30.0;
/// The shortest path or street on foot guides show visitors along, in metres, how far to the
/// side of its middle they keep as a share of what others do, and what is mixed into the
/// number of a tile for them.
const SHORTEST_TOUR_M: f64 = 60.0;
const TOUR_ASIDE: f64 = 0.55;
const TOUR_SALT: u64 = 0x7477_616c_6b73;
/// How far past the edge of a road people walk, in metres.
const BESIDE_ROAD_M: f64 = 0.8;
/// How far past the planted strip beside a street with houses they walk, in metres: on the
/// pavement beyond the parked cars.
const BESIDE_VERGE_M: f64 = 0.6;

/// How far past the edge of a road of a kind people walk, in metres.
fn walks_beside_m(kind: RoadKind) -> f64 {
    ow_built::verge_beside_m(kind).map_or(BESIDE_ROAD_M, |(_, to_m)| to_m + BESIDE_VERGE_M)
}
/// How far from the middle of water that comes up out of the ground people walk, in
/// metres.
const WET_M: f64 = 2.0;
/// How fast someone gets out of the way of it, in metres per second.
const ASIDE_M_S: f64 = 1.5;
/// How far around a walker others are looked for, in metres.
const NOTICE_M: f64 = 30.0;
/// How far above or below someone another may be and be noticed by them, in
/// metres: people on a bridge are not in the way of those under it.
const NOTICE_UP_DOWN_M: f64 = 3.0;
/// The longest generated line of speech that is asked for, in characters.
const MAX_SPEECH: u32 = 160;
/// Mixed into a place's seed to make its keeper somebody else than the
/// passer-by with the same number.
const KEEPER_SALT: u64 = 0x6b65_6570_6572;

/// What a player has open in front of them.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Panel {
    /// Nothing.
    Closed,
    /// What the player's launcher hangs on things, and what was last said about it.
    Lifters { said: String },
    /// The shelves of a shop, and what its keeper last said.
    Shop {
        shop: usize,
        said: String,
        /// Which page of the shelves, or of what the shop would buy.
        page: usize,
        /// What the player does there.
        doing: AtCounter,
    },
    /// Serving the customers of a shop.
    Till {
        shop: usize,
        stint: Box<till::Stint>,
    },
    /// What the player carries, and what happened to the last thing used.
    Bag {
        said: String,
        page: usize,
        /// What becomes of what is chosen.
        how: BagUse,
    },
    /// The wheel of what they can hold, and which page of it.
    Wheel { page: usize },
    /// A talk with someone on the street, and what they last said.
    Talk { person: u64, said: String },
    /// Asking somebody of the town about this and that, and what they last said.
    Ask {
        whom: Whom,
        page: AskPage,
        said: String,
    },
    /// A damaged car being looked over.
    Car { car: usize },
    /// The door of a house, what is being done there, and what came of it.
    House {
        house: House,
        doing: AtHome,
        said: String,
    },
    /// The buttons in the lift of a building of flats, and which page of them.
    Lift {
        block: super::breach::BuildingKey,
        page: usize,
    },
    /// The game of chess the player sits at, and the squares picked for the next move:
    /// each column and row, 0 to 7.
    Chess { picks: Vec<u8>, said: String },
    /// The counter where tickets are changed for prizes, by its place among the stands, and
    /// what was last said there.
    Prizes { counter: usize, said: String },
    /// A booth of a festival where something is guessed, by its place among the stands, and what
    /// came of the last guess.
    Guess { counter: usize, said: String },
    /// The desk of a building people walk into, the question they are asked there, if any, and
    /// what was last said.
    Hall {
        hall: halls::HallKey,
        asks: Option<usize>,
        said: String,
    },
    /// What there is to try on or to have cut, and what was last said.
    Fitting { at: fitting::FittedAt, said: String },
    /// A talk in the mission they are on, or are being asked about.
    Job,
    /// What they can hand a friend, and what came of the last.
    Friend {
        friend: PeerId,
        said: String,
        page: usize,
    },
    /// One of the player's pets, and what came of the last thing done with it.
    Pet {
        pet: super::pet::AtPet,
        said: String,
    },
    /// The player's phone, and what it last said.
    Phone {
        page: super::phone::Page,
        said: String,
    },
    /// How somebody who is badly hurt goes on.
    WayOn(super::hurt::ways_on::Asks),
    /// A panel that the script of a mod shows: the mod, by its place among those there are, and
    /// the panel among its own.
    OfMod { index: usize, panel: usize },
}

/// What becomes of what a player chooses from the list of what they carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BagUse {
    /// It is used.
    Using,
    /// It is put down.
    PuttingDown,
    /// It goes into the boot of the car they stand by.
    Stowing,
    /// It comes out of that boot, whose things are listed.
    TakingOut,
}

/// What a player does at a counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AtCounter {
    /// They look at what there is to buy.
    Buying,
    /// They look at what they carry that could be sold.
    Selling,
    /// They ask about work, and about the shop itself.
    Asking,
}

impl AtCounter {
    /// What comes next when they turn to something else. A stall has nothing more to ask about.
    fn next(self, has_more: bool) -> Self {
        match self {
            Self::Buying => Self::Selling,
            Self::Selling if has_more => Self::Asking,
            Self::Selling | Self::Asking => Self::Buying,
        }
    }
}

/// Where a shop is that is in no building any more: off the coast of Africa, where nobody
/// comes by.
const NOWHERE: Geodetic = Geodetic {
    latitude_rad: 0.0,
    longitude_rad: 0.0,
    height_m: 0.0,
};

struct ShopUnit {
    shop: Shop,
    tile: TileId,
    seed: u32,
    /// The middle of the doorway, on the floor.
    door: Geodetic,
    /// Where the keeper stands.
    counter: Geodetic,
    keeper: Identity,
    /// The way in from the door, in a building, as a compass direction in radians, and whether
    /// there is room for a counter behind it.
    inward_rad: f64,
    has_room: bool,
    /// What it is made of, while the tile is here: in a building its counter.
    entities: Vec<Entity>,
    /// The keeper of a shop in a building, while they are at work there.
    at_work: Option<Entity>,
    /// Whether a shop in a building is there, be its keeper at work or not.
    stands: bool,
    /// The last turn in which it was seen to whether someone plays outside,
    /// since a player came near.
    busked: Option<u64>,
    /// What it is sold from.
    premises: Premises,
    /// How it goes with whoever has it.
    stage: Stage,
}

/// What a shop sells from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Premises {
    /// A room in a building.
    Room,
    /// A stall of a market.
    Stall,
    /// A food truck.
    Truck,
    /// The grass before a house.
    Lawn,
}

impl ShopUnit {
    /// The number its keeper is made from, in a building: what they are known by to whoever
    /// they remember.
    fn keeper_number(&self) -> u64 {
        u64::from(self.seed) ^ KEEPER_SALT
    }

    /// Whether it is in a building, rather than out in the street.
    fn is_indoors(&self) -> bool {
        self.premises == Premises::Room
    }

    /// Whether it is there.
    fn is_set_up(&self) -> bool {
        self.stands || !self.entities.is_empty()
    }

    /// What is told to whoever comes outside its hours.
    fn closed_words(&self) -> String {
        let (from, until) = self.shop.kind.opening_hours();
        // One that shuts after midnight is told so by the clock.
        let until = if until > 24.0 { until - 24.0 } else { until };
        let name = &self.shop.name;
        format!("{name} is closed. It is open from {from:.0} to {until:.0}.")
    }

    /// Takes away what it is made of and its keeper.
    fn clear_out(&mut self, world: &mut World) {
        for entity in self.entities.drain(..).chain(self.at_work.take()) {
            world.despawn(entity);
        }
        self.stands = false;
    }

    /// Has somebody of this size, in metres, stand where the keeper does.
    fn put_out_keeper(&self, world: &mut World, size: Vec3) -> Entity {
        let facing_door = self.inward_rad + std::f64::consts::PI;
        let looks = Appearance::Figure {
            kind: StandIn::Person,
            size,
            color: KEEPER_COLOR,
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        };
        let at = PlayServer::person_transform(self.counter, facing_door);
        spawn_replicated(world, at, looks).0
    }
}

/// A place on a road where someone may be out walking.
struct Slot {
    /// The number the person is made from.
    id: u64,
    /// The number of the place itself. Over the years others walk there.
    number: u64,
    /// How far along the road they start, in metres.
    along_m: f64,
    /// Where that is in the world, in metres.
    home: DVec3,
    /// How high the road is there, in metres.
    height_m: f64,
    /// They are out when the share of people outdoors is above this, 0 to 1.
    stays_in_below: f64,
    /// Whether they are out now.
    out: bool,
    /// Whether whoever was out from here has gone. The next is not put out
    /// in front of a player.
    has_left: bool,
    /// Whether it is the place of somebody who runs in a race.
    races: bool,
    /// The number of the walk visitors are shown along here, if it is the place of a guide.
    /// Who that is and whom they have along is settled anew every day.
    walk: Option<u64>,
    tour: Option<Group>,
    tour_day: Option<u64>,
    /// The number of whoever walks here first on any day, when they are at the same shop every
    /// day if they are, and the last day on which they were put out for that.
    regular: u64,
    habit: Option<Habit>,
    kept_day: Option<i64>,
}

impl Slot {
    /// Whether whoever walks here every day is due at their shop and has not been out for it.
    fn is_expected(&self, hour: f64, today: i64) -> bool {
        self.habit.is_some_and(|habit| habit.is_due(hour)) && self.kept_day != Some(today)
    }

    /// Whether whoever is out from here is so for what they do every day at this time.
    fn keeps_habit(&self, hour: f64) -> bool {
        let is_due = self.habit.is_some_and(|habit| habit.is_due(hour));
        self.out && self.id == self.regular && is_due
    }

    /// Settles who comes along here next: whoever does every day at this time, or somebody
    /// else.
    fn turn_over(&mut self, hour: f64, today: i64) {
        self.id = if self.is_expected(hour, today) && self.id != self.regular {
            self.regular
        } else {
            SeededRng::new(self.id).fork(NEXT_SALT).next_u64()
        };
    }
}

/// A road people walk beside.
struct Stretch {
    kind: RoadKind,
    /// Whether it is the middle of a street for people on foot.
    is_on_foot: bool,
    /// The frame the line is measured in.
    frame: LocalFrame,
    /// The road's centre line, in metres east and north.
    line: Vec<(f64, f64)>,
    /// The least and the most of the line's points, in metres east and north.
    bounds: ((f64, f64), (f64, f64)),
    /// The height of the road at each point of the line, in metres.
    heights: Vec<f64>,
    /// How far to the side of the line people walk, in metres.
    side_m: f64,
    /// The junctions at the line's start and end, where there are any.
    stops: (Option<Stop>, Option<Stop>),
    slots: Vec<Slot>,
}

impl Stretch {
    /// The least and the most of a line's points.
    fn bounds_of(line: &[(f64, f64)]) -> ((f64, f64), (f64, f64)) {
        line.iter().fold(
            ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN)),
            |(least, most), point| {
                (
                    (least.0.min(point.0), least.1.min(point.1)),
                    (most.0.max(point.0), most.1.max(point.1)),
                )
            },
        )
    }

    /// The middle of the box around the line, at the height of its start.
    fn middle(&self) -> Geodetic {
        let (least, most) = self.bounds;
        let height_m = self.heights.first().copied().unwrap_or(0.0);
        let (east, north) = ((least.0 + most.0) * 0.5, (least.1 + most.1) * 0.5);
        offset(&self.frame, east, north, height_m)
    }

    /// How far from its middle the line goes at most, in metres.
    fn reach_m(&self) -> f64 {
        let (least, most) = self.bounds;
        hypot(most.0 - least.0, most.1 - least.1) * 0.5
    }

    /// Whether a place may be this near the line, in metres. Quick, and
    /// never wrong when it says no.
    fn may_be_near(&self, (east, north): (f64, f64), within_m: f64) -> bool {
        let (least, most) = self.bounds;
        east >= least.0 - within_m
            && east <= most.0 + within_m
            && north >= least.1 - within_m
            && north <= most.1 + within_m
    }

    /// Whether the middle of the road is this near a place in Earth-centred
    /// metres.
    fn is_near(&self, place: DVec3, within_m: f64) -> bool {
        let local = self.frame.to_local(place);
        let place = (local.x, -local.z);
        self.may_be_near(place, within_m)
            && self.line.windows(2).any(|side| match side {
                [a, b] => from_side_m(place, *a, *b) < within_m,
                _ => false,
            })
    }

    /// Whether a place in Earth-centred metres is on the part of the road
    /// that cars use.
    fn is_driven_at(&self, place: DVec3) -> bool {
        let beside_m = match self.kind {
            RoadKind::Path => return false,
            RoadKind::Residential => walks_beside_m(self.kind),
            _ => BESIDE_ROAD_M,
        };
        self.is_near(place, self.side_m - beside_m)
    }
}

struct Person {
    id: u64,
    /// For how long they have waited for their turn to walk on, in seconds.
    owed_s: f64,
    identity: Identity,
    tile: TileId,
    /// Which of the tile's stretches they walk, and which place on it is theirs.
    stretch: usize,
    slot: usize,
    /// The frame the line is measured in.
    frame: LocalFrame,
    /// The road's centre line, in metres east and north.
    line: Vec<(f64, f64)>,
    walker: Walker,
    /// The junctions at the line's start and end, where there are any.
    stops: (Option<Stop>, Option<Stop>),
    /// The road they are crossing or waiting to cross.
    crossing: Option<Crossing>,
    /// Whether that is no road at all, but the pavement round a corner.
    on_pavement: bool,
    /// The road they go on along from there, unless it is back along their
    /// own.
    onward: Option<Onward>,
    /// How many ends of roads they have come to and chosen at.
    ends_met: u64,
    /// What they are doing about a bus.
    at_stop: Option<AtStop>,
    /// Their place on a bench, if they are to sit or do.
    rest: Option<sitters::Rest>,
    /// The bench they last had to do with, until they are well away from it.
    rested_at: Option<Geodetic>,
    /// What they have to do with music on the street.
    music: Option<Music>,
    /// Those who are out with them, if they lead a group.
    party: Option<Party>,
    /// How a mission has them be where they stand.
    poses: ow_scenario::Pose,
    /// Whether they run, and whether that is in a race.
    runs: bool,
    races: bool,
    /// Whether what they walk along is a wide path without cars.
    on_wide_path: bool,
    /// Whether they are on a path and not beside a street.
    on_path: bool,
    /// Those they heard play of late, and the stalls and sights they looked at.
    heard: Lately,
    /// Whether they came for a market.
    at_market: bool,
    /// The house they came out of for a while, if they did.
    home: Option<homes::Home>,
    /// The door of the shop they last went into, until they are well away from it.
    been_to: Option<Geodetic>,
    /// The numbers of those they stopped to talk with of late.
    met: Lately,
    /// Where they are going.
    ways: bounds::Ways,
    /// What they do with their hands for a moment.
    gesture: Option<reacting::Gesturing>,
    /// How they feel.
    mood: ow_agents::Mood,
    /// The player they last called out to, until they are well away from them.
    hailed: Option<PeerId>,
    /// What they saw or were told of, and speak of.
    news: Option<doings::News>,
    /// The bus stop they last had to do with, until they are well away from
    /// it.
    done_with: Option<Geodetic>,
    place: Geodetic,
    /// The compass direction they face, in radians.
    heading_rad: f64,
    /// How far they are to the right of their way to go round water, in metres.
    aside_m: f64,
    /// Whether they are going about their day, running, or down.
    composure: Composure,
    /// How they are moving while a blow carries them.
    thrown: Option<Thrown>,
    /// A fall that has not begun yet.
    fall: Option<Fall>,
    /// Their parts while they lie limp or get up from it.
    ragdoll: Option<Ragdoll>,
    /// Whether they were taken ill and lie until they are better.
    is_ill: bool,
    /// The ice cream in their hand.
    treat: Option<treats::Treat>,
    /// What hurts, and their blows and guard.
    fighter: Fighter,
    /// The player they strike back at.
    foe: Option<PeerId>,
    /// Whom they go along with, if they are hired.
    hired: Option<Hired>,
    /// Where they were at each of the last ticks, for judging what a
    /// player across a network saw.
    trail: Trail,
    entity: Entity,
}

/// The shops and the people.
pub(super) struct Town {
    /// What hangs in the doorways of shops that are shut.
    shutters: shutters::Shutters,
    pub(super) catalogue: Catalogue,
    pub(super) economy: EconomyRules,
    /// What errands pay.
    pub(super) work: WorkRules,
    /// What people ask to come along.
    pub(super) hire: HireRules,
    pub(super) fares: FareRules,
    /// How orders are taken from shops to houses, how customers are served, and how shops are
    /// owned.
    pub(super) rounds: RoundRules,
    pub(super) till: TillRules,
    pub(super) trade: TradeRules,
    /// The numbers of the people who are in a shop to be served by a player.
    customers: Vec<u64>,
    thieves: thieves::Thieves,
    /// Those whom nobody is blamed for stopping, by their numbers: they are after something
    /// that a mission has players keep whole.
    fair_game: std::collections::BTreeSet<u64>,
    /// How people remember what was done to them.
    pub(super) regard: RegardRules,
    /// How music is played on the streets.
    pub(super) street: StreetRules,
    pub(super) chance: ow_rules::ChanceRules,
    /// What there has been of it in this session.
    street_watch: StreetWatch,
    /// What people on the street go by: what they want, feel and remember.
    pub(super) living: LivingRules,
    /// What has happened of late, where and until when it is the same, in seconds of play.
    happened: Vec<(ow_agents::Event, DVec3, f64)>,
    /// What people are about to call out.
    calls: Vec<reacting::Call>,
    overheard: overheard::Overheard,
    reaction_watch: reacting::ReactionWatch,
    /// What people do on the street besides walking along it.
    pub(super) daily: DailyRules,
    daily_watch: DailyWatch,
    /// Who is out with whom.
    pub(super) groups: GroupRules,
    group_watch: GroupWatch,
    /// Whether guides are out now, and whether that has been asked before.
    tours_are_on: bool,
    has_looked_for_tours: bool,
    /// The guides who are known to be out.
    guides_out: Vec<u64>,
    /// How people's lives go on over the years, and the day it is, counted from 1 January
    /// 1970.
    pub(super) life: LifeRules,
    pub(super) today: i64,
    /// The houses near the players that somebody moves into or out of today, and those that
    /// were looked at for it.
    moves: Vec<moving::MovingDay>,
    looked_for_moves: BTreeSet<u64>,
    /// The gates of schools people were put at in this school run, and whether that was ever
    /// seen to.
    gates_met: Vec<u64>,
    has_looked_for_gates: bool,
    /// What people have begun to do since the last look, and where.
    begun: Vec<(&'static str, Geodetic)>,
    /// What the log has been told of.
    told_of: Vec<&'static str>,
    /// The houses there are, by tile, and how many times it was seen to who comes out of one.
    doors: BTreeMap<TileId, Vec<homes::House>>,
    looks: u64,
    /// What has happened that people stop to look at.
    sights: Vec<buskers::Stage>,
    /// Whether somebody stands and looks at one of them.
    is_looked_at: bool,
    /// Whether somebody from the street stood before the window of an ice cream truck at the
    /// last look.
    is_bought_from: bool,
    /// The trucks there are that people have come out of their houses for, by number.
    called_out: Vec<u64>,
    /// How people run.
    pub(super) running: RunRules,
    run_watch: RunWatch,
    /// How far the morning of a race has come, whether there is a race now, and whether that
    /// has been asked before.
    race_morning: Option<ow_agents::RaceMorning>,
    race_is_on: bool,
    has_looked_for_races: bool,
    /// Where races can start.
    arches: Vec<race::Arch>,
    /// The markets that can be held.
    markets: Vec<Market>,
    /// Where food trucks stop, and the tiles that were looked over for it.
    trucks: Vec<FoodTruck>,
    looked_for_trucks: BTreeSet<TileId>,
    /// How many times the streets were looked over since each tile that is still to
    /// be looked over for it arrived.
    looks_for_trucks: BTreeMap<TileId, u32>,
    /// The houses that could have a yard sale, and the tiles that were looked over for them.
    yard_sales: Vec<YardSale>,
    looked_for_yard_sales: BTreeSet<TileId>,
    /// How many times the streets were looked over since each of the others arrived.
    looks_for_yard_sales: BTreeMap<TileId, u32>,
    /// The mail of the tiles there are.
    mail: BTreeMap<TileId, mail::TileMail>,
    /// Where the mail trucks stop.
    mail_trucks: Vec<mail_trucks::MailTruck>,
    /// The streets that are hung with garlands at a festival, and when those are.
    decked: Vec<festival::Decked>,
    pub(super) festival: FestivalRules,
    /// The stages that can be put up.
    concerts: Vec<Concert>,
    /// The bars that are open late, the goods that are brought to shops, and who quarrels.
    pub(super) nights: nights::Nights,
    pub(super) deliveries: deliveries::Deliveries,
    /// What stands on the shelves of shops near the players, and in halls.
    pub(super) goods: goods::Goods,
    pub(super) quarrels: quarrels::Quarrels,
    /// The tiles that were looked over for where one can be.
    looked_for_markets: BTreeSet<TileId>,
    /// The footpaths that are being looked over for where one can be.
    market_search: Option<market::Search>,
    /// Where water comes up out of the ground, which people walk round.
    wet: Vec<Geodetic>,
    /// Places along the walls that players have built.
    boarded: Vec<Geodetic>,
    /// What crews have closed off with tape, each with how far round it, in metres.
    taped: Vec<(Geodetic, f64)>,
    /// Where the cars of the players stand, which nobody stops in.
    parked: Vec<Geodetic>,
    shops: Vec<ShopUnit>,
    /// Who comes and goes in them, and what runs short.
    turnover: tenancy::Turnover,
    /// Those at work where houses are taken down and built.
    crews: sites::Crews,
    people: Vec<Person>,
    /// The people on buses, who are out of the world until they get off.
    riders: Vec<Rider>,
    /// The people in players' cars, who are out of the world until they get
    /// out.
    passengers: Vec<Passenger>,
    /// Who is along with players.
    company_watch: CompanyWatch,
    /// What people have done about buses in this session.
    rider_watch: RiderWatch,
    /// Where people wait for buses.
    bus_stops: Vec<Geodetic>,
    /// Where movers put boxes down in this step, in Earth-centred metres.
    boxes_down: Vec<DVec3>,
    /// The size people are drawn with: width, height and depth in metres.
    person_size: Vec3,
    /// How people come to harm and what follows.
    pub(super) conflict: ConflictRules,
    /// How the law answers harm done to people.
    pub(super) law: LawRules,
    /// How people strike, block, are hurt and mend.
    pub(super) strike: StrikeRules,
    /// What has come of blows in this session.
    strike_watch: StrikeWatch,
    /// How many blows have landed or missed, for drawing where they land.
    blows: u64,
    /// The roads the police have closed, and how long each player has driven on with the
    /// police after them, in seconds.
    blocks: Vec<block::Block>,
    driven_on_s: BTreeMap<PeerId, f64>,
    /// The officers out looking for players.
    officers: Vec<law::Officer>,
    /// Where the police saw each player last whom they look for.
    last_seen: BTreeMap<PeerId, Geodetic>,
    /// Where officers inside a building have looked for each player since.
    rooms_looked: BTreeMap<PeerId, Vec<Geodetic>>,
    /// How many more places officers may feel for in this tick.
    room_places: u32,
    /// How each player who is at the wheel drives, for the police on patrol.
    driven: BTreeMap<PeerId, patrol::Driven>,
    /// Their helicopters.
    eyes: Vec<lookout::Eye>,
    /// What the law has done in this session.
    law_watch: LawWatch,
    /// What people have done about the roads in this session.
    crossing_watch: CrossingWatch,
    /// How many times someone has been knocked down in this session.
    knocked: u32,
    /// What drivers have been fined in this session, in cents.
    fines_cents: i64,
    /// How far the last person to come to rest was thrown, in metres.
    last_thrown_m: f64,
    /// Ticks counted for the watch kept for checks.
    watch_ticks: u64,
    /// The roads people walk, by tile.
    stretches: StreetMap,
    /// Ticks since the streets were last looked over.
    since_populated: u64,
    /// The tiles whose shops and roads are out.
    settled: BTreeSet<TileId>,
    /// The buildings whose shops and doors are shut because they lie in a heap.
    fallen: BTreeSet<(TileId, u32)>,
    /// The records of the large buildings that have wings down, which shut the shops in those.
    torn: BTreeMap<(TileId, u32), u64>,
    /// Who each line asked of the dialogue adapter is for.
    asked: BTreeMap<DialogueRequestId, PeerId>,
    /// What players have asked people.
    asking_watch: AskingWatch,
    /// The buildings people walk into near the players, with whoever is in them.
    halls: halls::Halls,
}

/// True when a point is inside a footprint, both in metres east and north.
pub(crate) fn inside(corners: &[(f64, f64)], point: (f64, f64)) -> bool {
    let mut within = false;
    let mut before = match corners.last() {
        Some(last) => *last,
        None => return false,
    };
    for corner in corners {
        let crosses = (corner.1 > point.1) != (before.1 > point.1);
        if crosses
            && point.0
                < (before.0 - corner.0) * (point.1 - corner.1) / (before.1 - corner.1) + corner.0
        {
            within = !within;
        }
        before = *corner;
    }
    within
}

/// The place a distance east and north of a frame's origin, at a height.
pub(super) fn offset(frame: &LocalFrame, east_m: f64, north_m: f64, height_m: f64) -> Geodetic {
    let at = Geodetic::from_ecef(frame.to_world(DVec3::new(east_m, 0.0, -north_m)));
    Geodetic::new(at.latitude_rad, at.longitude_rad, height_m)
}

/// How far apart two places are over the ground, and how far the second
/// is above the first, in metres.
pub(super) fn apart(from: Geodetic, to: Geodetic) -> (f64, f64) {
    let level = Geodetic::new(to.latitude_rad, to.longitude_rad, from.height_m);
    (
        from.to_ecef().distance(level.to_ecef()),
        to.height_m - from.height_m,
    )
}

/// The same where it is no farther over the ground than `within_m`, and nothing where it is.
/// Of what is surely farther, going by latitude and longitude alone, it is not worked out, for
/// that takes time and most of what is asked about is.
pub(super) fn apart_within(from: Geodetic, to: Geodetic, within_m: f64) -> Option<(f64, f64)> {
    /// Less than how far the Earth's middle is from any place on it.
    const LEAST_RADIUS_M: f64 = 6.3e6;
    let off_rad = (from.latitude_rad - to.latitude_rad).abs();
    let along_rad = (from.longitude_rad - to.longitude_rad).abs();
    let lat_rad = from.latitude_rad.abs().max(to.latitude_rad.abs());
    // A cosine is never less than this. Round the other side it is not worth it.
    let narrow = 1.0 - lat_rad * lat_rad * 0.5;
    let is_far = off_rad < 0.1 && off_rad * LEAST_RADIUS_M > within_m
        || along_rad < 0.1 && along_rad * LEAST_RADIUS_M * narrow > within_m;
    if is_far {
        return None;
    }
    Some(apart(from, to)).filter(|(flat_m, _)| *flat_m <= within_m)
}

/// Whether two places are nearer each other over the ground than this, in metres.
pub(super) fn is_within(from: Geodetic, to: Geodetic, within_m: f64) -> bool {
    apart_within(from, to, within_m).is_some_and(|(flat_m, _)| flat_m < within_m)
}

/// Whether what is at `to` is near enough for whoever walks at `from` to mind it.
fn is_noticed(from: Geodetic, to: Geodetic) -> bool {
    apart_within(from, to, NOTICE_M)
        .is_some_and(|(away_m, up_m)| away_m < NOTICE_M && up_m.abs() < NOTICE_UP_DOWN_M)
}

/// Whether a place is in one of the cars that stand at `parked`, or right beside it.
fn is_by_a_car(parked: &[Geodetic], at: Geodetic) -> bool {
    parked.iter().any(|car| {
        apart_within(at, *car, CLEAR_OF_CAR_M)
            .is_some_and(|(away_m, up_m)| away_m < CLEAR_OF_CAR_M && up_m.abs() < REACH_HEIGHT_M)
    })
}

/// A person's given name: the first word of their name.
pub(super) fn given(person: &Identity) -> &str {
    person.name.split(' ').next().unwrap_or(&person.name)
}

/// How someone on the street with a number looks, at the size of most people in metres.
pub(super) fn on_the_street(id: u64, size: Vec3) -> Appearance {
    let guise = guises::guise_of(&identity(id));
    Appearance::Figure {
        kind: StandIn::Person,
        size: guises::sized(size, &guise),
        color: guises::top_of(&guise),
        ground_drop: 0.0,
        dents: ow_session::Dents::NONE,
    }
}

impl Stretch {
    /// How far short of each end of the line people stop, in metres.
    fn short_m(&self) -> (f64, f64) {
        let short = |stop: Option<Stop>| stop.map_or(0.0, |stop| stop.crosswalk_m());
        (short(self.stops.0), short(self.stops.1))
    }

    /// Someone who sets out along it at `speed_m_s` metres per second, on
    /// the right for a `side` of 1 and on the left for -1.
    fn walker(&self, forward: bool, side: f64, speed_m_s: f64) -> Walker {
        let short_m = self.short_m();
        let length_m = ow_traffic::length_of(&self.line);
        // The same as where whoever comes the other way stops.
        let along_m = if forward {
            short_m.0.clamp(0.0, length_m * 0.5)
        } else {
            length_m - short_m.1.clamp(0.0, length_m * 0.5)
        };
        Walker {
            along_m,
            forward,
            side_m: self.side_m * side,
            short_m,
            speed_m_s,
        }
    }
}

/// Whether a place is neither on a road for cars nor in a building.
pub(super) fn is_clear_footway(town: &Town, ground: &GroundTiles, at: Geodetic) -> bool {
    !buskers::is_on_road(&town.stretches, at) && !buskers::is_in_building(ground, at)
}

/// Whether a board is before somebody who stands at a place and faces along a compass
/// direction, in radians. Both places are in metres east and north.
fn is_ahead((at, heading_rad): ((f64, f64), f64), board: (f64, f64)) -> bool {
    let (sin, cos) = heading_rad.sin_cos();
    let (east_m, north_m) = (board.0 - at.0, board.1 - at.1);
    let ahead_m = east_m * sin + north_m * cos;
    let aside_m = east_m * cos - north_m * sin;
    (0.0..BOARDS_SEEN_M).contains(&ahead_m) && aside_m.abs() < BOARDS_ASIDE_M
}

impl Town {
    /// Who is on the ground or getting up from it, and where.
    pub(super) fn fallen(&self) -> impl Iterator<Item = (u64, Geodetic)> {
        self.people
            .iter()
            .filter(|person| person.composure.is_down())
            .map(|person| (person.id, person.place))
    }

    /// Sets which draw of chance puts people on the streets.
    pub(super) fn with_chance(mut self, chance: ow_rules::ChanceRules) -> Self {
        self.chance = chance;
        self
    }

    /// Sets what people on the street go by.
    pub(super) fn with_living(mut self, rules: LivingRules) -> Self {
        self.living = rules;
        self
    }

    /// Sets what is done in the buildings people walk into.
    pub(super) fn with_halls(mut self, rules: HallRules) -> Self {
        self.halls = halls::Halls::new(rules);
        self
    }

    /// Sets how shops come and go, what runs short in them, and how festivals are kept.
    pub(super) fn with_turnover(
        mut self,
        (rules, rebuild, supply): (TenancyRules, RebuildRules, SupplyRules),
        festival: FestivalRules,
    ) -> Self {
        self.festival = festival;
        self.turnover = tenancy::Turnover::new(rules, rebuild, supply);
        self
    }

    /// Sets how the goods of shops can be taken and broken.
    pub(super) fn with_goods(mut self, rules: GoodsRules) -> Self {
        self.goods.rules = rules;
        self
    }

    /// Sets how people go out at night, how goods are brought to shops, and how people quarrel.
    pub(super) fn with_street_life(
        mut self,
        nights: NightRules,
        deliveries: DeliveryRules,
        quarrels: QuarrelRules,
    ) -> Self {
        self.nights.rules = nights;
        self.deliveries.rules = deliveries;
        self.quarrels.rules = quarrels;
        self
    }

    /// The rules of those.
    pub(super) fn street_life_rules(&self) -> [ow_rules::RuleSet; 5] {
        [
            self.nights.rules.rule_set(),
            self.deliveries.rules.rule_set(),
            self.goods.rules.rule_set(),
            self.quarrels.rules.rule_set(),
            self.living.rule_set(),
        ]
    }

    /// The rules of how shops come and go, and of what runs short in them.
    pub(super) fn turnover_rules(&self) -> [ow_rules::RuleSet; 4] {
        let turnover = &self.turnover;
        [
            turnover.rules.rule_set(),
            turnover.rebuild.rule_set(),
            turnover.supply.rule_set(),
            self.festival.rule_set(),
        ]
    }

    /// How many times its usual price fuel costs now.
    pub(super) fn fuel_dearer(&self) -> f64 {
        self.turnover.fuel_dearer()
    }

    /// The rules of the buildings people walk into.
    pub(super) fn hall_rules(&self) -> &HallRules {
        self.halls.rules()
    }

    pub(super) fn new(
        catalogue: Catalogue,
        economy: EconomyRules,
        (work, hire, fares, regard): (WorkRules, HireRules, FareRules, RegardRules),
        (rounds, till, trade): (RoundRules, TillRules, TradeRules),
        (street, running, daily, groups, life, theft): (
            StreetRules,
            RunRules,
            DailyRules,
            GroupRules,
            LifeRules,
            TheftRules,
        ),
        (conflict, law, strike): (ConflictRules, LawRules, StrikeRules),
    ) -> Self {
        Self {
            catalogue,
            economy,
            work,
            hire,
            fares,
            rounds,
            till,
            trade,
            customers: Vec::new(),
            thieves: thieves::Thieves::new(theft),
            fair_game: std::collections::BTreeSet::new(),
            regard,
            street,
            street_watch: StreetWatch::default(),
            chance: ow_rules::ChanceRules::default(),
            living: LivingRules::default(),
            happened: Vec::new(),
            calls: Vec::new(),
            overheard: overheard::Overheard::default(),
            reaction_watch: reacting::ReactionWatch::default(),
            daily,
            daily_watch: DailyWatch::default(),
            groups,
            group_watch: GroupWatch::default(),
            tours_are_on: false,
            has_looked_for_tours: false,
            guides_out: Vec::new(),
            life,
            today: 0,
            moves: Vec::new(),
            looked_for_moves: BTreeSet::new(),
            gates_met: Vec::new(),
            has_looked_for_gates: false,
            begun: Vec::new(),
            told_of: Vec::new(),
            doors: BTreeMap::new(),
            looks: 0,
            sights: Vec::new(),
            is_looked_at: false,
            is_bought_from: false,
            called_out: Vec::new(),
            running,
            run_watch: RunWatch::default(),
            race_morning: None,
            race_is_on: false,
            has_looked_for_races: false,
            arches: Vec::new(),
            markets: Vec::new(),
            trucks: Vec::new(),
            looked_for_trucks: BTreeSet::new(),
            looks_for_trucks: BTreeMap::new(),
            mail: BTreeMap::new(),
            mail_trucks: Vec::new(),
            yard_sales: Vec::new(),
            looked_for_yard_sales: BTreeSet::new(),
            looks_for_yard_sales: BTreeMap::new(),
            decked: Vec::new(),
            festival: FestivalRules::default(),
            concerts: Vec::new(),
            nights: nights::Nights::default(),
            deliveries: deliveries::Deliveries::default(),
            goods: goods::Goods::default(),
            quarrels: quarrels::Quarrels::default(),
            looked_for_markets: BTreeSet::new(),
            market_search: None,
            wet: Vec::new(),
            parked: Vec::new(),
            shops: Vec::new(),
            turnover: tenancy::Turnover::default(),
            crews: sites::Crews::default(),
            people: Vec::new(),
            riders: Vec::new(),
            passengers: Vec::new(),
            company_watch: CompanyWatch::default(),
            rider_watch: RiderWatch::default(),
            bus_stops: Vec::new(),
            boxes_down: Vec::new(),
            person_size: Vec3::ONE,
            conflict,
            law,
            strike,
            strike_watch: StrikeWatch::default(),
            blows: 0,
            blocks: Vec::new(),
            driven_on_s: BTreeMap::new(),
            officers: Vec::new(),
            last_seen: BTreeMap::new(),
            rooms_looked: BTreeMap::new(),
            room_places: 0,
            driven: BTreeMap::new(),
            eyes: Vec::new(),
            law_watch: LawWatch::default(),
            boarded: Vec::new(),
            taped: Vec::new(),
            crossing_watch: CrossingWatch::default(),
            knocked: 0,
            fines_cents: 0,
            last_thrown_m: 0.0,
            watch_ticks: 0,
            stretches: StreetMap::default(),
            since_populated: POPULATE_EVERY_TICKS,
            settled: BTreeSet::new(),
            fallen: BTreeSet::new(),
            torn: BTreeMap::new(),
            asked: BTreeMap::new(),
            asking_watch: AskingWatch::default(),
            halls: halls::Halls::new(HallRules::default()),
            shutters: shutters::Shutters::default(),
        }
    }

    /// Where a shop's keeper stands and whether there is room for a
    /// counter, from the door and the building it leads into.
    fn keeper_place(tile: &BuiltTile, place: &Place) -> Option<(Geodetic, Geodetic, f64, bool)> {
        let door = door_of(tile, place)?;
        let building = tile.buildings.get(place.building as usize)?;
        let floor = f64::from(door.floor_m);
        let at = Geodetic::from_degrees(door.point.latitude_deg, door.point.longitude_deg, floor);
        let frame = LocalFrame::at(at);
        let corners: Vec<(f64, f64)> = building
            .footprint
            .iter()
            .map(|corner| {
                let local = frame.to_local(
                    Geodetic::from_degrees(corner.latitude_deg, corner.longitude_deg, floor)
                        .to_ecef(),
                );
                (local.x, -local.z)
            })
            .collect();
        let inward = (door.inward_rad.sin(), door.inward_rad.cos());
        let reaches = |depth: f64| inside(&corners, (inward.0 * depth, inward.1 * depth));
        let deep = KEEPER_DEPTHS_M
            .iter()
            .copied()
            .find(|depth| reaches(*depth) && reaches(depth + 0.6));
        let depth = deep.unwrap_or(DOORWAY_KEEPER_M);
        Some((
            at,
            offset(&frame, inward.0 * depth, inward.1 * depth, floor),
            door.inward_rad,
            deep.is_some(),
        ))
    }

    /// Puts out a shop's keeper and counter.
    fn open_shop(
        unit: &mut ShopUnit,
        tile: &BuiltTile,
        place: &Place,
        world: &mut World,
        size: Vec3,
    ) {
        let Some((door, counter, inward_rad, room)) = Self::keeper_place(tile, place) else {
            return;
        };
        unit.door = door;
        unit.counter = counter;
        let facing_door = inward_rad + std::f64::consts::PI;
        unit.inward_rad = inward_rad;
        unit.has_room = room;
        unit.stands = true;
        unit.at_work = Some(unit.put_out_keeper(world, size));
        if room {
            let frame = LocalFrame::at(counter);
            let toward_door = (facing_door.sin(), facing_door.cos());
            let middle = offset(
                &frame,
                toward_door.0 * COUNTER_AHEAD_M,
                toward_door.1 * COUNTER_AHEAD_M,
                counter.height_m + f64::from(Prop::ShopCounter.size_m().y) * 0.5,
            );
            let (desk, _) = spawn_replicated(
                world,
                PlayServer::person_transform(middle, facing_door),
                Appearance::Primitive {
                    shape: PrimitiveShape::Prop(Prop::ShopCounter),
                    size: Prop::ShopCounter.size_m(),
                    color: COUNTER_COLOR,
                },
            );
            unit.entities.push(desk);
        }
    }

    /// Notes the roads of a tile that has just arrived, and the places
    /// along them where someone may be out walking.
    fn roads_arrive(&mut self, tile: &BuiltTile) {
        let tile_seed =
            (u64::from(tile.id.level) << 56) ^ (u64::from(tile.id.x) << 28) ^ u64::from(tile.id.y);
        let tile_seed = tile_seed ^ self.chance.salt();
        let mut stretches = Vec::new();
        let stops = stops_of(tile);
        for (number, road) in tile.roads.iter().enumerate() {
            let walked = matches!(
                road.kind,
                RoadKind::Major
                    | RoadKind::Minor
                    | RoadKind::Residential
                    | RoadKind::Service
                    | RoadKind::Path
            ) && !ow_built::is_paving_beside(road);
            let Some(first) = road.points.first().filter(|_| walked) else {
                continue;
            };
            let frame = LocalFrame::at(Geodetic::from_degrees(
                first.point.latitude_deg,
                first.point.longitude_deg,
                0.0,
            ));
            let line: Vec<(f64, f64)> = road
                .points
                .iter()
                .map(|point| {
                    let local = frame.to_local(
                        Geodetic::from_degrees(
                            point.point.latitude_deg,
                            point.point.longitude_deg,
                            0.0,
                        )
                        .to_ecef(),
                    );
                    (local.x, -local.z)
                })
                .collect();
            let length: f64 = line
                .windows(2)
                .map(|pair| hypot(pair[1].0 - pair[0].0, pair[1].1 - pair[0].1))
                .sum();
            if length < SHORTEST_STRETCH_M {
                continue;
            }
            let half_m = f64::from(road.width_m) * 0.5;
            let side_m = match road.kind {
                RoadKind::Path => (half_m - 0.5).max(0.0),
                kind => half_m + walks_beside_m(kind),
            };
            let heights: Vec<f64> = road
                .points
                .iter()
                .map(|point| f64::from(point.height_m))
                .collect();
            let mut rng = SeededRng::new(tile_seed).fork(number as u64 + 1);
            let (walker_every_m, stays_in) = if ow_built::is_street_on_foot(road) {
                (WALKER_ON_FOOT_STREET_EVERY_M, ON_FOOT_STREET_STAYS_IN)
            } else {
                (WALKER_EVERY_M, 1.0)
            };
            // With nobody about at all there is a place every so many thousand kilometres.
            let walker_every_m = walker_every_m / self.street.people.max(1e-6);
            // Nobody sets out on a short piece between two corners, but people walk along it.
            let places = if length < SHORTEST_WALK_M {
                0
            } else {
                (length / walker_every_m).floor() as usize
            };
            let is_wide_path = road.kind == RoadKind::Path && side_m >= race::WIDE_SIDE_M;
            let race_every_m = self.running.race_every_m.max(LEAST_BETWEEN_RUNNERS_M);
            let racers = if is_wide_path {
                (length / race_every_m).floor() as usize
            } else {
                0
            };
            let mut slots = (0..places + racers)
                .filter_map(|place| {
                    let races = place >= places;
                    let (place, every_m) = if races {
                        (place - places, race_every_m)
                    } else {
                        (place, walker_every_m)
                    };
                    let number = rng.next_u64();
                    let id = self.life.who_now(number, self.today);
                    let along_m = (place as f64 + rng.next_f64()) * every_m;
                    let stays_in_below = rng.next_f64() * stays_in;
                    let walker = Walker {
                        along_m,
                        forward: true,
                        side_m,
                        short_m: (0.0, 0.0),
                        speed_m_s: 0.0,
                    };
                    let ((east, north), _) = walker.place(&line)?;
                    let height_m = ow_traffic::height_on(&line, &heights, along_m)?;
                    Some(Slot {
                        id,
                        number,
                        along_m,
                        home: offset(&frame, east, north, height_m).to_ecef(),
                        height_m,
                        stays_in_below,
                        out: false,
                        has_left: false,
                        races,
                        walk: None,
                        tour: None,
                        tour_day: None,
                        regular: id,
                        habit: (self.living).habit_of(&identity(id)).filter(|_| !races),
                        kept_day: None,
                    })
                })
                .collect::<Vec<_>>();
            if (is_wide_path || ow_built::is_street_on_foot(road)) && length >= SHORTEST_TOUR_M {
                let mut rng = SeededRng::new(tile_seed ^ TOUR_SALT).fork(number as u64 + 1);
                let along_m = rng.range(0.3, 0.7) * length;
                let height_m = ow_traffic::height_on(&line, &heights, along_m);
                let walker = Walker {
                    along_m,
                    forward: true,
                    side_m: side_m * TOUR_ASIDE,
                    short_m: (0.0, 0.0),
                    speed_m_s: 0.0,
                };
                if let (Some(height_m), Some(((east, north), _))) = (height_m, walker.place(&line))
                {
                    let walk = rng.next_u64();
                    slots.push(Slot {
                        id: walk,
                        number: walk,
                        along_m,
                        home: offset(&frame, east, north, height_m).to_ecef(),
                        height_m,
                        stays_in_below: 0.0,
                        out: false,
                        has_left: false,
                        races: false,
                        walk: Some(walk),
                        tour: None,
                        tour_day: None,
                        regular: walk,
                        habit: None,
                        kept_day: None,
                    });
                }
            }
            stretches.push(Stretch {
                is_on_foot: ow_built::is_street_on_foot(road),
                kind: road.kind,
                frame,
                bounds: Stretch::bounds_of(&line),
                line,
                heights,
                side_m,
                stops: (
                    stops.get(&(number, false)).copied(),
                    stops.get(&(number, true)).copied(),
                ),
                slots,
            });
        }
        self.stretches.insert(tile.id, stretches);
    }

    /// Puts people out on the roads near `players` and takes away those
    /// far from all of them. `share` of those who could be out are, 0 to 1.
    fn populate(
        &mut self,
        (players, hour): (&[DVec3], f64),
        ceded: &[ServerArea],
        world: &mut World,
        turns: &StreetTurns,
        size: Vec3,
        physics: &mut dyn PhysicsPort,
    ) {
        let nearest = |at: DVec3| {
            players
                .iter()
                .map(|player| (*player - at).length_squared())
                .fold(f64::MAX, f64::min)
                .sqrt()
        };
        let race = self.race_morning.filter(|race| race.waves_gone > 0);
        let running = self.running;
        let tours_are_on = self.tours_are_on;
        let (day, groups) = (self.today as u64, self.groups);
        let today = self.today;
        let mut guides = self.guides_at();
        let nights = &self.nights;
        let is_wanted = |slot: &Slot| {
            let turn = turns.at(slot.home);
            if slot.walk.is_some() {
                tours_are_on && turn.has_tours && slot.tour.is_some()
            } else if slot.races {
                race.is_some_and(|race| running.is_out_in(slot.id, &race)) && turn.race.is_some()
            } else {
                slot.stays_in_below < turn.out_share
                    || turn.out_share > 0.0
                        && (slot.is_expected(hour, today) || slot.keeps_habit(hour))
                    || nights.has_out(slot.stays_in_below, slot.home, turn.outdoors)
            }
        };
        let (living, life) = (self.living, self.life);
        let crossing_watch = &mut self.crossing_watch;
        let stretches = &mut self.stretches;
        self.people.retain_mut(|person| {
            if person.hired.is_some() {
                return true;
            }
            let here = person.place.to_ecef();
            let away = nearest(here);
            if away < VANISH_BEYOND_M - COMES_IN_M {
                person.ways.comes_in = false;
            }
            let mut slot = stretches
                .get_mut(&person.tile)
                .and_then(|list| list.get_mut(person.stretch))
                .and_then(|stretch| stretch.slots.get_mut(person.slot));
            let wanted_out = slot.as_ref().is_some_and(|slot| is_wanted(slot));
            // Whoever came by bus from out of sight has no place here to go
            // back to, and is judged by where they are.
            let home = slot
                .as_ref()
                .map_or(person.place.to_ecef(), |slot| slot.home);
            let goes_past = living.goals >= 0.5
                && away > VANISH_BEYOND_M
                && !person.ways.comes_in
                && !PlayServer::is_ceded(ceded, home)
                && nearest(home) < APPEAR_WITHIN_M
                && wanted_out
                && person.is_walking()
                && person.party.is_none()
                && !person.races;
            if let Some(slot) = slot
                .as_deref_mut()
                .filter(|slot| goes_past && slot.walk.is_none())
            {
                // Somebody else comes the other way: nobody is out of sight for a moment and back
                // where they were.
                slot.turn_over(hour, today);
                person.vanish(physics, world);
                let who = life.person(slot.id, today);
                let look = on_the_street(slot.id, size);
                let toward = players.iter().min_by(|a, b| {
                    let away = |at: &DVec3| at.distance(here);
                    away(a).total_cmp(&away(b))
                });
                person.comes_in(slot.id, who, toward.copied());
                let at = PlayServer::person_transform(person.place, person.heading_rad);
                (person.entity, _) = spawn_replicated(world, at, look);
                crossing_watch.came_in += 1;
                return true;
            }
            let rim_m = if person.ways.comes_in {
                COMES_IN_M
            } else {
                0.0
            };
            let stays = !PlayServer::is_ceded(ceded, home)
                && away <= VANISH_BEYOND_M + rim_m
                && !person.home.as_ref().is_some_and(homes::Home::is_in)
                && (wanted_out
                    || person.plays()
                    || person.brings_any_mail()
                    || person.at_market
                    || person.beside().is_some()
                    || person.stay().is_some()
                    || person.waits_at_gate()
                    || person.moves_house()
                    || away <= INDOORS_BEYOND_M);
            if !stays {
                person.vanish(physics, world);
                if let Some(slot) = slot {
                    slot.out = false;
                    slot.has_left = true;
                    if living.goals >= 0.5 && !slot.races && slot.walk.is_none() {
                        // The next from here is somebody else.
                        slot.turn_over(hour, today);
                    }
                }
            }
            stays
        });
        let mut parties: Vec<(u64, Party)> = Vec::new();
        for (tile, list) in stretches.tiles_mut() {
            for (number, stretch) in list.iter_mut().enumerate() {
                let short_m = stretch.short_m();
                let on_wide_path = stretch.is_wide_path();
                for (place, slot) in stretch.slots.iter_mut().enumerate() {
                    // Most are out of sight of everybody, and nothing else is asked of them.
                    let away_m = nearest(slot.home);
                    if away_m < APPEAR_WITHIN_M {
                        slot.settle_tour(day, &groups);
                        if !slot.out && slot.id != slot.regular && slot.is_expected(hour, today) {
                            slot.id = slot.regular;
                        }
                    }
                    if slot.out
                        || away_m > APPEAR_WITHIN_M
                        || (slot.has_left && away_m < INDOORS_BEYOND_M)
                        || !is_wanted(slot)
                        || PlayServer::is_ceded(ceded, slot.home)
                        || self.people.iter().any(|person| person.id == slot.id)
                        || self.passengers.iter().any(|along| along.is(slot.id))
                    {
                        continue;
                    }
                    let tour = slot.tour.clone();
                    if tour.is_some() {
                        // One is enough for all who are near.
                        let home = Geodetic::from_ecef(slot.home);
                        let is_near = |at: &Geodetic| apart(*at, home).0 < groups.tours_apart_m;
                        if guides.iter().any(is_near) {
                            continue;
                        }
                        guides.push(home);
                    }
                    let who = self.life.person(slot.id, self.today);
                    let runs = if tour.is_some() {
                        None
                    } else if slot.races {
                        let wave = race.map_or(0, |race| running.wave_of(slot.id, &race));
                        Some(running.wave_pace_m_s(slot.id, wave))
                    } else {
                        // Whoever is on their way to a bus is not out for a run.
                        let is_out_for_it = on_wide_path || !riders::takes_buses(slot.id);
                        let runs = self.running.runs(slot.id, who.age, on_wide_path);
                        runs.filter(|_| is_out_for_it)
                    };
                    let side_m = if slot.races {
                        race::keeps_aside_m(slot.id, stretch.side_m)
                    } else if tour.is_some() {
                        stretch.side_m * TOUR_ASIDE
                    } else {
                        stretch.side_m
                    };
                    let walker = Walker {
                        along_m: slot.along_m,
                        forward: slot.id.is_multiple_of(2),
                        side_m,
                        short_m,
                        speed_m_s: runs.unwrap_or(who.walking_m_s),
                    };
                    let Some(((east, north), heading)) = walker.place(&stretch.line) else {
                        continue;
                    };
                    let at = offset(&stretch.frame, east, north, slot.height_m);
                    let mut look = on_the_street(slot.id, size);
                    if let Appearance::Figure { color, .. } = &mut look
                        && slot.races
                    {
                        *color = race::SHIRT;
                    }
                    let (entity, _) =
                        spawn_replicated(world, PlayServer::person_transform(at, heading), look);
                    slot.out = true;
                    if slot.id == slot.regular && slot.is_expected(hour, today) {
                        slot.kept_day = Some(today);
                    }
                    // Buses take people one by one.
                    let is_alone = runs.is_some() || slot.races || riders::takes_buses(slot.id);
                    let group = tour.or_else(|| {
                        let group = || groups.out_with(&self.daily, slot.id);
                        (!is_alone).then(group).flatten()
                    });
                    if let Some(group) = group {
                        parties.push((slot.id, Party::of(group)));
                    }
                    self.people.push(Person {
                        owed_s: 0.0,
                        id: slot.id,
                        identity: who,
                        tile: *tile,
                        stretch: number,
                        slot: place,
                        frame: stretch.frame,
                        line: stretch.line.clone(),
                        walker,
                        stops: stretch.stops,
                        crossing: None,
                        on_pavement: false,
                        onward: None,
                        ends_met: 0,
                        at_stop: None,
                        rest: None,
                        rested_at: None,
                        music: None,
                        party: None,
                        poses: ow_scenario::Pose::Stands,
                        runs: runs.is_some(),
                        races: slot.races,
                        on_wide_path,
                        on_path: stretch.kind == RoadKind::Path,
                        heard: Lately::default(),
                        at_market: false,
                        home: None,
                        been_to: None,
                        met: Lately::default(),
                        ways: bounds::Ways::default(),
                        gesture: None,
                        mood: ow_agents::Mood::Content,
                        hailed: None,
                        news: None,
                        done_with: None,
                        place: at,
                        heading_rad: heading,
                        aside_m: 0.0,
                        composure: Composure::Calm,
                        thrown: None,
                        fall: None,
                        ragdoll: None,
                        is_ill: false,
                        treat: None,
                        fighter: Fighter::default(),
                        foe: None,
                        hired: None,
                        trail: Trail::default(),
                        entity,
                    });
                }
            }
        }
        for (who, party) in parties {
            self.bring_company(who, party, world);
        }
    }

    /// Closes the shops and forgets the houses that have come down, and opens those that have
    /// been built again.
    fn settle_ruins(&mut self, ground: &GroundTiles, world: &mut World, size: Vec3) {
        self.fallen = ground.fallen().collect();
        self.torn.clone_from(ground.torn());
        // Which houses have a door is looked up anew.
        self.doors.clear();
        for tile in ground.built_tiles() {
            // What stands empty stays shut.
            let kept = (tile.places.iter()).filter(|place| place.letting.stage.trades());
            for place in kept {
                let is_it = |unit: &&mut ShopUnit| {
                    unit.is_indoors() && unit.tile == tile.id && unit.seed == place.seed
                };
                let Some(unit) = self.shops.iter_mut().find(is_it) else {
                    continue;
                };
                let key = (tile.id, place.building);
                let is_down = self.fallen.contains(&key)
                    || self.torn.contains_key(&key)
                        && door_of(tile, place)
                            .is_some_and(|door| ground.is_down_at(key, door.point, SHOP_DEEP_M));
                if is_down {
                    unit.clear_out(world);
                } else if !unit.is_set_up() {
                    Self::open_shop(unit, tile, place, world, size);
                }
            }
        }
    }

    /// Has a tile that has been read again be settled anew. A shop that is where it was stays
    /// open.
    pub(super) fn renew(&mut self, tile: &BuiltTile, worked: &BuiltWork, world: &mut World) {
        for unit in self.shops.iter_mut().filter(|unit| unit.tile == tile.id) {
            let trades = |place: &&Place| place.seed == unit.seed && place.letting.stage.trades();
            let mut places = tile.places.iter().filter(trades);
            let door = places.find_map(|place| Self::keeper_place(tile, place));
            if door.is_none_or(|(door, ..)| door != unit.door) {
                unit.clear_out(world);
            }
            // Whoever had a shop here is not to be found any more, neither by those who look
            // for one of its kind nor by whoever stands at the counter.
            if door.is_none() && unit.is_indoors() {
                (unit.door, unit.counter) = (NOWHERE, NOWHERE);
            }
        }
        self.halls.renew(tile.id, &worked.halls, world);
        self.doors.remove(&tile.id);
        self.mail.remove(&tile.id);
        self.settled.remove(&tile.id);
    }

    /// Puts out the shops of tiles that have arrived and notes their
    /// roads, and takes away the shops and people of tiles that have gone.
    /// Returns whether anything changed.
    fn settle(
        &mut self,
        ground: &GroundTiles,
        world: &mut World,
        size: Vec3,
        physics: &mut dyn PhysicsPort,
    ) -> bool {
        let here: BTreeSet<TileId> = ground.built_tiles().map(|tile| tile.id).collect();
        if here == self.settled {
            return false;
        }
        let gone: Vec<TileId> = self.settled.difference(&here).copied().collect();
        for unit in &mut self.shops {
            if gone.contains(&unit.tile) {
                unit.clear_out(world);
            }
        }
        for market in &mut self.markets {
            if gone.contains(&market.tile) {
                market.clear(physics);
            }
        }
        for truck in &mut self.trucks {
            if gone.contains(&truck.tile) {
                truck.clear(physics);
            }
        }
        for sale in &mut self.yard_sales {
            if gone.contains(&sale.tile) {
                sale.clear(physics);
            }
        }
        for concert in &mut self.concerts {
            if gone.contains(&concert.tile) {
                concert.clear(physics, world);
            }
        }
        for street in &mut self.decked {
            if gone.contains(&street.tile) {
                street.clear(physics, world);
            }
        }
        for arch in &mut self.arches {
            if gone.contains(&arch.tile) {
                arch.clear(physics, world);
                arch.seen = None;
            }
        }
        self.people.retain_mut(|person| {
            let leaves = gone.contains(&person.tile) && person.hired.is_none();
            if leaves {
                person.vanish(physics, world);
            }
            !leaves
        });
        for tile in ground.built_tiles() {
            if self.settled.contains(&tile.id) {
                continue;
            }
            for place in &tile.places {
                let kind = ShopKind::from_index(place.kind);
                let Some(kind) = kind.filter(|_| place.letting.stage.trades()) else {
                    continue;
                };
                let known = self
                    .shops
                    .iter()
                    .position(|unit| unit.tile == tile.id && unit.seed == place.seed);
                let index = match known {
                    Some(index) => index,
                    None => {
                        self.shops.push(ShopUnit {
                            shop: Shop::stocked(
                                kind,
                                u64::from(place.seed),
                                &self.catalogue,
                                &self.economy,
                            ),
                            tile: tile.id,
                            seed: place.seed,
                            door: NOWHERE,
                            counter: NOWHERE,
                            keeper: identity(u64::from(place.seed) ^ KEEPER_SALT),
                            inward_rad: 0.0,
                            has_room: false,
                            entities: Vec::new(),
                            at_work: None,
                            stands: false,
                            busked: None,
                            premises: Premises::Room,
                            stage: Stage::Trading,
                        });
                        self.shops.len() - 1
                    }
                };
                let unit = &mut self.shops[index];
                unit.stage = place.letting.stage;
                if !unit.is_set_up() {
                    Self::open_shop(unit, tile, place, world, size);
                }
            }
            self.roads_arrive(tile);
        }
        for tile in &gone {
            self.stretches.remove(tile);
        }
        // What has arrived may be the shops or the houses beside a footpath
        // that was looked over before.
        self.looked_for_markets = self.markets.iter().map(|market| market.tile).collect();
        // Where trucks stop does not change with what arrives later.
        self.looked_for_trucks.retain(|tile| here.contains(tile));
        self.looks_for_trucks.retain(|tile, _| here.contains(tile));
        let known = self.trucks.iter().map(|truck| truck.tile);
        self.looked_for_trucks.extend(known);
        self.looked_for_yard_sales
            .retain(|tile| here.contains(tile));
        self.looks_for_yard_sales
            .retain(|tile, _| here.contains(tile));
        let known = self.yard_sales.iter().map(|sale| sale.tile);
        self.looked_for_yard_sales.extend(known);
        self.since_populated = POPULATE_EVERY_TICKS;
        self.settled = here;
        true
    }

    /// The people on the streets within sight of any of `viewers`, given
    /// in Earth-centred metres.
    pub(super) fn entities_near<'a>(
        &'a self,
        viewers: &'a [DVec3],
    ) -> impl Iterator<Item = Entity> + 'a {
        self.people
            .iter()
            .filter(|person| {
                let at = person.place.to_ecef();
                viewers
                    .iter()
                    .any(|eye| eye.distance(at) <= VANISH_BEYOND_M)
            })
            .flat_map(|person| {
                let limbs = person.ragdoll.as_ref().map(Ragdoll::limbs);
                std::iter::once(person.entity)
                    .chain(limbs.unwrap_or_default().iter().copied())
                    .chain(person.things())
            })
    }

    /// Notes where everyone is at the end of a tick.
    fn mark_trails(&mut self, tick: u64) {
        for person in &mut self.people {
            person.trail.mark(tick, person.place);
        }
    }

    /// Where everybody is.
    pub(super) fn people_at(&self) -> impl Iterator<Item = DVec3> + '_ {
        self.people.iter().map(|person| person.place.to_ecef())
    }

    /// Where the people who stand in a walker's way are, in
    /// Earth-centred metres: everyone on their feet, if the rules have
    /// people solid. Whoever is held goes where they are taken.
    pub(super) fn people_standing(&self) -> Vec<DVec3> {
        if self.conflict.solid < 0.5 {
            return Vec::new();
        }
        self.people
            .iter()
            .filter(|person| {
                // Whoever is along steps aside for whom they go with.
                !person.composure.is_down()
                    && !person.composure.is_held()
                    && (person.hired.is_none() || person.stays_in_part())
                    && !person.sits()
            })
            .map(|person| person.place.to_ecef())
            .collect()
    }

    /// Where the people who are walking across a road are, and where they
    /// will be in a moment, so that drivers let them pass.
    pub(super) fn people_crossing(&self) -> Vec<Geodetic> {
        self.people
            .iter()
            .filter_map(|person| {
                let crossing = person
                    .crossing
                    .filter(|crossing| crossing.walking && !person.on_pavement)?;
                let (east, north) = crossing.place(person.walker.speed_m_s * EXPECTED_AFTER_S);
                Some([
                    person.place,
                    offset(&person.frame, east, north, person.place.height_m),
                ])
            })
            .flatten()
            .chain(self.following_across())
            .collect()
    }

    /// Walks everyone on the streets for `dt` seconds. People stop for
    /// anything in `in_the_way`, stand still while they are `talking` and turn back at what
    /// is `boarded`.
    fn walk(
        &mut self,
        dt: f64,
        ground: &GroundTiles,
        world: &mut World,
        in_the_way: &[Geodetic],
        talking: &[u64],
        streets: &Streets<'_>,
    ) {
        let in_groups = self.stand_in_groups();
        let mut behind: BTreeMap<u64, u32> = BTreeMap::new();
        for leader in self.people.iter().filter_map(Person::beside) {
            *behind.entry(leader).or_default() += 1;
        }
        let watch = &mut self.crossing_watch;
        let stretches = &self.stretches;
        let wet_places = &self.wet;
        watch.waiting = 0;
        // Those who stand and talk are walked round.
        let stand: Vec<Geodetic> = self
            .people
            .iter()
            .filter(|person| person.chats_with().is_some())
            .map(|person| person.place)
            .chain(in_groups)
            .collect();
        let crowd = Crowd::among(&self.people, self.street.crowding);
        for person in &mut self.people {
            if person.composure.is_down()
                || person.composure.is_fighting()
                || person.composure.is_held()
                || person.composure == Composure::Returning
            {
                person.crossing = None;
            }
            if talking.contains(&person.id)
                || person.hired.is_some()
                || person.at_stop.is_some()
                || person.rest.is_some()
                || person.music.is_some()
                || person.stands_to_look()
                || person.home.as_ref().is_some_and(homes::Home::is_in)
                || person.composure.is_down()
                || person.composure.is_fighting()
                || person.composure.is_held()
                || person.composure == Composure::Returning
            {
                continue;
            }
            let here = person.place.to_ecef();
            let Some(dt) = streets.turns.take(person.id, here, dt, &mut person.owed_s) else {
                continue;
            };
            // Someone running does not wait for anyone.
            let fleeing = person.composure.is_fleeing();
            let others: Vec<(f64, f64)> = in_the_way
                .iter()
                .filter(|_| !fleeing && !person.runs)
                .filter(|other| is_noticed(person.place, **other))
                .map(|other| {
                    let local = person.frame.to_local(other.to_ecef());
                    (local.x, -local.z)
                })
                .collect();
            let pace = if fleeing {
                self.conflict.flee_speed_times.max(1.0)
            } else {
                1.0
            };
            // Whoever has sore legs limps.
            let pace = pace * person.fighter.pace(&self.strike) * person.pace_now();
            let (pace, keeps_in_m) = crowd.as_ref().map_or((pace, 0.0), |crowd| {
                (pace * crowd.pace(person), crowd::keeps_in_m(person))
            });
            let before = person.place;
            let (position, heading_rad) = if person.crossing.is_some() {
                let speed_m_s = person.walker.speed_m_s * pace;
                let (crossed, at_lights) = (watch.crossed, watch.at_lights);
                match person.cross(dt, speed_m_s, fleeing, streets, watch) {
                    Crossed::NotYet => {}
                    Crossed::Over => {
                        // Whoever is with them has come across too.
                        let with = behind.get(&person.id).copied().unwrap_or(0);
                        watch.crossed += (watch.crossed - crossed) * with;
                        watch.at_lights += (watch.at_lights - at_lights) * with;
                        watch.went_on += u32::from(person.onward.is_some());
                        person.go_on();
                    }
                    Crossed::GaveUp => person.walker.turn_back(),
                }
                match person.crossing {
                    Some(at) => (at.place(0.0), at.heading_rad()),
                    // Where they step up may be measured in another frame.
                    None => match person.walker.place(&person.line) {
                        Some(at) => at,
                        None => continue,
                    },
                }
            } else {
                let is_shut_off = person.walker.place(&person.line).is_some_and(|at| {
                    self.boarded.iter().any(|board| {
                        if !is_within(person.place, *board, NOTICE_M) {
                            return false;
                        }
                        let up_m = board.height_m - person.place.height_m;
                        let local = person.frame.to_local(board.to_ecef());
                        (UNDERFOOT_M..OVERHEAD_M).contains(&up_m)
                            && is_ahead(at, (local.x, -local.z))
                    })
                });
                let is_taped = person
                    .walker
                    .place(&person.line)
                    .is_some_and(|(at, faces)| {
                        self.taped.iter().any(|(place, radius_m)| {
                            let local = person.frame.to_local(place.to_ecef());
                            let from = (at.0 - local.x, at.1 + local.z);
                            let towards = faces.sin_cos();
                            let ahead_m = comes_to_circle_m(from, towards, radius_m + TAPE_OFF_M);
                            ahead_m.is_some_and(|ahead_m| ahead_m < TAPE_OFF_M)
                        })
                    });
                if is_taped {
                    watch.turned_at_tape += 1;
                }
                if is_shut_off || is_taped {
                    person.walker.turn_back();
                    watch.turned_at_boards += 1;
                }
                let Some(step) = person.walker.step(dt * pace, &person.line, &others) else {
                    continue;
                };
                // A guide goes on where a path does and crosses no road.
                let goes_on = !person.leads_tour() || person.is_on_a_long_path();
                if step.at_end && !(goes_on && person.come_to_end(stretches)) {
                    watch.turned_at_ends += 1;
                    person.walker.turn_back();
                }
                match person.crossing {
                    Some(_) => (step.position, step.heading_rad),
                    None => match person.walker.place(&person.line) {
                        Some(at) => at,
                        None => continue,
                    },
                }
            };
            let wet: Vec<(f64, f64)> = wet_places
                .iter()
                .filter(|at| is_within(person.place, **at, NOTICE_M + WET_M))
                .map(|at| {
                    let local = person.frame.to_local(at.to_ecef());
                    (local.x, -local.z)
                })
                .collect();
            let mut wanted_m = going_round(position, heading_rad, &wet, WET_M);
            let mut most_m = ASIDE_M_S * dt;
            if person.runs {
                // Whoever runs goes round people and does not stop for them.
                let people: Vec<(f64, f64)> = in_the_way
                    .iter()
                    .filter(|at| is_within(person.place, **at, NOTICE_M + WET_M))
                    .map(|at| {
                        let local = person.frame.to_local(at.to_ecef());
                        (local.x, -local.z)
                    })
                    .collect();
                let round_m = going_round(position, heading_rad, &people, PASSES_M);
                if round_m.abs() > wanted_m.abs() {
                    wanted_m = round_m;
                }
                most_m *= RUNS_ASIDE_TIMES;
            }
            let stand: Vec<(f64, f64)> = stand
                .iter()
                .filter(|at| is_noticed(person.place, **at))
                .map(|at| {
                    let local = person.frame.to_local(at.to_ecef());
                    (local.x, -local.z)
                })
                .collect();
            let round_m = going_round(position, heading_rad, &stand, PASSES_M);
            if round_m.abs() > wanted_m.abs() {
                wanted_m = round_m;
            }
            if wanted_m == 0.0 {
                wanted_m = keeps_in_m;
            }
            person.aside_m += (wanted_m - person.aside_m).clamp(-most_m, most_m);
            watch.most_aside_m = watch.most_aside_m.max(person.aside_m.abs());
            let position = (
                position.0 + heading_rad.cos() * person.aside_m,
                position.1 - heading_rad.sin() * person.aside_m,
            );
            let mut place = offset(&person.frame, position.0, position.1, person.place.height_m);
            if let Some(height) =
                ground.walked_on_m(place.latitude_rad, place.longitude_rad, before.height_m)
            {
                place.height_m = height;
            }
            watch.largest_step_m = watch.largest_step_m.max(apart(before, place).0);
            person.place = place;
            person.heading_rad = heading_rad;
            if let Some(transform) = world.get_mut::<Transform>(person.entity) {
                *transform = PlayServer::person_transform(place, heading_rad);
            }
        }
    }

    /// Whether a shop of a kind has its door within `reach_m` metres of a
    /// place, open or not.
    pub(super) fn has_shop_near(&self, kind: ShopKind, place: Geodetic, reach_m: f64) -> bool {
        self.shops.iter().any(|unit| {
            let (flat, up) = apart(place, unit.door);
            unit.shop.kind == kind && flat <= reach_m && up.abs() <= PUMP_HEIGHT_M
        })
    }

    /// Where the door of the nearest shop of a kind is, and how far off, in metres.
    pub(super) fn nearest_of(&self, kind: ShopKind, place: Geodetic) -> Option<(Geodetic, f64)> {
        self.shops
            .iter()
            .filter(|unit| unit.shop.kind == kind)
            .map(|unit| (unit.door, apart(place, unit.door).0))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The open shop whose keeper is nearest a place and within reach.
    fn keeper_near(&self, place: Geodetic, reach_m: f64) -> Option<usize> {
        self.shops
            .iter()
            .enumerate()
            .filter(|(_, unit)| unit.is_set_up())
            .filter_map(|(index, unit)| Some((index, apart_within(place, unit.counter, reach_m)?)))
            .filter(|(_, (_, up))| up.abs() <= REACH_HEIGHT_M)
            .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
            .map(|(index, _)| index)
    }

    /// The person on the street nearest a place and within reach who is not
    /// along with a player.
    fn person_near(&self, place: Geodetic, reach_m: f64) -> Option<&Person> {
        self.people
            .iter()
            .filter(|person| person.hired.is_none() && !person.is_asleep())
            .filter_map(|person| Some((person, apart_within(place, person.place, reach_m)?)))
            .filter(|(_, (_, up))| up.abs() <= REACH_HEIGHT_M)
            // Whoever plays comes before those who stand round them.
            .min_by(|(a, (a_m, _)), (b, (b_m, _))| {
                b.plays().cmp(&a.plays()).then(a_m.total_cmp(b_m))
            })
            .map(|(person, _)| person)
    }

    /// Somebody of the town as a client is shown them.
    pub(super) fn person_sight(&self, id: u64) -> Option<Sight> {
        let person = self.people.iter().find(|person| person.id == id)?;
        Some(Sight::Entity(person.entity))
    }

    /// What somebody says to a player who has such a panel open, and where they stand.
    pub(super) fn told<'a>(&self, panel: &'a Panel) -> Option<(Geodetic, &'a str)> {
        let told = match panel {
            Panel::Talk { person, said } => {
                let who = self.people.iter().find(|other| other.id == *person)?;
                Some((who.place, said.as_str()))
            }
            Panel::Shop { shop, said, .. } => Some((self.shops.get(*shop)?.counter, said.as_str())),
            Panel::Fitting { at, said } => {
                let at = match at {
                    fitting::FittedAt::Salon(hall) => self.whereabouts_of(Whom::Desk(*hall))?,
                    fitting::FittedAt::Shop(shop) => self.shops.get(*shop)?.counter,
                };
                Some((at, said.as_str()))
            }
            Panel::Hall { hall, said, .. } => {
                Some((self.whereabouts_of(Whom::Desk(*hall))?, said.as_str()))
            }
            Panel::Ask { whom, said, .. } => Some((self.whereabouts_of(*whom)?, said.as_str())),
            _ => None,
        };
        told.filter(|(_, said)| !said.is_empty())
    }

    /// The nearest shop with a door to a place: its name, the compass
    /// direction to its door in radians and the distance in metres.
    fn nearest_shop(&self, place: Geodetic) -> Option<(&str, f64, f64)> {
        let frame = LocalFrame::at(place);
        self.shops
            .iter()
            .filter(|unit| unit.is_set_up())
            .map(|unit| {
                let local = frame.to_local(unit.door.to_ecef());
                (unit, local.x.atan2(-local.z), hypot(local.x, local.z))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(unit, bearing, distance)| (unit.shop.name.as_str(), bearing, distance))
    }

    /// The names of the shops that are out and where their doors are.
    pub(super) fn shop_doors(&self) -> Vec<(String, Geodetic)> {
        self.shops
            .iter()
            .filter(|unit| unit.is_set_up())
            .map(|unit| (unit.shop.name.clone(), unit.door))
            .collect()
    }

    /// Where each shopkeeper stands.
    pub(super) fn counters(&self) -> Vec<Geodetic> {
        self.shops
            .iter()
            .filter(|unit| unit.is_set_up())
            .map(|unit| unit.counter)
            .collect()
    }

    /// How many of the shops set up around the players are open at this
    /// hour of the local day.
    fn open_shops(&self, hour: f64) -> usize {
        self.shops
            .iter()
            .filter(|unit| unit.is_set_up() && unit.shop.is_open(hour, &self.economy))
            .count()
    }

    /// The number of everyone on the streets who is on their own feet, and where they are.
    pub(super) fn people_by_number(&self) -> impl Iterator<Item = (u64, Geodetic)> + '_ {
        self.people.iter().map(|person| (person.id, person.place))
    }

    /// Where everyone on the streets is.
    pub(super) fn people_places(&self) -> Vec<Geodetic> {
        self.people.iter().map(|person| person.place).collect()
    }
}

/// Why a shopkeeper will not sell, as a phrase that follows "Sorry,".
fn refusal(error: &TradeError) -> String {
    match error {
        TradeError::SoldOut(_) => "we have none of those left".to_owned(),
        TradeError::Inventory(InventoryError::CannotAfford { price_cents, .. }) => {
            format!("that is {} and you are short", money_text(*price_cents))
        }
        TradeError::Inventory(InventoryError::TooHeavy { .. }) => {
            "that is more than you can carry".to_owned()
        }
        _ => "I cannot sell you that".to_owned(),
    }
}

impl PlayServer {
    /// The townspeople, the cars in traffic and the vehicles left
    /// standing within sight of any of `viewers`, given in Earth-centred
    /// metres.
    pub(super) fn roaming_near(&self, viewers: &[DVec3]) -> Vec<Entity> {
        let cars = self
            .cars
            .iter()
            .filter(|unit| !unit.gone && unit.driver.is_none())
            .map(|unit| (unit.entity, unit.place));
        let crafts = self
            .crafts
            .iter()
            .filter(|unit| unit.rider.is_none())
            .map(|unit| (unit.entity, unit.place));
        let standing = cars.chain(crafts).filter_map(|(entity, place)| {
            let at = place.to_ecef();
            viewers
                .iter()
                .any(|eye| eye.distance(at) <= VANISH_BEYOND_M)
                .then_some(entity)
        });
        self.town
            .entities_near(viewers)
            .chain(self.traffic.entities_near(viewers))
            .chain(standing)
            .collect()
    }

    /// What a player starts with.
    pub(super) fn starting_inventory(&self) -> Inventory {
        let economy = &self.town.economy;
        let mut inventory = Inventory::new(
            (economy.starting_money * 100.0).round() as i64,
            economy.carry_kg,
        );
        if economy.starter_gear >= 0.5 {
            let gear: Vec<String> = self
                .town
                .catalogue
                .items()
                .filter(|item| {
                    // A metal detector is for whoever cares to buy one.
                    matches!(item.effect, Effect::Gear(gear) if gear != GearKind::Detector)
                })
                .map(|item| item.id.clone())
                .collect();
            for id in gear {
                // Gear too heavy for the rules in force is left behind.
                let _ = inventory.add(&id, 1, &self.town.catalogue);
            }
        }
        for (item, count) in &self.config.carries {
            // Nor is what is not in the catalogue, or too heavy with the rest.
            let _ = inventory.add(item, *count, &self.town.catalogue);
        }
        inventory.take_up(
            self.config.carries.iter().map(|(item, _)| item.as_str()),
            &self.town.catalogue,
        );
        inventory
    }

    /// True when a player carries a kind of gear.
    pub(super) fn carries_gear(&self, peer: PeerId, gear: GearKind) -> bool {
        self.players
            .get(&peer)
            .is_some_and(|player| player.inventory.has_gear(gear, &self.town.catalogue))
    }

    /// The size people are drawn at, in metres.
    pub(super) fn person_size(&self) -> Vec3 {
        Vec3::new(
            (self.character_rules.radius_m * 1.7) as f32,
            self.character_rules.height_m as f32,
            (self.character_rules.radius_m * 0.9) as f32,
        )
    }

    /// Keeps the shops and the people in step with the tiles, walks the
    /// people, closes panels their players have walked away from, and
    /// takes in lines the dialogue adapter has written.
    pub(super) fn step_town(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let hour = self.hour(context.clock.simulated_seconds());
        let size = self.person_size();
        let days = self.local_hours(context.clock.simulated_seconds()) / 24.0;
        self.town.today = days.floor() as i64;
        let settled = self.town.settle(
            &self.ground,
            context.world,
            size,
            context.ports.physics.as_mut(),
        );
        let is_as_known = self.town.fallen.iter().copied().eq(self.ground.fallen())
            && self.town.torn == *self.ground.torn();
        let has_ruins = !self.town.fallen.is_empty() || !self.town.torn.is_empty();
        if !is_as_known || (settled && has_ruins) {
            self.town.settle_ruins(&self.ground, context.world, size);
        }
        self.step_halls(context);
        self.step_goods(context);
        self.watch_uses(context);
        let known = self.town.markets.len();
        let turns = self.street_turns(context.clock.simulated_seconds());
        self.town.search_for_markets(&self.ceded, &self.ground);
        if self.town.markets.len() > known {
            self.take_aircraft_off_markets(context);
        }
        self.town.since_populated += 1;
        if self.town.since_populated >= POPULATE_EVERY_TICKS {
            self.town.since_populated = 0;
            let passed_s = dt * POPULATE_EVERY_TICKS as f64;
            let day = (self.local_hours(context.clock.simulated_seconds()) / 24.0).floor() as i64;
            self.town.keep_shops(passed_s, day);
            self.town.person_size = size;
            self.town.bus_stops = self.traffic.waiting_places();
            let players = self.watchers();
            self.town.sights = self.sights(&players);
            let crafts = self.crafts.iter().map(|unit| unit.place);
            self.town.parked = self.car_spots().chain(crafts).collect();
            self.town.set_race(turns.find(|turn| turn.race));
            self.town.set_tours(turns.any(|turn| turn.has_tours));
            let bars = self.town.set_bars_out(
                (self.local_hours(context.clock.simulated_seconds()), &turns),
                &players,
                &self.ceded,
                &self.ground,
                context.world,
            );
            if let Some((people, at)) = bars {
                let (latitude_deg, longitude_deg) = (at.latitude_deg(), at.longitude_deg());
                let line = format!(
                    "{people} people stand before a bar at {latitude_deg:.6}, {longitude_deg:.6}"
                );
                context.ports.telemetry.log(Severity::Info, "play", &line);
            }
            self.town.populate(
                (&players, hour),
                &self.ceded,
                context.world,
                &turns,
                size,
                context.ports.physics.as_mut(),
            );
            let waits = self.traffic.schools();
            let gates = self.town.set_gates_out(
                (waits.waits_most, waits.waits_s),
                &players,
                &self.ceded,
                &self.ground,
                context.world,
            );
            let tours = self.town.new_tours();
            let shown = (tours.iter())
                .map(|(many, at)| (format!("a guide shows {many} people round"), *at));
            let waited = gates
                .iter()
                .map(|(many, at)| (format!("{many} people wait before a school"), *at));
            for (what, at) in shown.chain(waited) {
                let (latitude_deg, longitude_deg) = (at.latitude_deg(), at.longitude_deg());
                let line = format!("{what} at {latitude_deg:.6}, {longitude_deg:.6}");
                context.ports.telemetry.log(Severity::Info, "play", &line);
            }
            self.town.call_out(&self.ceded, &self.ground, context.world);
            let arch = self.town.set_arches_up(
                &turns,
                &players,
                &self.ceded,
                &self.ground,
                context.ports.physics.as_mut(),
                context.world,
            );
            if let Some(at) = arch {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a race starts at {:.5}, {:.5}",
                        at.latitude_deg(),
                        at.longitude_deg()
                    ),
                );
            }
            if turns.any(|turn| turn.has_market || turn.on_stage().is_some()) {
                self.town.look_for_markets(&players);
            }
            let decked = self.town.deck_streets(
                &turns,
                &players,
                &self.ceded,
                &self.ground,
                context.ports.physics.as_mut(),
                context.world,
            );
            if let Some((garlands, at)) = decked
                && let Some(held) = turns.at(at.to_ecef()).festival
            {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "the {} is held under {garlands} garlands at {:.5}, {:.5}",
                        held.festival.name(),
                        at.latitude_deg(),
                        at.longitude_deg()
                    ),
                );
            }
            let has_festival = turns.any(|turn| turn.festival.is_some());
            let stages = if has_festival {
                self.town.stages()
            } else {
                Vec::new()
            };
            if has_festival {
                self.town.look_for_booths(&self.ground);
            }
            let market = self.town.set_markets_out(
                &turns,
                &stages,
                &players,
                context.ports.physics.as_mut(),
                context.world,
            );
            if let Some((stalls, at)) = market {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a market of {stalls} stalls is held at {:.5}, {:.5}",
                        at.latitude_deg(),
                        at.longitude_deg()
                    ),
                );
            }
            self.settle_booths(context);
            if turns.any(|turn| turn.has_trucks) {
                self.town
                    .look_for_trucks(self.kerb.places(), &players, &self.ceded, &self.ground);
            }
            let truck = self.town.set_trucks_out(
                &turns,
                &players,
                context.ports.physics.as_mut(),
                context.world,
            );
            if let Some(at) = truck {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a food truck sells at {:.5}, {:.5}",
                        at.latitude_deg(),
                        at.longitude_deg()
                    ),
                );
            }
            if turns.any(|turn| turn.yard_sales.is_some()) {
                self.town
                    .look_for_yard_sales(&players, &self.ceded, &self.ground);
            }
            let sale = self.town.set_yard_sales_out(
                &turns,
                &players,
                context.ports.physics.as_mut(),
                context.world,
            );
            if let Some(at) = sale {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a yard sale is held at {:.6}, {:.6}",
                        at.latitude_deg(),
                        at.longitude_deg()
                    ),
                );
            }
            self.set_moves_out(hour, &players, context);
            self.set_deliveries_out(hour, &players, context);
            let carrier = self.town.set_carriers_out(
                &turns,
                &players,
                &self.ceded,
                &self.ground,
                context.world,
            );
            if turns.any(|turn| turn.mail.is_some()) {
                self.town
                    .look_for_mail_trucks(self.kerb.rooms(), &self.ground);
            }
            let mail_truck = self.town.set_mail_trucks_out(
                &players,
                context.ports.physics.as_mut(),
                context.world,
            );
            if let Some(at) = mail_truck {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a mail truck stands at {:.6}, {:.6}",
                        at.latitude_deg(),
                        at.longitude_deg()
                    ),
                );
            }
            if let Some(at) = carrier {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a mail carrier is on their round at {:.6}, {:.6}",
                        at.latitude_deg(),
                        at.longitude_deg()
                    ),
                );
            }
            let concert = self.town.set_concerts_up(
                &turns,
                &players,
                &self.ceded,
                &self.ground,
                context.ports.physics.as_mut(),
                context.world,
            );
            if let Some((people, at)) = concert {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "{} {people} people at {:.5}, {:.5}",
                        match turns.at(at.to_ecef()).on_stage() {
                            Some(buskers::StageKind::Film) => "a film crew shoots a scene before",
                            _ => "a band plays to",
                        },
                        at.latitude_deg(),
                        at.longitude_deg()
                    ),
                );
            }
            self.town
                .set_buskers_out(&turns, &players, &self.ceded, &self.ground, context.world);
            self.look_for_doings((passed_s, hour), &players, context);
        }
        self.step_grips(context);
        if settled {
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "around the players {} shops have their doors open and {} people are \
                     out on the nearest streets at {:02.0}:{:02.0}; {} shops are in reach",
                    self.town.open_shops(hour),
                    self.town.people.len(),
                    hour.floor(),
                    (hour.fract() * 60.0).floor(),
                    self.town.counters().len()
                ),
            );
        }

        self.step_knocks(dt, context);
        self.step_sleep(dt, context);
        self.step_patrols(context);
        self.step_law(dt, context);
        self.step_blocks(context);
        self.step_company(dt, context);
        self.step_fares(dt, context);
        self.step_rounds(context);
        self.step_tills(dt, context);
        self.step_thieves(dt, context);

        let mut in_the_way: Vec<Geodetic> = self.players.values().map(|p| p.place).collect();
        in_the_way.extend(self.car_spots());
        in_the_way.extend(
            self.across_in_the_way()
                .map(|held| Geodetic::from_ecef(held.transform.translation)),
        );
        let mut talking = self.talked_to();
        // Whoever is with them waits.
        talking.extend(self.town.with_any_of(&talking));
        let seconds = context.clock.simulated_seconds();
        let (lights, dark) = self.traffic.lights_now(seconds);
        let mut cars = self.traffic.cars();
        cars.extend(
            self.cars
                .iter()
                .filter(|unit| !unit.gone && unit.driver.is_some())
                .map(|unit| (unit.place, unit.heading_rad, f64::from(unit.car.speed_m_s))),
        );
        self.town.wet = self
            .hydrants
            .places()
            .chain(self.gas.leaks().map(|(_, place)| place))
            .chain(self.blasts.craters())
            .collect();
        self.town.boarded = self.boards();
        self.town.taped = self.cordons.places().collect();
        let far = self.turns(context.clock.tick().0);
        self.town.walk(
            dt,
            &self.ground,
            context.world,
            &in_the_way,
            &talking,
            &Streets {
                lights,
                dark,
                cars: &cars,
                turns: &far,
            },
        );
        // With sitting down switched off there is no bench to sit on.
        let benches: Vec<super::bench::Bench> = self
            .damage
            .benches()
            .filter(|_| self.rest_rules.enabled >= 0.5)
            .collect();
        let taken = self.seats_taken();
        self.town
            .step_sitters(dt, &benches, &taken, &talking, &self.ground, context.world);
        self.town.step_parties(dt);
        let talks = self
            .town
            .step_music(dt, &turns, &talking, &self.ground, context.world);
        self.pass_on(&talks);
        self.take_goods_in(context);
        self.step_quarrels(dt, context);
        self.step_overheard(dt, context);
        self.step_reactions(dt, context);
        for at in std::mem::take(&mut self.town.boxes_down) {
            let kind = NoiseKind::Struck(Material::Wood, Material::Concrete);
            self.noise.make(kind, at, moving::BOX_DOWN_J);
        }
        self.note_music(context);
        self.note_onlookers(context);
        let stops = std::mem::take(&mut self.town.bus_stops);
        let mut open = self.traffic.open_buses();
        open.extend(self.trams.open_doors());
        open.extend(self.railway.open_doors());
        let mut tracks = self.trams.waiting_places().to_vec();
        tracks.extend(self.railway.waiting_places());
        self.town.step_riders(
            dt,
            &stops,
            &tracks,
            &open,
            |bus| {
                self.traffic.is_running(bus)
                    || self.trams.is_running(bus)
                    || self.railway.is_running(bus)
            },
            |at| self.trams.is_on_track(at) || self.railway.is_on_track(at),
            &self.ground,
            context.world,
            context.ports.physics.as_mut(),
        );
        self.town.bus_stops = stops;
        context.world.insert_resource(self.town.rider_watch);
        context.world.insert_resource(self.town.crossing_watch);
        self.town.mark_trails(context.clock.tick().0);
        self.town.dress(context.world);

        let talking: Vec<PeerId> = (self.players.iter())
            .filter(|(_, player)| player.panel == Panel::Job && self.is_in_talk(player))
            .map(|(peer, _)| *peer)
            .collect();
        let with_lifters: Vec<PeerId> = (self.players.iter())
            .filter(|(peer, player)| self.minds_lifters(**peer, player))
            .map(|(peer, _)| *peer)
            .collect();
        let by_friend: Vec<PeerId> = (self.players.iter())
            .filter(|(peer, player)| self.is_by_friend(**peer, player))
            .map(|(peer, _)| *peer)
            .collect();
        let at_prizes: Vec<(PeerId, usize)> = (self.players.iter())
            .filter_map(|(peer, player)| match player.panel {
                Panel::Prizes { counter, .. } | Panel::Guess { counter, .. }
                    if self.is_at_prizes(player, counter) =>
                {
                    Some((*peer, counter))
                }
                _ => None,
            })
            .collect();
        let answered: Vec<bool> = (0..ow_mods::MOST_MODS)
            .map(|index| self.answers_on_panel(index))
            .collect();
        for (peer, player) in &mut self.players {
            let near = match &player.panel {
                Panel::OfMod { index, .. } => answered.get(*index).copied().unwrap_or_default(),
                Panel::Closed | Panel::Bag { .. } | Panel::Wheel { .. } | Panel::Phone { .. } => {
                    true
                }
                Panel::WayOn(_) => player.hurt.is_some(),
                Panel::Job => talking.contains(peer),
                Panel::Lifters { .. } => with_lifters.contains(peer),
                Panel::Pet { pet, .. } => Self::is_at_pet(&self.pets, (*peer, player.place), *pet),
                Panel::Friend { .. } => by_friend.contains(peer),
                Panel::Chess { .. } => player.at_chess.is_some(),
                Panel::Prizes { counter, .. } | Panel::Guess { counter, .. } => {
                    at_prizes.contains(&(*peer, *counter))
                }
                Panel::Hall { hall, .. } => Self::is_at_hall(player, &self.town.halls, *hall),
                Panel::Fitting { at, .. } => match at {
                    fitting::FittedAt::Salon(hall) => {
                        Self::is_at_hall(player, &self.town.halls, *hall)
                    }
                    fitting::FittedAt::Shop(shop) => (self.town.shops.get(*shop))
                        .is_some_and(|unit| apart(player.place, unit.counter).0 <= PANEL_REACH_M),
                },
                Panel::Ask { whom, .. } => self.town.is_by_whom(player, *whom),
                Panel::House { house, .. } => Self::is_at_house(player, house, &self.houses.rules),
                Panel::Lift { block, .. } => Self::is_at_buttons(&self.blocks, player, *block),
                Panel::Car { car } => self.cars.get(*car).is_some_and(|unit| {
                    player.driving.is_none()
                        && apart(player.place, unit.place).0 <= super::CAR_REACH_M + 1.0
                }),
                Panel::Shop { shop, .. } | Panel::Till { shop, .. } => self
                    .town
                    .shops
                    .get(*shop)
                    .is_some_and(|unit| apart(player.place, unit.counter).0 <= PANEL_REACH_M),
                Panel::Talk { person, .. } => self
                    .town
                    .people
                    .iter()
                    .find(|other| other.id == *person)
                    .is_some_and(|other| apart(player.place, other.place).0 <= PANEL_REACH_M),
            };
            if !near {
                player.panel = Panel::Closed;
            }
        }

        for response in context.ports.dialogue.poll() {
            let Some(peer) = self.town.asked.remove(&response.id) else {
                continue;
            };
            let (Ok(line), Some(player)) = (response.result, self.players.get_mut(&peer)) else {
                continue;
            };
            let Some(line) = asking::presentable(&line) else {
                continue;
            };
            if let Panel::Shop { said, .. }
            | Panel::Talk { said, .. }
            | Panel::Hall { said, .. }
            | Panel::Ask { said, .. } = &mut player.panel
            {
                *said = line;
            }
        }
        self.step_asking(context);
    }

    /// The scripted line, which is shown at once. When a dialogue adapter
    /// is there it is asked for a better one, which replaces this when it
    /// comes.
    fn speak(
        &mut self,
        peer: PeerId,
        speaker: &Identity,
        situation: &str,
        topic: &Topic<'_>,
        context: &mut ServerContext<'_>,
    ) -> String {
        let scripted = say(speaker, topic);
        if context.ports.dialogue.available() {
            let id = context.ports.dialogue.request(DialogueRequest {
                speaker: speaker.name.clone(),
                situation: situation.to_owned(),
                player_line: None,
                scripted_fallback: scripted.clone(),
                max_characters: MAX_SPEECH,
            });
            self.town.asked.insert(id, peer);
        }
        scripted
    }

    /// Acts on the use control where it concerns shops and people: closes
    /// an open panel, or opens one with whoever is in reach. Returns
    /// whether the press was used up.
    pub(super) fn use_town(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let hour = self.hour(context.clock.simulated_seconds());
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        if player.panel != Panel::Closed {
            player.panel = Panel::Closed;
            return true;
        }
        if player.driving.is_some()
            || player.riding.is_some()
            || player.air.is_some()
            || player.character.mode != Mode::OnFoot
            || player.composure.is_down()
            || !player.character.is_alive()
        {
            return false;
        }
        let place = player.place;
        let sits = self
            .players
            .get(&peer)
            .is_some_and(|player| self.is_at_a_seat(player));
        if self.use_goods(peer, context) {
            return true;
        }
        if !sits && self.take_good(peer, context) {
            return true;
        }
        let keeper = self.town.keeper_near(place, KEEPER_REACH_M);
        if let Some(index) = keeper.filter(|_| !sits) {
            if self.pay_for_goods(peer, index, context) {
                return true;
            }
            let unit = &self.town.shops[index];
            if !unit.shop.is_open(hour, &self.town.economy) {
                // The prompt says it is closed; the press goes no further.
                return true;
            }
            if self.smells(peer) {
                let words = format!("{}: Not in here! You smell of skunk.", unit.shop.name);
                let until_s = context.clock.simulated_seconds() + REFUSED_FOR_S;
                if let Some(player) = self.players.get_mut(&peer) {
                    player.said = Some((words, until_s));
                }
                return true;
            }
            let thanked = self.hand_over_parcel(peer, index, context);
            let unit = &self.town.shops[index];
            let (keeper, name) = (unit.keeper.clone(), unit.shop.name.clone());
            let notice = self.town.notice_of(index);
            // What they have to say comes before how they say hello.
            let said = match thanked.or(notice.map(str::to_owned)) {
                Some(said) => said,
                None => self.speak(
                    peer,
                    &keeper,
                    &format!("Keeping the counter at {name}, greeting a customer."),
                    &Topic::Welcome { shop: &name },
                    context,
                ),
            };
            if let Some(player) = self.players.get_mut(&peer) {
                player.panel = Panel::Shop {
                    shop: index,
                    said,
                    page: 0,
                    doing: AtCounter::Buying,
                };
            }
            return true;
        }
        if self.steps_in(peer, context)
            || self.pick_up_bag(peer)
            || self.help_up(peer, context)
            || self.hand_over_order(peer, context)
            || self.use_hall(peer)
            || self.use_sitter(peer)
            || self.use_drawer(peer, context)
        {
            return true;
        }
        let before = (self.players.get(&peer)).and_then(|player| self.person_before(player));
        if let Some(person) = before {
            let (id, who) = (person.id, person.identity.clone());
            let seconds = context.clock.simulated_seconds();
            let (stance, topic) = match self.players.get(&peer) {
                Some(player) => (
                    self.stance(player, id),
                    self.greeting_for(player, id, seconds),
                ),
                None => (Stance::default(), Topic::Greeting),
            };
            let situation = match stance {
                Stance::Stranger if self.is_a_host(id) => "At home, with a visitor.",
                Stance::Stranger => "Walking down the street, stopped by a stranger.",
                Stance::Wary => {
                    "Walking down the street, stopped by someone who has done them harm."
                }
                Stance::Friend => {
                    "Walking down the street, stopped by someone who has done them a good turn."
                }
            };
            let said = self.speak(peer, &who, situation, &topic, context);
            let own = self.missions.own_of(id);
            if let Some(player) = self.players.get_mut(&peer) {
                player.panel = Panel::Talk { person: id, said };
                player.regard.greet(own, &self.town.regard);
            }
            let mut people = self.town.people.iter_mut();
            if let Some(person) = people.find(|person| person.id == id) {
                person.hailed = Some(peer);
            }
            return true;
        }
        self.use_house(peer)
    }

    /// Opens and closes the list of what a player carries.
    pub(super) fn bag_pressed(&mut self, peer: PeerId) {
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = match player.panel {
                Panel::Bag { .. } => Panel::Closed,
                _ => Panel::Bag {
                    said: String::new(),
                    page: 0,
                    how: BagUse::Using,
                },
            };
        }
    }

    /// Acts on a line chosen from the open panel: 0 closes it.
    pub(super) fn choose(
        &mut self,
        peer: PeerId,
        input: &PlayerInput,
        context: &mut ServerContext<'_>,
    ) {
        let choice = input.choice;
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        if choice == 0 {
            player.panel = Panel::Closed;
            return;
        }
        let line = usize::from(choice) - 1;
        match player.panel.clone() {
            Panel::Closed if player.driving.is_some() => {
                if line == 0 && !self.wash_from_seat(peer, context) {
                    self.hitch_from_seat(peer, context);
                }
            }
            Panel::Closed if player.at_pier.is_some() => {
                self.pick_at_pier(peer, choice);
            }
            Panel::Closed => self.choose_aboard(peer, line, context),
            Panel::WayOn(asks) => self.choose_way_on(peer, asks, line, context),
            Panel::Job => self.answer_job(peer, line, context),
            Panel::Lifters { .. } => self.choose_lifters(peer, line, input, context),
            Panel::Friend { friend, page, .. } => {
                self.hand_to_friend(peer, (friend, page), line, context);
            }
            Panel::Shop { .. } => self.choose_at_counter(peer, line, context),
            Panel::Till { .. } => self.choose_at_till(peer, line),
            Panel::Bag { .. } => self.choose_in_bag(peer, line, context),
            Panel::Wheel { page } => self.choose_on_wheel(peer, page, line, context),
            Panel::Phone { page, .. } => self.choose_on_phone(peer, page, line, context),
            Panel::Pet { pet, .. } => self.choose_for_pet(peer, pet, line, context),
            Panel::OfMod { index, panel } => {
                self.choose_on_mod_panel(peer, (index, panel), line, context);
            }
            Panel::Talk { person, .. } => self.ask(peer, person, line, context),
            Panel::Ask { whom, page, .. } => {
                self.choose_asking_of(peer, (whom, page), line, context);
            }
            Panel::Car { car } => self.choose_at_car(peer, car, line, context),
            Panel::Chess { picks, .. } => self.choose_at_chess(peer, picks, line, context),
            Panel::Prizes { counter, .. } => self.choose_prize(peer, counter, line, context),
            Panel::Guess { counter, .. } => self.guess(peer, counter, line, context),
            Panel::Hall { hall, asks, .. } => {
                self.choose_at_hall(peer, (hall, asks), line, context);
            }
            Panel::Fitting { at, .. } => self.choose_fitting(peer, at, line, context),
            Panel::House { house, doing, .. } => {
                self.choose_at_house(peer, (house, doing), line, context);
            }
            Panel::Lift { block, page } => {
                let seconds = context.clock.simulated_seconds();
                self.choose_button(peer, (block, page), line, seconds);
            }
        }
    }

    /// Buys the line `line` of a shop's stock, chosen on page `page`.
    fn buy(
        &mut self,
        peer: PeerId,
        (shop, page): (usize, usize),
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let of = self
            .players
            .get(&peer)
            .map_or(Customer::Anybody, |player| self.customer_of(player, shop));
        let grid = self.grid();
        let (Some(unit), Some(player)) =
            (self.town.shops.get_mut(shop), self.players.get_mut(&peer))
        else {
            return;
        };
        let keeper = unit.keeper.clone();
        let name = unit.shop.name.clone();
        if unit.is_indoors() && !grid.is_on_at(player.place) {
            let reason = "the power is out and the till does not work";
            let said = say(&keeper, &Topic::CannotSell { reason });
            player.panel = Panel::Shop {
                shop,
                said,
                page,
                doing: AtCounter::Buying,
            };
            return;
        }
        let outcome = unit.shop.sell_as_to(
            (line, of),
            &mut player.inventory,
            &self.town.catalogue,
            &self.town.economy,
        );
        let left = player.inventory.money_cents;
        let said = match outcome {
            Ok(receipt) => {
                let item = self
                    .town
                    .catalogue
                    .get(&receipt.item)
                    .map_or(receipt.item.clone(), |item| item.name.clone());
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a player bought a {} for {} at {name} and has {} left",
                        item.to_lowercase(),
                        money_text(receipt.paid_cents),
                        money_text(left)
                    ),
                );
                self.town.spread_word(shop, &receipt.item);
                self.speak(
                    peer,
                    &keeper,
                    &format!("Keeping the counter at {name}, having just sold a {item}."),
                    &Topic::Sold { item: &item },
                    context,
                )
            }
            Err(TradeError::NoSuchLine(_)) => return,
            Err(error) => say(
                &keeper,
                &Topic::CannotSell {
                    reason: &refusal(&error),
                },
            ),
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Shop {
                shop,
                said,
                page,
                doing: AtCounter::Buying,
            };
        }
    }

    /// Uses the line `line` of what a player carries, chosen on page `page`.
    fn use_carried(
        &mut self,
        peer: PeerId,
        page: usize,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let rode = self
            .players
            .get(&peer)
            .is_some_and(|player| player.riding.is_some());
        let used = self
            .players
            .get(&peer)
            .and_then(|player| player.inventory.stacks().get(line))
            .map(|stack| stack.item.clone());
        if let Some(said) = self.use_by_hand(peer, line, context) {
            if let Some(player) = self.players.get_mut(&peer) {
                // Whoever is off on what they took out needs the bag no more.
                player.panel = if player.riding.is_some() && !rode {
                    Panel::Closed
                } else {
                    Panel::Bag {
                        said,
                        page,
                        how: BagUse::Using,
                    }
                };
            }
            if let Some(item) = used {
                self.tell_mod_of_item(peer, &item, context);
            }
            return;
        }
        let full_tank = self.gear.jetpack.fuel_kg.max(0.0);
        let rules = self.character_rules;
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let Some(id) = player
            .inventory
            .stacks()
            .get(line)
            .map(|stack| stack.item.clone())
        else {
            return;
        };
        let name = self
            .town
            .catalogue
            .get(&id)
            .map_or(id.clone(), |item| item.name.clone());
        let said = match player.inventory.use_item(&id, &self.town.catalogue) {
            Ok(Effect::Eat { health, stamina_s }) => {
                player.character.health =
                    (player.character.health + health * rules.health).min(rules.health);
                player.character.stamina_s =
                    (player.character.stamina_s + stamina_s).min(rules.stamina_s);
                // What does someone good eases what hurts as well.
                player.fighter.injuries.treat(health);
                let lasts_s = self.town.street.ice_cream_lasts_s;
                self.equipment.eats(peer, &id, lasts_s);
                self.wildlife
                    .smells_food(player.place.to_ecef(), context.clock.simulated_seconds());
                format!("{name}: gone, and you feel better for it.")
            }
            Ok(Effect::Fuel { share }) => {
                player.tank_kg = (player.tank_kg + share * full_tank).min(full_tank);
                if let Some(super::Air::Jetpack(pack)) = &mut player.air {
                    pack.fuel_kg = player.tank_kg;
                }
                format!(
                    "{name}: poured in. The jetpack's tank is {:.0}% full.",
                    100.0 * player.tank_kg / full_tank.max(1e-6)
                )
            }
            Ok(Effect::Air { seconds }) => format!(
                "{name}: while you carry it you can stay under for {seconds:.0} seconds longer."
            ),
            Ok(Effect::Gear(gear)) => {
                format!("{name}: {}.", gear_hint(gear))
            }
            // What is held or mends has been dealt with already.
            Ok(
                Effect::None
                | Effect::Cut
                | Effect::Unbolt
                | Effect::Demolish
                | Effect::Spikes
                | Effect::Dig
                | Effect::Build
                | Effect::Mould
                | Effect::Fell
                | Effect::Look
                | Effect::Line
                | Effect::Tent
                | Effect::Skateboard
                | Effect::Skates
                | Effect::Light { .. }
                | Effect::Mend { .. }
                | Effect::Paint { .. }
                | Effect::Petrol { .. }
                | Effect::Jack
                | Effect::Wheel
                | Effect::Tune(_)
                | Effect::Pet(_)
                | Effect::Treat
                | Effect::Whistle
                | Effect::Sow(_)
                | Effect::Plant(_)
                | Effect::Water,
            ) => {
                if self.mods.answers_for(&id) {
                    format!("{name}: used.")
                } else {
                    format!("{name}: nothing to do with it here.")
                }
            }
            Err(_) => return,
        };
        player.panel = Panel::Bag {
            said,
            page,
            how: BagUse::Using,
        };
        self.tell_mod_of_item(peer, &id, context);
    }

    /// The way to the nearest shop from a place, as somebody tells it.
    fn way_to_a_shop(&self, who: &Identity, from: Geodetic) -> String {
        match self.town.nearest_shop(from) {
            // Directions are facts, so they are never reworded.
            Some((name, bearing_rad, distance_m)) => say(
                who,
                &Topic::Directions {
                    name,
                    bearing_rad,
                    distance_m,
                },
            ),
            None => say(who, &Topic::NoDirections),
        }
    }

    fn ask(&mut self, peer: PeerId, person: u64, line: usize, context: &mut ServerContext<'_>) {
        let Some(other) = self.town.people.iter().find(|other| other.id == person) else {
            return;
        };
        let who = other.identity.clone();
        let from = other.place;
        let wary = self
            .players
            .get(&peer)
            .is_some_and(|player| self.stance(player, person) == Stance::Wary);
        let said = match line {
            6 => match self.gives_flower(peer, person, wary, context) {
                Some(said) => said,
                None => return,
            },
            0..=2 | 4 if wary => say(&who, &Topic::Refusal),
            0 => {
                self.note_deed(peer, person, Deed::Talked);
                let seconds = context.clock.simulated_seconds();
                let (topic, day) = self.how_is(person, self.hour(seconds), seconds);
                let situation = format!(
                    "Stopped in the street by a stranger who asks how they are. On their mind: {}",
                    day.as_deref().unwrap_or("nothing")
                );
                let said = self.speak(peer, &who, &situation, &topic, context);
                day.map_or(said.clone(), |day| format!("{said} {day}"))
            }
            1 => self.way_to_a_shop(&who, from),
            2 => self.give_errand(peer, person, from, context),
            3 => {
                let mut people = self.town.people.iter_mut();
                if let Some(other) = people.find(|other| other.id == person && !wary) {
                    other.waves();
                }
                say(&who, &Topic::Farewell)
            }
            5 => {
                self.begin_asking(peer, Whom::Street(person), None);
                return;
            }
            4 if self.is_a_host(person) => self.ask_for_drink(peer, person),
            4 if self.town.is_playing(person) => self.give_coin(peer, person),
            4 if self.town.hire.enabled >= 0.5 => self.ask_along(peer, person, &who, context),
            _ => return,
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = if line == 3 {
                Panel::Closed
            } else {
                Panel::Talk { person, said }
            };
        }
    }

    /// What the use control would do with shops and people, if anything.
    pub(super) fn town_prompt(
        &self,
        peer: PeerId,
        player: &Player,
        (hour, seconds): (f64, f64),
    ) -> Option<String> {
        if player.panel != Panel::Closed {
            return Some(String::new());
        }
        if player.character.mode != Mode::OnFoot
            || player.air.is_some()
            || player.composure.is_down()
        {
            return None;
        }
        if let Some(prompt) = self.goods_prompt(player) {
            return Some(prompt);
        }
        let sits = self.is_at_a_seat(player);
        if let Some(prompt) = self.good_prompt(player).filter(|_| !sits) {
            return Some(prompt);
        }
        let keeper = self.town.keeper_near(player.place, KEEPER_REACH_M);
        if let Some(index) = keeper.filter(|_| !sits) {
            if let Some(prompt) = self.pay_prompt(player, index) {
                return Some(prompt);
            }
            let unit = &self.town.shops[index];
            return Some(if unit.shop.is_open(hour, &self.town.economy) {
                let what = match unit.shop.kind {
                    ShopKind::Bar => "order",
                    _ => "shop",
                };
                format!("Press E to {what} at {}", unit.shop.name)
            } else {
                unit.closed_words()
            });
        }
        if let Some(prompt) = self.shutter_prompt(player.place) {
            return Some(prompt);
        }
        if let Some(prompt) = self.quarrel_prompt(player, seconds) {
            return Some(prompt);
        }
        let at_feet = self.bag_prompt(player).or_else(|| self.help_prompt(player));
        let prompt = at_feet.or_else(|| self.order_prompt(peer, player));
        let prompt = prompt.or_else(|| self.hall_prompt(player));
        let prompt = prompt.or_else(|| self.sitter_prompt(player));
        if let Some(prompt) = prompt.or_else(|| self.drawer_prompt(player, seconds)) {
            return Some(prompt);
        }
        self.person_before(player)
            .map(|person| format!("Press E to talk to {}", given(&person.identity)))
            .or_else(|| self.house_prompt(player))
    }

    /// Whoever a player would talk to, unless a free seat is at hand and nearer: they may sit
    /// down, though somebody goes by with boxes.
    fn person_before(&self, player: &Player) -> Option<&Person> {
        let person = self.town.person_near(player.place, TALK_REACH_M)?;
        let away_m = (person.place.to_ecef()).distance(player.place.to_ecef());
        let is_nearest = self
            .seat_away_m(player)
            .is_none_or(|seat_m| away_m < seat_m);
        is_nearest.then_some(person)
    }

    /// What or whom those words are about.
    pub(super) fn town_sight(&self, peer: PeerId, player: &Player, prompt: &str) -> Option<Sight> {
        let is_goods = self
            .goods_prompt(player)
            .is_some_and(|words| words == prompt);
        if is_goods {
            return self.goods_sight(player);
        }
        if self
            .good_prompt(player)
            .is_some_and(|words| words == prompt)
        {
            return self.good_sight(player);
        }
        let keeper = self.town.keeper_near(player.place, KEEPER_REACH_M);
        if let Some(index) = keeper.filter(|_| !self.is_at_a_seat(player)) {
            return Some(Sight::spot(
                self.town.shops.get(index)?.counter,
                0.0,
                PERSON_M,
            ));
        }
        let is_said = |words: Option<String>| words.is_some_and(|words| words == prompt);
        if prompt == QUARREL_PROMPT {
            return self.quarrel_sight(player);
        }
        if is_said(self.shutter_prompt(player.place))
            || is_said(self.bag_prompt(player))
            || is_said(self.help_prompt(player))
            || is_said(self.order_prompt(peer, player))
        {
            return None;
        }
        if is_said(self.hall_prompt(player)) {
            return self.town.halls.desk_sight(player.place);
        }
        if is_said(self.sitter_prompt(player)) {
            return self.sitter_sight(player);
        }
        match self.person_before(player) {
            Some(person) => self.town.person_sight(person.id),
            None if is_said(self.house_prompt(player)) => self.house_sight(player),
            None => None,
        }
    }

    /// The lines of the panel a player has open: a heading, what was last
    /// said, then the choices.
    pub(super) fn panel_lines(&self, peer: PeerId, player: &Player, seconds: f64) -> Vec<String> {
        match &player.panel {
            Panel::OfMod { index, panel } => self.mod_panel_lines(peer, (*index, *panel)),
            Panel::Closed => Vec::new(),
            Panel::WayOn(asks) => super::hurt::ways_on::lines(*asks),
            Panel::Job => self.job_lines(player),
            Panel::Lifters { said } => self.lifter_lines(peer, said),
            Panel::Friend { friend, said, page } => self.friend_lines(player, *friend, said, *page),
            Panel::Ask { whom, page, said } => self.asking_lines_of(*whom, *page, said),
            Panel::Car { car } => self.car_panel_lines(player, *car),
            Panel::Chess { picks, said } => self.chess_lines(player, picks, said),
            Panel::Prizes { said, .. } => self.prize_lines(player, said),
            Panel::Guess { counter, said } => self.guess_lines(*counter, said),
            Panel::Hall { hall, asks, said } => self.hall_lines(player, *hall, *asks, said),
            Panel::Fitting { at, said } => self.fitting_lines(player, *at, said),
            Panel::Phone { page, said } => self.phone_lines((peer, player), *page, said, seconds),
            Panel::Pet { pet, said } => self.pet_lines(player, *pet, said),
            Panel::House { house, doing, said } => self.house_lines(player, house, *doing, said),
            Panel::Lift { block, page } => self.button_lines(*block, *page),
            Panel::Shop {
                shop,
                said,
                page,
                doing,
            } => self.counter_lines(player, *shop, said, (*page, *doing), seconds),
            Panel::Till { shop, stint } => self.till_lines(*shop, stint),
            Panel::Bag { said, page, how } => self.bag_lines(player, said, *page, *how),
            Panel::Wheel { page } => self.wheel_lines(player, *page),
            Panel::Talk { person, said } => {
                let name = self
                    .town
                    .people
                    .iter()
                    .find(|other| other.id == *person)
                    .map_or("Someone", |other| other.identity.name.as_str());
                let mut lines = vec![
                    name.to_owned(),
                    said.clone(),
                    "1 How are you?".to_owned(),
                    "2 Where is the nearest shop?".to_owned(),
                    "3 Is there any work going?".to_owned(),
                    "4 Goodbye".to_owned(),
                ];
                if self.town.is_playing(*person) {
                    lines.push(self.coin_line());
                } else if self.is_a_host(*person) {
                    lines.push("5 Could I have something to drink?".to_owned());
                } else {
                    lines.extend(self.hire_line(player, *person));
                }
                lines.push(format!("6 {}", asking::MORE));
                if Self::flower_to_give(player).is_some() {
                    lines.push(super::flowers::GIVE_LINE.to_owned());
                }
                lines.push("0 Walk away".to_owned());
                lines
            }
        }
    }

    /// The names of the shops that are out and where their doors are.
    pub fn shop_doors(&self) -> Vec<(String, Geodetic)> {
        self.town.shop_doors()
    }

    /// Where everyone on the streets is.
    pub fn people_places(&self) -> Vec<Geodetic> {
        self.town.people_places()
    }

    /// The rules of thieves.
    pub(super) fn theft_rules(&self) -> ow_rules::RuleSet {
        self.town.thieves.rules.rule_set()
    }
}

/// What a kind of gear is for, as a few words.
fn gear_hint(gear: GearKind) -> &'static str {
    match gear {
        GearKind::Parachute => "press F in the air to open it",
        GearKind::Wingsuit => "press F in a long fall to spread it",
        GearKind::Jetpack => "press F on the ground to start it",
        GearKind::Grapple => "press G to fire it where you look",
        GearKind::Rod => "press E facing the water to cast",
        GearKind::Detector => "walk over sand and grass with it, and dig where it says",
        GearKind::Board => "paddle for the beach as a wave reaches you",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_is_inside_a_footprint_or_not() {
        let square = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
        assert!(inside(&square, (2.0, 2.0)));
        assert!(!inside(&square, (5.0, 2.0)));
        assert!(!inside(&square, (2.0, -0.1)));
        assert!(!inside(&[], (0.0, 0.0)));
    }

    #[test]
    fn places_are_measured_over_the_ground_and_in_height() {
        let here = Geodetic::from_degrees(34.0, -118.5, 10.0);
        let frame = LocalFrame::at(here);
        let there = offset(&frame, 30.0, 40.0, 13.0);
        let (flat, up) = apart(here, there);
        assert!((flat - 50.0).abs() < 0.01, "{flat}");
        assert!((up - 3.0).abs() < 1e-9);
    }

    #[test]
    fn a_keeper_stands_inside_the_door_and_faces_it() {
        let id = TileId::containing(16, 34.0_f64.to_radians(), -118.5_f64.to_radians());
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 0.0));
        let corner = |east: f64, north: f64| {
            let at = offset(&frame, east, north, 0.0);
            ow_built::GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
        };
        let mut tile = BuiltTile::empty(id);
        tile.buildings.push(ow_built::Building {
            footprint: vec![
                corner(0.0, 0.0),
                corner(10.0, 0.0),
                corner(10.0, 8.0),
                corner(0.0, 8.0),
            ],
            base_m: 20.0,
            height_m: 5.0,
            roof: ow_built::Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [200, 200, 200],
            roof_color: [90, 90, 90],
            purpose: ow_built::Purpose::Other,
            style: ow_built::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        });
        // A door in the middle of the south wall.
        let place = Place {
            building: 0,
            edge: 0,
            along: 0.5,
            floor_m: 20.0,
            kind: ShopKind::Cafe.index(),
            seed: 7,
            letting: Default::default(),
        };
        let (door, counter, inward, room) = Town::keeper_place(&tile, &place).unwrap();
        assert!(room);
        assert!(inward.abs() < 0.01, "the door leads north: {inward}");
        let local = frame.to_local(counter.to_ecef());
        assert!((local.x - 5.0).abs() < 0.05 && (-local.z - 2.6).abs() < 0.05);
        assert_eq!(apart(door, counter).1, 0.0);

        // A shop too shallow for a counter keeps its keeper in the doorway.
        tile.buildings[0].footprint[2] = corner(10.0, 1.8);
        tile.buildings[0].footprint[3] = corner(0.0, 1.8);
        let (_, counter, _, room) = Town::keeper_place(&tile, &place).unwrap();
        assert!(!room);
        assert!((-frame.to_local(counter.to_ecef()).z - DOORWAY_KEEPER_M).abs() < 0.05);
    }
}
