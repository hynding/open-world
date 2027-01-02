//! The names of the models.

use crate::models::{
    airfield, apron_things, at_the_curb, attire, autumn_scares, back_of_shop, backyard, ball_games,
    balls, bank_and_desk, bar_doors, bar_rooms, bar_shelves, beach_more, beach_service,
    beauty_rooms, bed_loads, before_house, builders_yard, building_site, burial_ground, burrows,
    bushes, camera_things, canyon_finds, car_lots, ceiling_lamps, ceiling_things, child_rooms,
    children, church_rooms, city_gates, civic, class_rooms, clinic_rooms, clothes_islands,
    court_things, crew_rooms, crops, decor, deliveries, desk_things, desk_tops, dockside, dog_park,
    down_the_drain, dress, driveway, dwelling, eating_places, evening_things, exercise, fair_rides,
    farm_market, farm_things, feast, field_sports, filling_station, film_sets, film_town,
    film_work, finer_islands, fixtures, flat_halls, flower_beds, food, food_carts, food_islands,
    for_small_ones, fountains, freeway_side, front_yard, gadgets, game_rooms, garage_hooks,
    garage_walls, gates, gear, golf_things, great_signs, grown_rows, guest_pieces, hall_giants,
    hall_more, hall_pieces, hall_seats, hall_shows, hall_work, harbor, hedges, hill_plants,
    hill_walks, hill_watch, hilltops, home, home_pieces, home_rooms, hospital_door, hotel_rooms,
    house, house_corners, house_machines, house_parts, kerb, kitchens_for_many, laid_tables,
    larder, large_yard, leaves_and_spikes, left_lying, leisure, library_rooms, living, load_behind,
    loading, lounging, machines, monuments, more_seats, museum_rooms, music, old_times, on_the_bar,
    other_islands, outdoors, pantry, park_games, park_houses, parkland, party_things, pastimes,
    patio, pavement, pier, pilots_signs, play, play_ground, play_pieces, pool_side, porch,
    port_yard, public, quayside, rail_yard, roadworks, roof_and_front, roof_life, roof_lights,
    roof_machines, roof_trips, roof_work, rooms, rooms_bath, rooms_play, rooms_show, rooms_work,
    rubbish, sand, sand_play, school_yard, sculptures, services, serving, shed, shelf, shelf_food,
    shelf_goods, shiphouse, shop_doors, shop_food, shop_walls, shore_finds, sidewalk, signals,
    signs_rules, signs_warn, signs_ways, site_kit, skate_park, slope_roads, small_goods,
    smallcraft, special_shops, sport_islands, stable_things, stage_things, statues_beasts,
    statues_people, still_garden, strand, street, street_lives, street_posts, street_pots,
    street_seats, street_set, substation, sweets_and_drinks, table_tops, tools, trade, trade_carts,
    trail_things, training_rooms, utility_rooms, walls_and_gates, wear, wild_ground, wild_homes,
    wilds, winter_holidays, works_yard, workshop, workshop_kit, worktop, world_feasts, world_food,
    yard, yard_animals, yard_islands, yard_play, yard_pretty, yard_rest, yard_water, yard_work,
    young_trees,
};
use crate::solid::{Color, Solid};
use ow_math::Vec3;

macro_rules! props {
    ($($(#[$doc:meta])* $name:ident $word:literal ($wide:literal, $high:literal, $long:literal) $group:ident::$make:ident $(($style:literal))?;)*) => {
        /// One kind of thing in the model library.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Prop {
            $($(#[$doc])* $name,)*
        }

        impl Prop {
            /// Every kind of thing, in the order of their numbers. New ones go at the end.
            pub const ALL: &'static [Self] = &[$(Self::$name,)*];

            /// The word for it in item definitions and in mods.
            pub fn word(self) -> &'static str {
                match self { $(Self::$name => $word,)* }
            }

            /// How wide, how high and how long it is made, in metres.
            pub fn size_m(self) -> Vec3 {
                match self { $(Self::$name => Vec3::new($wide, $high, $long),)* }
            }

            /// Builds it in one main colour. What has a colour of its own, such as a rubber
            /// grip, keeps it.
            pub fn solid(self, color: Color) -> Solid {
                let mut solid = Solid::new();
                match self { $(Self::$name => $group::$make(&mut solid, color $(, $style)?),)* }
                solid
            }
        }
    };
}

props! {
    /// A wooden bat to hit balls with.
    Bat "bat" (0.066, 0.066, 0.84) tools::bat;
    /// An iron bar with a claw at one end and a hook at the other.
    Crowbar "crowbar" (0.03, 0.11, 0.65) tools::crowbar;
    /// A broom with its bristles away from the hand.
    Broom "broom" (0.32, 0.055, 1.3) tools::broom;
    /// A torch.
    Torch "torch" (0.056, 0.056, 0.22) tools::torch;
    /// A forked stick with a rubber band.
    Slingshot "slingshot" (0.13, 0.2, 0.05) tools::slingshot;
    /// A bow with its string, held upright.
    Bow "bow" (0.05, 1.3, 0.24) tools::bow;
    /// An arrow that points ahead.
    Arrow "arrow" (0.038, 0.034, 0.74) tools::arrow;
    /// A small can that sprays pepper.
    PepperSpray "pepper-spray" (0.05, 0.16, 0.05) tools::pepper_spray;
    /// A pair of handcuffs.
    Handcuffs "handcuffs" (0.2, 0.02, 0.09) tools::handcuffs;
    /// A gun that fires balls of paint, with its hopper on top.
    PaintMarker "paint-marker" (0.08, 0.26, 0.52) tools::paint_marker;
    /// A tube that fires a net.
    NetLauncher "net-launcher" (0.13, 0.195, 0.56) tools::net_launcher;
    /// Bolt cutters.
    Cutters "cutters" (0.17, 0.045, 0.64) tools::cutters;
    /// A sledgehammer.
    Sledgehammer "sledgehammer" (0.17, 0.07, 0.88) tools::sledgehammer;
    /// A spanner with an open end and a ring.
    Wrench "wrench" (0.075, 0.018, 0.42) tools::wrench;
    /// A skateboard on its wheels.
    Skateboard "skateboard" (0.21, 0.1, 0.8) tools::skateboard;
    /// A straw hat with a wide brim.
    SunHat "sun-hat" (0.4, 0.13, 0.42) wear::sun_hat;
    /// A cycle helmet with vents.
    CycleHelmet "cycle-helmet" (0.23, 0.17, 0.3) wear::cycle_helmet;
    /// A cap with a peak.
    Cap "cap" (0.2, 0.12, 0.29) wear::cap;
    /// A quilted jacket, laid out.
    Jacket "jacket" (0.62, 0.62, 0.12) wear::jacket;
    /// A shirt with short sleeves, laid out.
    Shirt "shirt" (0.66, 0.62, 0.05) wear::shirt;
    /// A pair of knee pads.
    KneePads "knee-pads" (0.36, 0.2, 0.15) wear::knee_pads;
    /// A bottle of water.
    Bottle "bottle" (0.066, 0.23, 0.066) food::bottle;
    /// A paper cup with a lid and a sleeve.
    Cup "cup" (0.09, 0.14, 0.09) food::cup;
    /// Half a sandwich, cut across.
    Sandwich "sandwich" (0.13, 0.06, 0.13) food::sandwich;
    /// A paper bag with fruit in it.
    FruitBag "fruit-bag" (0.2, 0.28, 0.14) food::fruit_bag;
    /// A bag from a shop, with two handles.
    ShoppingBag "shopping-bag" (0.13, 0.46, 0.28) food::shopping_bag;
    /// A first aid kit: a green case with a white cross.
    FirstAidKit "first-aid-kit" (0.26, 0.2, 0.09) gear::first_aid_kit;
    /// A towel, rolled up.
    Towel "towel" (0.4, 0.13, 0.13) gear::towel;
    /// A rope in a coil.
    RopeCoil "rope-coil" (0.36, 0.11, 0.36) gear::rope_coil;
    /// A diving mask with its snorkel.
    Snorkel "snorkel" (0.224, 0.4, 0.13) gear::snorkel;
    /// A tank of air with its harness, standing.
    ScubaTank "scuba-tank" (0.3, 0.68, 0.28) gear::scuba_tank;
    /// A square can with a spout and a handle, for fuel.
    JerryCan "jerry-can" (0.17, 0.4, 0.32) gear::jerry_can;
    /// A pack with straps, for the back.
    Pack "pack" (0.36, 0.5, 0.24) gear::pack;
    /// A jetpack: two tanks and two nozzles on a frame.
    Jetpack "jetpack" (0.5, 0.72, 0.3) gear::jetpack;
    /// A hook with four claws on a coil of line.
    Grapnel "grapnel" (0.264, 0.215, 0.321) gear::grapnel;
    /// A fishing rod with its reel.
    FishingRod "fishing-rod" (0.07, 0.12, 1.8) gear::fishing_rod;
    /// A surfboard lying down.
    Surfboard "surfboard" (0.54, 0.2, 1.95) gear::surfboard;
    /// A net folded into a bundle.
    NetBundle "net-bundle" (0.19, 0.1, 0.186) gear::net_bundle;
    /// A strip with spikes to lay across a road.
    SpikeStrip "spike-strip" (3.0, 0.06, 0.243) gear::spike_strip;
    /// A box of tools with a handle.
    Toolbox "toolbox" (0.44, 0.24, 0.2) workshop::toolbox;
    /// A tin of paint with a wire handle.
    PaintTin "paint-tin" (0.19, 0.24, 0.18) workshop::paint_tin;
    /// Gears and a belt on a tray, to tune an engine with.
    EngineKit "engine-kit" (0.42, 0.18, 0.3) workshop::engine_kit;
    /// Two brake discs with their calipers.
    BrakeKit "brake-kit" (0.34, 0.16, 0.335) workshop::brake_kit;
    /// A tyre lying down.
    Tyre "tyre" (0.64, 0.21, 0.64) workshop::tyre;
    /// A cardboard box taped shut.
    Carton "carton" (0.34, 0.24, 0.26) workshop::carton;
    /// A wooden crate of slats on a frame.
    Crate "crate" (0.6, 0.6, 0.6) workshop::crate_of_slats;
    /// A leather satchel with a flap and a strap.
    Satchel "satchel" (0.13, 0.42, 0.36) wear::satchel;
    /// A handbag.
    Handbag "handbag" (0.3, 0.34, 0.13) wear::handbag;
    /// A tennis ball with its seam.
    TennisBall "tennis-ball" (0.067, 0.067, 0.067) balls::tennis_ball;
    /// A basketball with its ribs.
    Basketball "basketball" (0.24, 0.24, 0.24) balls::basketball;
    /// A volleyball with its panels.
    Volleyball "volleyball" (0.21, 0.21, 0.21) balls::volleyball;
    /// A beach ball with stripes of six colours.
    BeachBall "beach-ball" (0.44, 0.44, 0.44) balls::beach_ball;
    /// A bench of slats between two cast ends. It and all that follow stand on the ground at
    /// zero, with their front away from the hand.
    Bench "bench" (1.7, 0.86, 0.55) street::bench;
    /// A litter bin of steel slats with a lid.
    LitterBin "litter-bin" (0.54, 0.95, 0.54) street::litter_bin;
    /// A fire hydrant with its caps on.
    Hydrant "hydrant" (0.34, 0.75, 0.34) street::hydrant;
    /// A box to post letters in.
    LetterBox "letter-box" (0.55, 1.25, 0.52) street::letter_box;
    /// A parking meter on its post.
    ParkingMeter "parking-meter" (0.17, 1.4, 0.15) street::parking_meter;
    /// A bus shelter of glass with a seat.
    BusShelter "bus-shelter" (3.4, 2.5, 1.37) street::bus_shelter;
    /// A stop sign on its post.
    StopSign "stop-sign" (0.78, 2.69, 0.075) street::stop_sign;
    /// A post with a flag that marks where a bus stops.
    BusStop "bus-stop" (0.57, 2.75, 0.18) street::bus_stop;
    /// A fountain to drink from.
    DrinkingFountain "drinking-fountain" (0.445, 0.95, 0.445) street::drinking_fountain;
    /// A hoop to lock a bicycle to.
    BicycleStand "bicycle-stand" (0.84, 0.85, 0.14) street::bicycle_stand;
    /// A pump of a gas station on its island.
    FuelPump "fuel-pump" (2.6, 2.0, 1.1) street::fuel_pump;
    /// A post that keeps cars off a path.
    Bollard "bollard" (0.19, 1.0, 0.19) street::bollard;
    /// A machine that sells cold drinks.
    VendingMachine "vending-machine" (0.95, 1.85, 0.8) street::vending_machine;
    /// A board with a map for visitors under a small roof.
    InformationBoard "information-board" (1.62, 2.0, 0.467) street::information_board;
    /// A table with a seat fixed to it on either side.
    PicnicTable "picnic-table" (1.8, 0.76, 1.64) street::picnic_table;
    /// A bed that is made, its head to the wall. It and all that follow stand on a floor at
    /// zero, with their back to a wall.
    Bed "bed" (1.5, 1.0, 2.0) home::bed;
    /// A wardrobe with two doors.
    Wardrobe "wardrobe" (1.6, 2.0, 0.6) home::wardrobe;
    /// A kitchen counter with a sink, an oven and cupboards.
    Kitchen "kitchen" (2.4, 2.1, 0.6) home::kitchen;
    /// A table laid for two.
    DiningTable "dining-table" (1.4, 0.9, 0.8) home::dining_table;
    /// A sofa for two.
    Couch "couch" (1.9, 0.82, 0.85) home::couch;
    /// A bookcase with books.
    Bookcase "bookcase" (1.0, 1.8, 0.3) home::bookcase;
    /// A counter of a shop, with its till. It and all that follow stand on the ground at zero,
    /// with their front away from the hand.
    ShopCounter "shop-counter" (1.6, 1.19, 0.5) trade::shop_counter;
    /// A guitar case lying open for coins.
    GuitarCase "guitar-case" (1.04, 0.44, 0.44) trade::guitar_case;
    /// A folding table under a cloth.
    StallTable "stall-table" (2.4, 0.82, 0.6) trade::stall_table;
    /// A panel of boards on a frame of beams, lying flat with its boards up.
    Panel "panel" (2.4, 0.1, 2.4) workshop::panel;
    /// A tower of sand, as it comes out of a bucket.
    SandTower "sand-tower" (0.24, 0.3, 0.24) sand::tower;
    /// The keep of a sandcastle, with a gate to its front.
    SandKeep "sand-keep" (0.4, 0.52, 0.4) sand::keep;
    /// A wall of sand between two towers.
    SandWall "sand-wall" (0.62, 0.17, 0.12) sand::wall;
    /// A paper flag on a stick.
    PaperFlag "paper-flag" (0.148, 0.26, 0.008) sand::flag;
    /// A toy bucket with a spade in it.
    BeachBucket "beach-bucket" (0.2, 0.26, 0.2) sand::bucket;
    /// A bench of a church, its sitters looking to the front.
    Pew "pew" (1.8, 0.95, 0.64) rooms::pew;
    /// A desk with a screen and the chair behind it.
    Workplace "workplace" (1.5, 1.19, 1.3) rooms::workplace;
    /// A desk of a classroom with its chair.
    SchoolDesk "school-desk" (0.66, 0.89, 1.0) rooms::school_desk;
    /// A small table between two chairs.
    TableForTwo "table-for-two" (1.75, 0.92, 0.72) rooms::table_for_two;
    /// A bed of a clinic, its head to the wall.
    HospitalBed "hospital-bed" (1.0, 1.05, 2.04) rooms::hospital_bed;
    /// A machine to run on.
    Treadmill "treadmill" (0.8, 1.39, 1.65) rooms::treadmill;
    /// Weights on three shelves.
    WeightRack "weight-rack" (1.79, 1.08, 0.6) rooms::weight_rack;
    /// A chair with arms and cushions.
    Armchair "armchair" (0.85, 0.86, 0.83) rooms::armchair;
    /// Three seats side by side for whoever waits.
    WaitingBench "waiting-bench" (1.7, 0.87, 0.56) rooms::waiting_bench;
    /// A plant with long leaves in a pot.
    PottedPlant "potted-plant" (0.6, 1.5, 0.6) rooms::potted_plant;
    /// A framed picture on a wall, with its label.
    Painting "painting" (1.53, 0.95, 0.06) rooms::painting;
    /// The board at the front of a classroom.
    Blackboard "blackboard" (3.0, 1.31, 0.12) rooms::blackboard;
    /// The table at the front of a church.
    Altar "altar" (2.0, 1.32, 0.96) rooms::altar;
    /// A chair to have one's hair cut in.
    BarberChair "barber-chair" (0.67, 1.2, 0.84) rooms::barber_chair;
    /// A cupboard with a mirror over it.
    Mirror "mirror" (1.16, 2.08, 0.4) rooms::mirror;
    /// The desk by the door of a building, to be asked at.
    Reception "reception" (2.4, 1.2, 0.6) rooms::reception;
    /// An axe with a wedge of steel on a shaft of wood.
    Axe "axe" (0.17, 0.03, 0.78) tools::axe;
    /// Binoculars, with the eyepieces towards the hand.
    Binoculars "binoculars" (0.17, 0.07, 0.16) tools::binoculars;
    /// A launcher with a barbed hook in its mouth and a drum of line under it.
    LineLauncher "line-launcher" (0.12, 0.17, 0.6) tools::line_launcher;
    /// A garage door of four boards. It and the next one are doors that stand shut.
    GarageDoor "garage-door" (2.7, 2.15, 0.08) house::garage_door;
    /// A door between two rooms, with a handle on both sides.
    InsideDoor "inside-door" (0.82, 2.0, 0.13) house::inside_door;
    /// A small bathroom with walls of its own, open toward the hand's far side.
    Bathroom "bathroom" (2.3, 2.2, 1.9) house::bathroom;
    /// Water that falls from a tap.
    RunningWater "running-water" (0.032, 0.2, 0.032) house::running_water;
    /// The box of an alarm with its lamp, as it hangs on a wall.
    AlarmBox "alarm-box" (0.26, 0.28, 0.12) house::alarm_box;
    /// A trolley jack to lift a car with, its bar towards the hand.
    CarJack "car-jack" (0.3, 0.43, 0.9) gear::car_jack;
    /// A wheel with its tyre, lying on its side.
    SpareWheel "spare-wheel" (0.65, 0.21, 0.65) gear::spare_wheel;
    // The second library.
    /// A box of cereal. It and all that follow stand on what is under
    /// them at zero, with their front away from the hand.
    CerealBox "cereal-box" (0.202, 0.3, 0.07) pantry::cereal_box;
    /// A tin of soup with a label.
    SoupTin "soup-tin" (0.076, 0.11, 0.075) pantry::soup_tin;
    /// A can of a cold drink.
    SodaCan "soda-can" (0.066, 0.122, 0.066) pantry::soda_can;
    /// A jar of jam with its lid on.
    Jar "jar" (0.081, 0.118, 0.081) pantry::jar;
    /// A carton of milk with a folded top.
    MilkCarton "milk-carton" (0.091, 0.25, 0.093) pantry::milk_carton;
    /// A bottle of juice.
    JuiceBottle "juice-bottle" (0.086, 0.244, 0.088) pantry::juice_bottle;
    /// A bottle of wine.
    WineBottle "wine-bottle" (0.077, 0.31, 0.077) pantry::wine_bottle;
    /// Six eggs in an open box.
    EggBox "egg-box" (0.16, 0.124, 0.141) pantry::egg_box;
    /// A loaf of bread.
    Loaf "loaf" (0.27, 0.123, 0.15) pantry::loaf;
    /// Three baguettes in a paper sleeve.
    Baguettes "baguettes" (0.177, 0.61, 0.17) pantry::baguettes;
    /// A croissant on a paper.
    Croissant "croissant" (0.15, 0.058, 0.11) pantry::croissant;
    /// A small cake with icing.
    Cupcake "cupcake" (0.074, 0.094, 0.074) pantry::cupcake;
    /// A cake on a stand with a slice cut out.
    Cake "cake" (0.304, 0.187, 0.299) pantry::cake;
    /// A pie with strips of dough across it.
    Pie "pie" (0.256, 0.052, 0.256) pantry::pie;
    /// A doughnut with icing and sprinkles.
    Doughnut "doughnut" (0.098, 0.041, 0.096) pantry::doughnut;
    /// A wheel of cheese with a wedge cut out.
    Cheese "cheese" (0.259, 0.08, 0.293) pantry::cheese;
    /// A bag of crisps.
    Crisps "crisps" (0.18, 0.25, 0.079) pantry::crisps;
    /// A bag of coffee with a clip.
    CoffeeBag "coffee-bag" (0.124, 0.236, 0.073) pantry::coffee_bag;
    /// An apple with its leaf.
    Apple "apple" (0.078, 0.082, 0.078) pantry::apple;
    /// An orange.
    Orange "orange" (0.078, 0.08, 0.078) pantry::orange;
    /// A hand of bananas.
    Bananas "bananas" (0.187, 0.076, 0.197) pantry::bananas;
    /// A pineapple.
    Pineapple "pineapple" (0.109, 0.29, 0.112) pantry::pineapple;
    /// A watermelon.
    Watermelon "watermelon" (0.314, 0.22, 0.22) pantry::watermelon;
    /// A pumpkin.
    Pumpkin "pumpkin" (0.265, 0.242, 0.269) pantry::pumpkin;
    /// A head of lettuce.
    Lettuce "lettuce" (0.158, 0.122, 0.158) pantry::lettuce;
    /// A bunch of carrots.
    Carrots "carrots" (0.099, 0.062, 0.28) pantry::carrots;
    /// A crate of round fruit.
    FruitCrate "fruit-crate" (0.42, 0.196, 0.29) pantry::fruit_crate;
    /// A crate of greens.
    GreensCrate "greens-crate" (0.42, 0.18, 0.29) pantry::greens_crate;
    /// A tub of ice cream.
    IceCreamTub "ice-cream-tub" (0.114, 0.1, 0.111) pantry::ice_cream_tub;
    /// A pizza on a board.
    Pizza "pizza" (0.364, 0.031, 0.36) pantry::pizza;
    /// A burger on a paper.
    Burger "burger" (0.15, 0.088, 0.15) pantry::burger;
    /// A hot dog with mustard.
    HotDog "hot-dog" (0.075, 0.059, 0.19) pantry::hot_dog;
    /// A bottle of sauce standing on its cap.
    SauceBottle "sauce-bottle" (0.067, 0.17, 0.069) pantry::sauce_bottle;
    /// A sack of rice.
    RiceSack "rice-sack" (0.26, 0.34, 0.166) pantry::rice_sack;
    /// Paper cups stacked on a tray.
    CupStack "cup-stack" (0.24, 0.202, 0.11) pantry::cup_stack;
    /// A rack with bottles lying in it.
    WineRack "wine-rack" (0.505, 0.505, 0.282) pantry::wine_rack;
    /// A book with its cover to the front.
    Book "book" (0.152, 0.22, 0.032) shelf::book;
    /// Books in a row, the last one leaning.
    BookRow "book-row" (0.359, 0.256, 0.153) shelf::book_row;
    /// Five books in a pile.
    BookStack "book-stack" (0.222, 0.162, 0.182) shelf::book_stack;
    /// Magazines in a pile.
    Magazines "magazines" (0.271, 0.03, 0.322) shelf::magazines;
    /// Six plates in a pile.
    Plates "plates" (0.26, 0.088, 0.256) shelf::plates;
    /// A mug.
    Mug "mug" (0.115, 0.095, 0.083) shelf::mug;
    /// A teapot.
    Teapot "teapot" (0.271, 0.168, 0.165) shelf::teapot;
    /// A frying pan.
    FryingPan "frying-pan" (0.276, 0.073, 0.459) shelf::frying_pan;
    /// A pot with its lid on.
    CookingPot "cooking-pot" (0.302, 0.186, 0.232) shelf::cooking_pot;
    /// Knives in a block of wood.
    KnifeBlock "knife-block" (0.12, 0.285, 0.186) shelf::knife_block;
    /// A toaster with two slices up.
    Toaster "toaster" (0.317, 0.225, 0.181) shelf::toaster;
    /// A kettle.
    Kettle "kettle" (0.233, 0.228, 0.164) shelf::kettle;
    /// A machine that drips coffee into a jug.
    CoffeeMachine "coffee-machine" (0.24, 0.35, 0.288) shelf::coffee_machine;
    /// A blender with something red in it.
    Blender "blender" (0.202, 0.33, 0.169) shelf::blender;
    /// A microwave oven.
    Microwave "microwave" (0.5, 0.29, 0.387) shelf::microwave;
    /// A radio with a handle.
    Radio "radio" (0.312, 0.351, 0.095) shelf::radio;
    /// A flat screen on its feet, showing the coast.
    Television "television" (1.1, 0.69, 0.207) shelf::television;
    /// A laptop standing open.
    Laptop "laptop" (0.33, 0.227, 0.298) shelf::laptop;
    /// A telephone with keys.
    Telephone "telephone" (0.19, 0.124, 0.202) shelf::telephone;
    /// A camera.
    Camera "camera" (0.137, 0.11, 0.098) shelf::camera;
    /// Headphones on a stand.
    Headphones "headphones" (0.187, 0.254, 0.107) shelf::headphones;
    /// A record player with a record on it.
    RecordPlayer "record-player" (0.44, 0.141, 0.34) shelf::record_player;
    /// A loudspeaker.
    Speaker "speaker" (0.26, 0.5, 0.274) shelf::speaker;
    /// A lamp for a table.
    TableLamp "table-lamp" (0.28, 0.42, 0.276) shelf::table_lamp;
    /// A round clock for a wall.
    WallClock "wall-clock" (0.3, 0.3, 0.036) shelf::wall_clock;
    /// An alarm clock with two bells.
    AlarmClock "alarm-clock" (0.12, 0.163, 0.054) shelf::alarm_clock;
    /// An empty vase.
    Vase "vase" (0.165, 0.25, 0.165) shelf::vase;
    /// Flowers in a glass.
    Bouquet "bouquet" (0.23, 0.385, 0.236) shelf::bouquet;
    /// Three candles on a dish.
    Candles "candles" (0.22, 0.196, 0.217) shelf::candles;
    /// A photograph of two people in a frame.
    PhotoFrame "photo-frame" (0.16, 0.197, 0.105) shelf::photo_frame;
    /// An umbrella rolled up.
    Umbrella "umbrella" (0.121, 0.854, 0.057) shelf::umbrella;
    /// A suitcase on wheels with its handle out.
    Suitcase "suitcase" (0.445, 0.974, 0.247) shelf::suitcase;
    /// A present with a bow.
    Gift "gift" (0.215, 0.233, 0.215) shelf::gift;
    /// A bottle of pills.
    PillBottle "pill-bottle" (0.053, 0.1, 0.054) shelf::pill_bottle;
    /// A bottle of soap with a pump.
    SoapBottle "soap-bottle" (0.073, 0.201, 0.078) shelf::soap_bottle;
    /// A box of tissues.
    Tissues "tissues" (0.23, 0.148, 0.121) shelf::tissues;
    /// A cactus in a pot.
    Cactus "cactus" (0.139, 0.266, 0.12) shelf::cactus;
    /// A tank with fish.
    FishTank "fish-tank" (0.62, 0.427, 0.32) shelf::fish_tank;
    /// A pair of trainers.
    Trainers "trainers" (0.198, 0.11, 0.28) dress::trainers;
    /// A pair of boots.
    Boots "boots" (0.198, 0.26, 0.28) dress::boots;
    /// A pair of sandals.
    Sandals "sandals" (0.194, 0.05, 0.27) dress::sandals;
    /// A pair of trousers.
    Trousers "trousers" (0.38, 1.0, 0.112) dress::trousers;
    /// A dress on a stand.
    Dress "dress" (0.623, 1.52, 0.486) dress::dress;
    /// A coat on a stand.
    Coat "coat" (0.653, 1.52, 0.374) dress::coat;
    /// Five shirts folded in a pile.
    FoldedShirts "folded-shirts" (0.278, 0.173, 0.328) dress::folded_shirts;
    /// A rail with clothes on hangers.
    ClothesRail "clothes-rail" (1.4, 1.5, 0.4) dress::clothes_rail;
    /// A dummy in a shirt and trousers.
    ShopDummy "shop-dummy" (0.608, 1.73, 0.387) dress::shop_dummy;
    /// A stand with a hat and a coat on it.
    HatStand "hat-stand" (0.463, 1.76, 0.55) dress::hat_stand;
    /// A pair of sunglasses.
    Sunglasses "sunglasses" (0.145, 0.047, 0.136) dress::sunglasses;
    /// An American football on a stand.
    GridironBall "gridiron-ball" (0.28, 0.192, 0.174) play::gridiron_ball;
    /// A football with panels on a stand. It does not roll.
    SoccerBall "soccer-ball" (0.221, 0.232, 0.22) play::soccer_ball;
    /// A tennis racket on its handle.
    TennisRacket "tennis-racket" (0.247, 0.678, 0.036) play::tennis_racket;
    /// Two dumbbells.
    Dumbbells "dumbbells" (0.303, 0.095, 0.26) play::dumbbells;
    /// A kettlebell.
    Kettlebell "kettlebell" (0.2, 0.259, 0.198) play::kettlebell;
    /// A pair of boxing gloves.
    BoxingGloves "boxing-gloves" (0.356, 0.29, 0.143) play::boxing_gloves;
    /// A mat rolled up.
    YogaMat "yoga-mat" (0.617, 0.148, 0.15) play::yoga_mat;
    /// A pair of fins to swim with.
    SwimFins "swim-fins" (0.467, 0.622, 0.085) play::swim_fins;
    /// A short board to ride waves lying down.
    Bodyboard "bodyboard" (0.54, 1.03, 0.06) play::bodyboard;
    /// A pair of roller skates.
    RollerSkates "roller-skates" (0.266, 0.279, 0.297) play::roller_skates;
    /// A scooter to push along with a foot.
    KickScooter "kick-scooter" (0.48, 1.02, 1.0) play::kick_scooter;
    /// A teddy bear, sitting.
    TeddyBear "teddy-bear" (0.28, 0.381, 0.246) play::teddy_bear;
    /// A toy car.
    ToyCar "toy-car" (0.103, 0.098, 0.205) play::toy_car;
    /// A toy engine with a wagon.
    ToyTrain "toy-train" (0.084, 0.136, 0.34) play::toy_train;
    /// A toy robot.
    ToyRobot "toy-robot" (0.203, 0.312, 0.101) play::toy_robot;
    /// Toy bricks, some of them built to a tower.
    ToyBricks "toy-bricks" (0.218, 0.167, 0.211) play::toy_bricks;
    /// A globe on its foot.
    Globe "globe" (0.299, 0.367, 0.28) play::globe;
    /// A guitar.
    Guitar "guitar" (0.37, 1.02, 0.114) play::guitar;
    /// Drums and cymbals with a stool.
    DrumKit "drum-kit" (1.57, 1.16, 1.18) play::drum_kit;
    /// A piano with its stool.
    Piano "piano" (1.52, 1.23, 0.9) play::piano;
    /// A chess board set for a game.
    ChessSet "chess-set" (0.4, 0.093, 0.4) play::chess_set;
    /// A pool table with its balls set up.
    PoolTable "pool-table" (1.43, 0.844, 2.52) play::pool_table;
    /// A painting on an easel.
    Easel "easel" (0.72, 1.71, 0.594) play::easel;
    /// A telescope on three legs.
    Telescope "telescope" (0.755, 1.32, 0.838) play::telescope;
    /// A hammer.
    Hammer "hammer" (0.138, 0.31, 0.037) yard::hammer;
    /// A saw.
    HandSaw "hand-saw" (0.124, 0.495, 0.032) yard::hand_saw;
    /// A drill with its battery.
    PowerDrill "power-drill" (0.075, 0.234, 0.273) yard::power_drill;
    /// Five screwdrivers in a rack.
    Screwdrivers "screwdrivers" (0.24, 0.305, 0.043) yard::screwdrivers;
    /// A ladder that stands open.
    StepLadder "step-ladder" (0.578, 1.59, 0.77) yard::step_ladder;
    /// A roller in its tray of paint.
    PaintRoller "paint-roller" (0.3, 0.136, 0.429) yard::paint_roller;
    /// A bucket with a handle.
    Pail "pail" (0.3, 0.39, 0.29) yard::pail;
    /// A lantern that is lit.
    Lantern "lantern" (0.156, 0.334, 0.146) yard::lantern;
    /// A watering can.
    WateringCan "watering-can" (0.21, 0.328, 0.507) yard::watering_can;
    /// A rake.
    GardenRake "garden-rake" (0.478, 1.6, 0.05) yard::garden_rake;
    /// A wheelbarrow full of earth.
    Wheelbarrow "wheelbarrow" (0.619, 0.647, 1.6) yard::wheelbarrow;
    /// A garden hose on its reel.
    HoseReel "hose-reel" (0.46, 0.526, 0.557) yard::hose_reel;
    /// A gnome for a garden.
    GardenGnome "garden-gnome" (0.238, 0.464, 0.176) yard::garden_gnome;
    /// Three pots with young plants.
    Seedlings "seedlings" (0.4, 0.26, 0.14) yard::seedlings;
    /// A traffic cone.
    TrafficCone "traffic-cone" (0.36, 0.705, 0.36) yard::traffic_cone;
    /// A pallet of boards.
    Pallet "pallet" (1.2, 0.143, 1.0) yard::pallet;
    /// A steel drum.
    OilDrum "oil-drum" (0.584, 0.88, 0.578) yard::oil_drum;
    /// A bed covered in cloth with a buttoned head.
    SoftBed "soft-bed" (1.51, 1.01, 1.97) living::soft_bed;
    /// A bed of brass bars with a quilt.
    BrassBed "brass-bed" (1.5, 1.0, 1.99) living::brass_bed;
    /// Two beds, one over the other.
    BunkBed "bunk-bed" (1.02, 1.7, 2.06) living::bunk_bed;
    /// A bed for a baby.
    Cot "cot" (0.725, 0.9, 1.28) living::cot;
    /// A sofa of leather with rolled arms.
    LeatherSofa "leather-sofa" (1.88, 0.825, 0.843) living::leather_sofa;
    /// A light sofa on thin legs.
    SlimSofa "slim-sofa" (1.88, 0.827, 0.82) living::slim_sofa;
    /// A chair with wings beside the head.
    WingChair "wing-chair" (0.76, 1.15, 0.747) living::wing_chair;
    /// A chair that rocks.
    RockingChair "rocking-chair" (0.54, 1.12, 0.852) living::rocking_chair;
    /// A high round stool.
    BarStool "bar-stool" (0.4, 0.74, 0.4) living::bar_stool;
    /// Shelves with books, pots and boxes.
    OpenShelves "open-shelves" (1.0, 1.8, 0.3) living::open_shelves;
    /// A low cupboard with a television on it.
    TelevisionStand "television-stand" (1.5, 1.16, 0.417) living::television_stand;
    /// A low table with magazines and a bowl of fruit.
    CoffeeTable "coffee-table" (1.1, 0.515, 0.6) living::coffee_table;
    /// A chest of drawers with a picture and a vase on it.
    ChestOfDrawers "chest-of-drawers" (1.05, 1.17, 0.488) living::chest_of_drawers;
    /// A small table with a lamp and books.
    BedsideTable "bedside-table" (0.45, 0.973, 0.432) living::bedside_table;
    /// A desk with a laptop, a lamp and a chair.
    WritingDesk "writing-desk" (1.2, 1.19, 0.841) living::writing_desk;
    /// A round table with two chairs.
    RoundTable "round-table" (1.39, 0.987, 0.792) living::round_table;
    /// A refrigerator with notes on its door.
    Refrigerator "refrigerator" (0.75, 1.78, 0.721) living::refrigerator;
    /// A washing machine with a basket on it.
    WashingMachine "washing-machine" (0.6, 1.06, 0.608) living::washing_machine;
    /// A lamp on a tall foot.
    FloorLamp "floor-lamp" (0.4, 1.55, 0.4) living::floor_lamp;
    /// A lamp on a bow of steel.
    ArcLamp "arc-lamp" (0.932, 1.78, 0.315) living::arc_lamp;
    /// A rug with a border. People walk over it.
    Rug "rug" (2.09, 0.017, 1.4) living::rug;
    /// A round rug of rings. People walk over it.
    RoundRug "round-rug" (1.8, 0.015, 1.8) living::round_rug;
    /// A fireplace with a fire and a shelf over it.
    Fireplace "fireplace" (1.5, 1.42, 0.4) living::fireplace;
    /// A picture of a pier at sunset, at the height of eyes.
    PierPicture "pier-picture" (0.9, 0.6, 0.036) living::picture(0);
    /// A picture of somebody, at the height of eyes.
    Portrait "portrait" (0.5, 0.66, 0.038) living::picture(1);
    /// A picture of shapes, at the height of eyes.
    ShapesPicture "shapes-picture" (0.7, 0.7, 0.038) living::picture(2);
    /// A round mirror at the height of eyes.
    RoundMirror "round-mirror" (0.66, 0.656, 0.03) living::round_mirror;
    /// A shelf on a wall with books and a cactus.
    WallShelf "wall-shelf" (0.9, 0.434, 0.22) living::wall_shelf;
    /// A fern in a pot on legs.
    Fern "fern" (0.636, 0.966, 0.663) living::fern;
    /// A plant with broad leaves in a round pot.
    BroadPlant "broad-plant" (0.786, 1.07, 0.873) living::broad_plant;
    /// A basket with crumpled paper.
    WasteBasket "waste-basket" (0.29, 0.315, 0.29) living::waste_basket;
    /// A basket with clothes in it.
    LaundryBasket "laundry-basket" (0.42, 0.544, 0.502) living::laundry_basket;
    /// A bed for a dog with a bone in it.
    DogBed "dog-bed" (0.69, 0.17, 0.85) living::dog_bed;
    /// A cabinet of four drawers.
    FilingCabinet "filing-cabinet" (0.47, 1.32, 0.638) public::filing_cabinet;
    /// A water cooler with its bottle.
    WaterCooler "water-cooler" (0.384, 1.36, 0.36) public::water_cooler;
    /// A copying machine.
    Photocopier "photocopier" (0.66, 1.06, 0.673) public::photocopier;
    /// A white board on wheels.
    Whiteboard "whiteboard" (1.68, 1.9, 0.518) public::whiteboard;
    /// A long table with six chairs.
    MeetingTable "meeting-table" (2.3, 0.93, 1.89) public::meeting_table;
    /// A machine that gives out cash.
    CashMachine "cash-machine" (0.62, 1.68, 0.64) public::cash_machine;
    /// A rope between two posts of brass.
    QueueRope "queue-rope" (1.72, 1.0, 0.312) public::queue_rope;
    /// A drip on its stand.
    DripStand "drip-stand" (0.549, 1.96, 0.523) public::drip_stand;
    /// A wheelchair.
    Wheelchair "wheelchair" (0.633, 0.968, 1.11) public::wheelchair;
    /// A trolley with what a nurse needs.
    MedicalTrolley "medical-trolley" (0.742, 1.01, 0.43) public::medical_trolley;
    /// A skeleton on a stand, as doctors and schools have.
    Skeleton "skeleton" (0.488, 1.81, 0.44) public::skeleton;
    /// Scales with a rule for height.
    HospitalScales "hospital-scales" (0.5, 1.9, 0.42) public::hospital_scales;
    /// A stand with an open book.
    Lectern "lectern" (0.62, 1.24, 0.508) public::lectern;
    /// Rows of small candles.
    CandleRack "candle-rack" (0.9, 1.06, 0.35) public::candle_rack;
    /// A basin of stone for baptisms.
    Font "font" (0.84, 1.0, 0.84) public::font;
    /// A head of marble on a pillar.
    Bust "bust" (0.44, 1.61, 0.44) public::bust;
    /// A knot of metal on a plinth.
    Sculpture "sculpture" (0.786, 1.5, 0.703) public::sculpture;
    /// A glass case with an old jar in it.
    DisplayCase "display-case" (0.7, 1.51, 0.6) public::display_case;
    /// A bicycle that stays where it is.
    ExerciseBike "exercise-bike" (0.48, 1.29, 1.02) public::exercise_bike;
    /// A bench with a barbell.
    WeightBench "weight-bench" (1.9, 1.25, 1.33) public::weight_bench;
    /// A bag to box with on its frame.
    PunchingBag "punching-bag" (0.891, 2.13, 0.888) public::punching_bag;
    /// A rowing machine.
    RowingMachine "rowing-machine" (0.6, 0.983, 2.06) public::rowing_machine;
    /// Three large balls in a rack.
    GymBalls "gym-balls" (0.533, 1.8, 0.594) public::gym_balls;
    /// A hotel's trolley with bags on it.
    LuggageTrolley "luggage-trolley" (1.05, 1.75, 0.6) public::luggage_trolley;
    /// Eight lockers, one of them open.
    Lockers "lockers" (1.2, 1.86, 0.705) public::lockers;
    /// A board with notices, at the height of eyes.
    NoticeBoard "notice-board" (1.5, 0.95, 0.046) public::notice_board;
    /// A fire extinguisher.
    FireExtinguisher "fire-extinguisher" (0.198, 0.597, 0.202) public::fire_extinguisher;
    /// A map of the world, at the height of eyes.
    WorldMap "world-map" (1.94, 1.13, 0.03) public::world_map;
    /// A chair with a hood to dry hair.
    HairDryer "hair-dryer" (0.65, 1.64, 0.63) public::hair_dryer;
    /// A basin to wash hair in, with its chair.
    WashBasin "wash-basin" (0.65, 1.13, 1.18) public::wash_basin;
    /// A rack with rolled towels.
    TowelRack "towel-rack" (0.87, 1.38, 0.34) public::towel_rack;
    /// A flag on a pole that stands in a room.
    HallFlag "hall-flag" (0.525, 2.3, 0.32) public::hall_flag;
    /// A cupboard with cold drinks.
    DrinksCooler "drinks-cooler" (0.8, 1.97, 0.651) fixtures::drinks_cooler;
    /// A chest with ice cream.
    FreezerChest "freezer-chest" (1.42, 0.94, 0.664) fixtures::freezer_chest;
    /// A glass case with cakes and bread.
    BakeryCase "bakery-case" (1.42, 1.26, 0.613) fixtures::bakery_case;
    /// A trolley to push through a shop.
    ShoppingCart "shopping-cart" (0.554, 1.04, 0.943) fixtures::shopping_cart;
    /// Baskets in a pile.
    ShoppingBaskets "shopping-baskets" (0.461, 0.602, 0.315) fixtures::shopping_baskets;
    /// A rack with postcards that turns.
    PostcardRack "postcard-rack" (0.435, 1.71, 0.41) fixtures::postcard_rack;
    /// A rack with papers and magazines.
    MagazineRack "magazine-rack" (1.07, 1.5, 0.36) fixtures::magazine_rack;
    /// A cafe's coffee machine with cups on it.
    EspressoMachine "espresso-machine" (0.78, 0.545, 0.552) fixtures::espresso_machine;
    /// A board on a wall with what there is to eat.
    MenuBoard "menu-board" (1.7, 0.7, 0.044) fixtures::menu_board;
    /// A machine with gum in a ball of glass.
    GumballMachine "gumball-machine" (0.34, 1.21, 0.331) fixtures::gumball_machine;
    /// A cabinet with a game in it.
    ArcadeMachine "arcade-machine" (0.69, 1.8, 0.74) fixtures::arcade_machine;
    /// A box that plays records.
    Jukebox "jukebox" (0.84, 1.41, 0.56) fixtures::jukebox;
    /// Four surfboards in a rack.
    BoardRack "board-rack" (1.6, 2.2, 0.4) fixtures::board_rack;
    /// Shelves with packets and tins on both sides.
    ShopShelves "shop-shelves" (1.31, 1.58, 0.7) fixtures::shop_shelves;
    /// A table with books in piles.
    BookTable "book-table" (1.2, 0.963, 0.76) fixtures::book_table;
    /// Tools hung on a board, at the height of eyes.
    ToolBoard "tool-board" (1.3, 1.0, 0.089) fixtures::tool_board;
    /// Reels of wire and rope.
    CableReels "cable-reels" (1.04, 1.26, 0.371) fixtures::cable_reels;
    /// Cut flowers in buckets.
    FlowerStand "flower-stand" (1.1, 0.787, 0.6) fixtures::flower_stand;
    /// A bench bent from bands of steel.
    SteelBench "steel-bench" (1.64, 0.865, 0.532) pavement::steel_bench;
    /// A bench of stone and wood without a back.
    StoneBench "stone-bench" (1.7, 0.455, 0.525) pavement::stone_bench;
    /// A round litter bin with a dome.
    DomeBin "dome-bin" (0.54, 0.95, 0.54) pavement::dome_bin;
    /// Two bins, one of them for bottles and paper.
    TwinBin "twin-bin" (1.04, 1.07, 0.505) pavement::twin_bin;
    /// Three boxes that sell newspapers.
    NewsBoxes "news-boxes" (1.24, 1.13, 0.424) pavement::news_boxes;
    /// A cabinet for whatever runs under a street.
    UtilityBox "utility-box" (1.04, 1.29, 0.5) pavement::utility_box;
    /// A clock on a pillar.
    StreetClock "street-clock" (0.8, 3.63, 0.468) pavement::street_clock;
    /// A board before a shop with what it has today.
    PavementSign "pavement-sign" (0.6, 0.959, 0.656) pavement::pavement_sign;
    /// A round tub with a small tree.
    RoundPlanter "round-planter" (0.96, 1.68, 0.96) pavement::round_planter;
    /// A trough with flowers.
    FlowerTrough "flower-trough" (1.8, 0.958, 0.7) pavement::flower_trough;
    /// A cafe table under a parasol.
    ParasolTable "parasol-table" (2.4, 2.54, 2.4) pavement::parasol_table;
    /// A chair of a cafe.
    CafeChair "cafe-chair" (0.444, 0.904, 0.472) pavement::cafe_chair;
    /// A barrier with stripes and a lamp.
    RoadBarrier "road-barrier" (2.0, 1.23, 0.597) pavement::road_barrier;
    /// A container for rubbish.
    Dumpster "dumpster" (1.98, 1.29, 1.17) pavement::dumpster;
    /// A small house on a post with books anybody may take.
    BookHouse "book-house" (0.609, 1.7, 0.46) pavement::book_house;
    /// A milk bottle of wood to throw balls at.
    MilkBottle "milk-bottle" (0.112, 0.25, 0.112) pier::milk_bottle;
    /// A ring of rope to throw.
    RopeRing "rope-ring" (0.176, 0.024, 0.176) pier::rope_ring;
    /// A balloon filled with air.
    ToyBalloon "toy-balloon" (0.24, 0.276, 0.24) pier::toy_balloon;
    /// A dart with its point away from the hand.
    Dart "dart" (0.03, 0.03, 0.155) pier::dart;
    /// A gopher that looks out of a hole.
    Gopher "gopher" (0.134, 0.192, 0.15) pier::gopher;
    /// A mallet with a soft head.
    SoftMallet "soft-mallet" (0.14, 0.103, 0.44) pier::soft_mallet;
    /// The claw of a crane for toys on its rod.
    CraneClaw "crane-claw" (0.15, 0.8, 0.13) pier::crane_claw;
    /// A dolphin of plush.
    PlushDolphin "plush-dolphin" (0.18, 0.18, 0.4) pier::plush_dolphin;
    /// An octopus of plush.
    PlushOctopus "plush-octopus" (0.29, 0.24, 0.29) pier::plush_octopus;
    /// A stall of a fair, open in front, with prizes on its walls.
    FairStall "fair-stall" (3.0, 2.79, 3.77) pier::fair_stall;
    /// A shelf for bottles to throw balls at.
    BottleShelf "bottle-shelf" (2.3, 2.45, 0.665) pier::bottle_shelf;
    /// A table with rows of bottles to throw rings over.
    BottleTable "bottle-table" (1.6, 1.02, 1.4) pier::bottle_table;
    /// A board for balloons to throw darts at.
    DartBoard "dart-board" (2.22, 2.4, 0.09) pier::dart_board;
    /// A lane to roll balls up, with a board of cups.
    BallLane "ball-lane" (0.9, 2.41, 3.04) pier::ball_lane;
    /// The case of a claw for toys.
    ClawCase "claw-case" (0.98, 2.36, 1.09) pier::claw_case;
    /// A lawn with nine holes for gophers.
    GopherGarden "gopher-garden" (1.0, 2.155, 1.04) pier::gopher_garden;
    /// The cabinet of a video game with a dark screen.
    GameCabinet "game-cabinet" (0.75, 1.85, 0.74) pier::game_cabinet;
    /// A sign to give way on its post: a triangle that stands on its point.
    GiveWaySign "give-way-sign" (0.824, 2.976, 0.075) street::give_way_sign;
    // The third library.
    /// A pear with its leaf.
    Pear "pear" (0.072, 0.104, 0.07) larder::pear;
    /// A bunch of grapes.
    Grapes "grapes" (0.098, 0.058, 0.186) larder::grapes;
    /// Strawberries in an open box.
    Strawberries "strawberries" (0.174, 0.09, 0.124) larder::strawberries;
    /// An avocado and half of another.
    Avocados "avocados" (0.148, 0.067, 0.092) larder::avocados;
    /// Six tomatoes on their vine.
    Tomatoes "tomatoes" (0.191, 0.07, 0.116) larder::tomatoes;
    /// Three ears of corn.
    Corn "corn" (0.186, 0.047, 0.221) larder::corn;
    /// A head of broccoli.
    Broccoli "broccoli" (0.152, 0.145, 0.152) larder::broccoli;
    /// Three peppers.
    Peppers "peppers" (0.177, 0.105, 0.157) larder::peppers;
    /// Mushrooms in an open box.
    Mushrooms "mushrooms" (0.174, 0.079, 0.124) larder::mushrooms;
    /// A packet of spaghetti.
    Pasta "pasta" (0.08, 0.26, 0.045) larder::pasta;
    /// A bag of flour.
    Flour "flour" (0.111, 0.186, 0.074) larder::flour;
    /// A jar of honey.
    Honey "honey" (0.091, 0.111, 0.093) larder::honey;
    /// A bottle of olive oil.
    OliveOil "olive-oil" (0.06, 0.27, 0.065) larder::olive_oil;
    /// Six jars of spices in a rack.
    SpiceJars "spice-jars" (0.208, 0.23, 0.061) larder::spice_jars;
    /// A tin of fish.
    FishTin "fish-tin" (0.108, 0.03, 0.064) larder::fish_tin;
    /// Butter on a dish with a knife.
    Butter "butter" (0.184, 0.073, 0.1) larder::butter;
    /// Four pots of yogurt.
    Yogurts "yogurts" (0.142, 0.072, 0.144) larder::yogurts;
    /// A box of tea.
    TeaBox "tea-box" (0.15, 0.102, 0.082) larder::tea_box;
    /// A bar of chocolate.
    Chocolate "chocolate" (0.082, 0.021, 0.165) larder::chocolate;
    /// A glass jar of sweets.
    SweetJar "sweet-jar" (0.132, 0.217, 0.132) larder::sweet_jar;
    /// A tub of popcorn.
    Popcorn "popcorn" (0.14, 0.214, 0.14) larder::popcorn;
    /// A pretzel on a paper.
    Pretzel "pretzel" (0.18, 0.043, 0.15) larder::pretzel;
    /// Four muffins in a tin.
    Muffins "muffins" (0.2, 0.082, 0.2) larder::muffins;
    /// A plate of cookies.
    Cookies "cookies" (0.24, 0.054, 0.24) larder::cookies;
    /// Six macarons in a box.
    Macarons "macarons" (0.224, 0.052, 0.064) larder::macarons;
    /// Lollipops in a block of wood.
    Lollipops "lollipops" (0.22, 0.229, 0.1) larder::lollipops;
    /// An ice cream with two scoops, in a stand.
    IceCreamCone "ice-cream-cone" (0.09, 0.271, 0.09) larder::ice_cream_cone;
    /// Sushi on a board.
    Sushi "sushi" (0.27, 0.059, 0.15) larder::sushi;
    /// Three tacos on a plate.
    Tacos "tacos" (0.25, 0.073, 0.25) larder::tacos;
    /// Noodles in a deep bowl.
    Noodles "noodles" (0.251, 0.095, 0.197) larder::noodles;
    /// A steak with potatoes and beans.
    Steak "steak" (0.28, 0.047, 0.28) larder::steak;
    /// A bowl of salad.
    Salad "salad" (0.26, 0.13, 0.256) larder::salad;
    /// A pile of pancakes with syrup.
    Pancakes "pancakes" (0.25, 0.095, 0.25) larder::pancakes;
    /// Fries in a sleeve of card.
    Fries "fries" (0.12, 0.161, 0.046) larder::fries;
    /// A roast chicken on a dish.
    RoastChicken "roast-chicken" (0.38, 0.142, 0.26) larder::roast_chicken;
    /// Fried eggs with bacon and toast.
    Breakfast "breakfast" (0.26, 0.046, 0.26) larder::breakfast;
    /// A glass of beer.
    BeerGlass "beer-glass" (0.115, 0.156, 0.083) larder::beer_glass;
    /// Six bottles in a carrier.
    SixPack "six-pack" (0.206, 0.262, 0.146) larder::six_pack;
    /// A bottle in a bucket of ice.
    Champagne "champagne" (0.207, 0.348, 0.2) larder::champagne;
    /// A milkshake with cream.
    Milkshake "milkshake" (0.08, 0.246, 0.08) larder::milkshake;
    /// A jug of lemonade with a glass.
    Lemonade "lemonade" (0.248, 0.192, 0.11) larder::lemonade;
    /// Bottles of water wrapped together.
    WaterPack "water-pack" (0.276, 0.269, 0.144) larder::water_pack;
    /// A cocktail with a paper umbrella.
    Cocktail "cocktail" (0.145, 0.175, 0.114) larder::cocktail;
    /// A cup of coffee on its saucer.
    Latte "latte" (0.16, 0.071, 0.163) larder::latte;
    /// A small box of juice with a straw.
    JuiceBox "juice-box" (0.054, 0.15, 0.045) larder::juice_box;
    /// A bed with four posts and a cloth over its head.
    PosterBed "poster-bed" (1.5, 1.8, 1.99) dwelling::poster_bed;
    /// A low bed of boards.
    SlatBed "slat-bed" (1.5, 1.0, 1.99) dwelling::slat_bed;
    /// A sofa of woven cane.
    WickerSofa "wicker-sofa" (1.86, 0.815, 0.805) dwelling::wicker_sofa;
    /// A sofa with buttons and high arms.
    ButtonSofa "button-sofa" (1.87, 0.823, 0.85) dwelling::button_sofa;
    /// A deep chair with its footrest out.
    Recliner "recliner" (0.91, 1.12, 1.24) dwelling::recliner;
    /// A bag of beans to sink into.
    Beanbag "beanbag" (0.815, 0.75, 0.807) dwelling::beanbag;
    /// A round stool for the feet.
    Footstool "footstool" (0.557, 0.408, 0.56) dwelling::footstool;
    /// A chair for a table.
    DiningChair "dining-chair" (0.43, 0.943, 0.483) dwelling::dining_chair;
    /// A baby's chair with a tray.
    HighChair "high-chair" (0.512, 1.06, 0.586) dwelling::high_chair;
    /// A table of glass with a vase.
    GlassTable "glass-table" (1.4, 1.01, 0.8) dwelling::glass_table;
    /// A table with a bench on either side.
    BenchTable "bench-table" (1.4, 0.845, 0.8) dwelling::bench_table;
    /// A wardrobe with a mirror.
    MirrorWardrobe "mirror-wardrobe" (1.6, 2.0, 0.59) dwelling::mirror_wardrobe;
    /// A cabinet with china behind glass.
    ChinaCabinet "china-cabinet" (1.0, 1.8, 0.3) dwelling::china_cabinet;
    /// A long low cupboard with a lamp on it.
    Sideboard "sideboard" (1.5, 1.11, 0.44) dwelling::sideboard;
    /// Shoes on two shelves.
    ShoeRack "shoe-rack" (0.86, 0.575, 0.32) dwelling::shoe_rack;
    /// A trolley with bottles and glasses.
    BarCart "bar-cart" (0.753, 1.01, 0.45) dwelling::bar_cart;
    /// A table with a mirror, and its stool.
    DressingTable "dressing-table" (1.0, 1.45, 0.65) dwelling::dressing_table;
    /// An open chest full of toys.
    ToyChest "toy-chest" (0.76, 0.785, 0.5) dwelling::toy_chest;
    /// A kitchen with a deep sink and open shelves.
    FarmKitchen "farm-kitchen" (2.4, 2.1, 0.607) dwelling::farm_kitchen;
    /// A cooker with an oven.
    Cooker "cooker" (0.6, 1.07, 0.635) dwelling::cooker;
    /// An open dishwasher with plates in it.
    Dishwasher "dishwasher" (0.6, 0.85, 1.07) dwelling::dishwasher;
    /// A dryer with folded clothes on it.
    TumbleDryer "tumble-dryer" (0.6, 1.05, 0.626) dwelling::tumble_dryer;
    /// An ironing board with an iron.
    IroningBoard "ironing-board" (1.27, 1.13, 0.354) dwelling::ironing_board;
    /// A vacuum cleaner.
    VacuumCleaner "vacuum-cleaner" (0.3, 1.19, 0.479) dwelling::vacuum_cleaner;
    /// A fan on a stand.
    ElectricFan "electric-fan" (0.44, 1.26, 0.4) dwelling::electric_fan;
    /// An iron stove with a fire in it.
    WoodStove "wood-stove" (0.58, 2.01, 0.481) dwelling::wood_stove;
    /// A sewing machine on its table.
    SewingTable "sewing-table" (0.9, 1.05, 0.429) dwelling::sewing_table;
    /// A mirror with rays round it, at the height of eyes.
    SunMirror "sun-mirror" (0.72, 0.72, 0.038) decor::sun_mirror;
    /// A poster of a wave, at the height of eyes.
    SurfPoster "surf-poster" (0.6, 0.84, 0.028) decor::surf_poster;
    /// A woven cloth on a rod, at the height of eyes.
    Tapestry "tapestry" (1.0, 0.792, 0.045) decor::tapestry;
    /// Five painted plates, at the height of eyes.
    WallPlates "wall-plates" (0.82, 0.478, 0.02) decor::wall_plates;
    /// A clock with a bird in it, at the height of eyes.
    CuckooClock "cuckoo-clock" (0.403, 0.785, 0.217) decor::cuckoo_clock;
    /// A lamp on a wall, at the height of eyes.
    WallLamp "wall-lamp" (0.19, 0.3, 0.214) decor::wall_lamp;
    /// Hooks with keys and a hat, at the height of eyes.
    KeyRack "key-rack" (0.7, 0.475, 0.159) decor::key_rack;
    /// A calendar, at the height of eyes.
    Calendar "calendar" (0.34, 0.596, 0.022) decor::calendar;
    /// Three pictures that make one, at the height of eyes.
    ThreePictures "three-pictures" (0.99, 0.6, 0.037) decor::three_pictures;
    /// A tall clock with a pendulum.
    GrandfatherClock "grandfather-clock" (0.5, 2.06, 0.308) decor::grandfather_clock;
    /// Posts for a cat to climb and scratch.
    CatTree "cat-tree" (0.67, 1.41, 0.507) decor::cat_tree;
    /// A plant with stiff upright leaves.
    SnakePlant "snake-plant" (0.387, 1.2, 0.387) decor::snake_plant;
    /// A small tree with broad leaves.
    RubberPlant "rubber-plant" (0.722, 1.57, 0.618) decor::rubber_plant;
    /// An orchid in flower.
    Orchid "orchid" (0.405, 0.565, 0.28) decor::orchid;
    /// A tiny old tree in a tray.
    Bonsai "bonsai" (0.359, 0.36, 0.2) decor::bonsai;
    /// Three fat little plants in pots.
    Succulents "succulents" (0.31, 0.095, 0.088) decor::succulents;
    /// A bird in a cage on a stand.
    BirdCage "bird-cage" (0.4, 1.49, 0.4) decor::bird_cage;
    /// Moss and ferns under glass.
    Terrarium "terrarium" (0.27, 0.31, 0.267) decor::terrarium;
    /// A mixer with its bowl.
    StandMixer "stand-mixer" (0.239, 0.355, 0.376) worktop::stand_mixer;
    /// A press for coffee.
    CoffeePress "coffee-press" (0.152, 0.256, 0.105) worktop::coffee_press;
    /// Plates and cups that dry in a rack.
    DishRack "dish-rack" (0.46, 0.266, 0.32) worktop::dish_rack;
    /// Spoons and a whisk in a jar.
    Utensils "utensils" (0.155, 0.388, 0.119) worktop::utensils;
    /// A board with bread and a knife.
    CuttingBoard "cutting-board" (0.38, 0.092, 0.25) worktop::cutting_board;
    /// A bowl of fruit.
    FruitBowl "fruit-bowl" (0.3, 0.212, 0.297) worktop::fruit_bowl;
    /// Four glasses for wine.
    WineGlasses "wine-glasses" (0.181, 0.19, 0.179) worktop::wine_glasses;
    /// Scales with a dish.
    KitchenScales "kitchen-scales" (0.24, 0.218, 0.238) worktop::kitchen_scales;
    /// A wok with vegetables in it.
    Wok "wok" (0.35, 0.139, 0.568) worktop::wok;
    /// Toothbrushes in a cup.
    Toothbrushes "toothbrushes" (0.117, 0.198, 0.134) worktop::toothbrushes;
    /// Rolls of paper in a pile.
    ToiletRolls "toilet-rolls" (0.232, 0.202, 0.115) worktop::toilet_rolls;
    /// Three bottles for the hair.
    Shampoo "shampoo" (0.186, 0.2, 0.04) worktop::shampoo;
    /// A bottle of scent.
    Perfume "perfume" (0.107, 0.11, 0.035) worktop::perfume;
    /// A duck for the bath.
    RubberDuck "rubber-duck" (0.09, 0.116, 0.148) worktop::rubber_duck;
    /// A dryer for hair on its stand.
    BlowDryer "blow-dryer" (0.133, 0.215, 0.186) worktop::blow_dryer;
    /// A brush and a comb.
    Hairbrush "hairbrush" (0.157, 0.04, 0.232) worktop::hairbrush;
    /// Scales to stand on.
    BathScales "bath-scales" (0.31, 0.05, 0.31) worktop::bath_scales;
    /// Folded towels with a sponge and a brush.
    BathSet "bath-set" (0.3, 0.213, 0.222) worktop::bath_set;
    /// A tablet on a stand.
    Tablet "tablet" (0.25, 0.184, 0.103) gadgets::tablet;
    /// A game console with two controllers.
    GameConsole "game-console" (0.335, 0.065, 0.325) gadgets::game_console;
    /// A printer with a page coming out.
    Printer "printer" (0.42, 0.366, 0.481) gadgets::printer;
    /// A computer with its screen and keys.
    DesktopComputer "desktop-computer" (0.72, 0.48, 0.375) gadgets::desktop_computer;
    /// A projector for films.
    Projector "projector" (0.3, 0.128, 0.257) gadgets::projector;
    /// A small aircraft with four rotors.
    Drone "drone" (0.437, 0.12, 0.454) gadgets::drone;
    /// A lamp with wax that rises in it.
    LavaLamp "lava-lamp" (0.12, 0.354, 0.118) gadgets::lava_lamp;
    /// A lamp with a jointed arm.
    DeskLamp "desk-lamp" (0.17, 0.433, 0.301) gadgets::desk_lamp;
    /// A telephone on its charger.
    MobilePhone "mobile-phone" (0.08, 0.158, 0.079) gadgets::mobile_phone;
    /// A house in the snow in a ball of glass.
    SnowGlobe "snow-globe" (0.116, 0.132, 0.116) gadgets::snow_globe;
    /// A box with a dancer in it.
    MusicBox "music-box" (0.201, 0.197, 0.169) gadgets::music_box;
    /// A clock for the shelf over a fire.
    MantelClock "mantel-clock" (0.34, 0.22, 0.132) gadgets::mantel_clock;
    /// An open box with rings and pearls.
    JewelleryBox "jewellery-box" (0.24, 0.234, 0.221) gadgets::jewellery_box;
    /// An old typewriter with a page in it.
    Typewriter "typewriter" (0.407, 0.335, 0.34) gadgets::typewriter;
    /// A model of a ship under sail.
    ModelShip "model-ship" (0.396, 0.34, 0.11) gadgets::model_ship;
    /// A pig to save coins in.
    PiggyBank "piggy-bank" (0.116, 0.155, 0.213) gadgets::piggy_bank;
    /// A glass with sand that runs.
    Hourglass "hourglass" (0.096, 0.17, 0.095) gadgets::hourglass;
    /// A cup won at something.
    Trophy "trophy" (0.217, 0.264, 0.138) gadgets::trophy;
    /// A flat machine that cleans floors.
    RobotCleaner "robot-cleaner" (0.34, 0.105, 0.35) gadgets::robot_cleaner;
    /// A watch on its cushion.
    Watch "watch" (0.09, 0.098, 0.096) attire::watch;
    /// A necklace on a dummy's neck.
    Necklace "necklace" (0.162, 0.235, 0.126) attire::necklace;
    /// A pair of shoes with high heels.
    HighHeels "high-heels" (0.184, 0.134, 0.263) attire::high_heels;
    /// A scarf over a rail.
    Scarf "scarf" (0.26, 0.443, 0.197) attire::scarf;
    /// A hat with a wide brim turned up.
    CowboyHat "cowboy-hat" (0.34, 0.154, 0.4) attire::cowboy_hat;
    /// Ties on a wheel.
    Ties "ties" (0.24, 0.582, 0.24) attire::ties;
    /// A long bag for sport.
    DuffelBag "duffel-bag" (0.5, 0.339, 0.29) attire::duffel_bag;
    /// A top with a hood on a stand.
    Hoodie "hoodie" (0.703, 1.41, 0.336) attire::hoodie;
    /// Jeans folded in two piles.
    Jeans "jeans" (0.48, 0.181, 0.282) attire::jeans;
    /// A skirt with pleats on a stand.
    Skirt "skirt" (0.566, 1.09, 0.435) attire::skirt;
    /// A bathing suit on a figure of wood.
    Swimsuit "swimsuit" (0.34, 1.2, 0.276) attire::swimsuit;
    /// A pair of slippers.
    Slippers "slippers" (0.213, 0.081, 0.27) attire::slippers;
    /// Three socks on a card.
    Socks "socks" (0.34, 0.33, 0.12) attire::socks;
    /// Two round boxes for hats.
    HatBoxes "hat-boxes" (0.374, 0.324, 0.374) attire::hat_boxes;
    /// A wallet and a belt.
    Wallet "wallet" (0.244, 0.04, 0.113) attire::wallet;
    /// A glove to catch with, and its ball.
    BaseballGlove "baseball-glove" (0.244, 0.275, 0.154) leisure::baseball_glove;
    /// A bag with golf clubs.
    GolfBag "golf-bag" (0.324, 1.1, 0.523) leisure::golf_bag;
    /// Two hockey sticks and a puck.
    HockeySticks "hockey-sticks" (1.05, 1.33, 0.152) leisure::hockey_sticks;
    /// A board for the snow on its rest.
    Snowboard "snowboard" (0.28, 1.53, 0.275) leisure::snowboard;
    /// A dartboard in its cabinet, at the height of eyes.
    Dartboard "dartboard" (1.08, 0.56, 0.193) leisure::dartboard;
    /// Ten pins and a ball.
    BowlingSet "bowling-set" (0.628, 0.38, 0.605) leisure::bowling_set;
    /// A table for table tennis.
    TennisTable "tennis-table" (1.78, 0.912, 2.75) leisure::tennis_table;
    /// The helmet of a football player.
    FootballHelmet "football-helmet" (0.242, 0.275, 0.346) leisure::football_helmet;
    /// A rope to skip with.
    SkippingRope "skipping-rope" (0.227, 0.06, 0.188) leisure::skipping_rope;
    /// A box with ice and drinks.
    CoolBox "cool-box" (0.616, 0.644, 0.366) leisure::cool_box;
    /// A small stove with a pot.
    CampStove "camp-stove" (0.283, 0.262, 0.166) leisure::camp_stove;
    /// A sleeping bag with a pillow.
    SleepingBag "sleeping-bag" (0.631, 0.24, 1.24) leisure::sleeping_bag;
    /// A folding chair of cloth.
    CampChair "camp-chair" (0.67, 0.921, 0.584) leisure::camp_chair;
    /// A striped chair for the beach.
    DeckChair "deck-chair" (0.616, 0.96, 0.976) leisure::deck_chair;
    /// A striped parasol over a towel.
    BeachParasol "beach-parasol" (1.9, 2.06, 2.25) leisure::beach_parasol;
    /// A kite on a stand.
    Kite "kite" (0.72, 1.25, 0.243) leisure::kite;
    /// A big pistol for water.
    WaterPistol "water-pistol" (0.092, 0.286, 0.395) leisure::water_pistol;
    /// Two discs to throw.
    FlyingDisc "flying-disc" (0.272, 0.259, 0.272) leisure::flying_disc;
    /// A house for dolls, open at its front.
    DollHouse "doll-house" (0.74, 0.85, 0.36) pastimes::doll_house;
    /// A horse on rockers.
    RockingHorse "rocking-horse" (0.307, 0.882, 0.912) pastimes::rocking_horse;
    /// A puzzle half done.
    Jigsaw "jigsaw" (0.5, 0.176, 0.36) pastimes::jigsaw;
    /// A toy aeroplane with two wings.
    ToyPlane "toy-plane" (0.34, 0.132, 0.259) pastimes::toy_plane;
    /// A toy boat with a sail.
    ToyBoat "toy-boat" (0.1, 0.29, 0.175) pastimes::toy_boat;
    /// A rabbit of cloth.
    PlushRabbit "plush-rabbit" (0.194, 0.394, 0.227) pastimes::plush_rabbit;
    /// A table with little players on rods.
    FootballTable "football-table" (1.2, 0.904, 1.3) pastimes::football_table;
    /// A table on which a puck floats.
    AirHockey "air-hockey" (1.06, 1.46, 2.32) pastimes::air_hockey;
    /// A hand of cards and some chips.
    PlayingCards "playing-cards" (0.248, 0.026, 0.157) pastimes::playing_cards;
    /// A ukulele.
    Ukulele "ukulele" (0.138, 0.565, 0.072) pastimes::ukulele;
    /// A violin with its bow.
    Violin "violin" (0.226, 0.72, 0.068) pastimes::violin;
    /// A trumpet on its peg.
    Trumpet "trumpet" (0.14, 0.23, 0.495) pastimes::trumpet;
    /// A saxophone on its stand.
    Saxophone "saxophone" (0.24, 0.811, 0.419) pastimes::saxophone;
    /// An electric guitar on its stand.
    ElectricGuitar "electric-guitar" (0.317, 0.964, 0.315) pastimes::electric_guitar;
    /// A box that makes a guitar loud.
    Amplifier "amplifier" (0.533, 0.541, 0.282) pastimes::amplifier;
    /// A keyboard on its stand.
    Synthesizer "synthesizer" (1.0, 0.858, 0.4) pastimes::synthesizer;
    /// A microphone on a stand.
    Microphone "microphone" (0.28, 1.53, 0.28) pastimes::microphone;
    /// Two drums for the hands.
    Bongos "bongos" (0.394, 0.19, 0.206) pastimes::bongos;
    /// A pair of pliers.
    Pliers "pliers" (0.082, 0.021, 0.194) shed::pliers;
    /// A tape to measure with, pulled out a little.
    TapeMeasure "tape-measure" (0.044, 0.07, 0.177) shed::tape_measure;
    /// A level with green tubes.
    SpiritLevel "spirit-level" (0.612, 0.06, 0.028) shed::spirit_level;
    /// A saw with a round blade.
    CircularSaw "circular-saw" (0.18, 0.24, 0.325) shed::circular_saw;
    /// A machine that smooths wood.
    Sander "sander" (0.1, 0.133, 0.27) shed::sander;
    /// Paint brushes in a tin.
    PaintBrushes "paint-brushes" (0.125, 0.251, 0.108) shed::paint_brushes;
    /// Small drawers of nails and screws.
    NailDrawers "nail-drawers" (0.34, 0.32, 0.203) shed::nail_drawers;
    /// A bench to work at, with a vice and tools.
    Workbench "workbench" (1.6, 1.52, 0.765) shed::workbench;
    /// A chest on wheels with many drawers.
    ToolChest "tool-chest" (0.771, 1.22, 0.492) shed::tool_chest;
    /// A shovel stuck in the soil.
    GardenShovel "garden-shovel" (0.34, 1.18, 0.3) shed::garden_shovel;
    /// Shears for hedges.
    GardenShears "garden-shears" (0.193, 0.036, 0.505) shed::garden_shears;
    /// A mower with its bag for grass.
    Lawnmower "lawnmower" (0.556, 0.995, 1.23) shed::lawnmower;
    /// A round grill with food on it.
    Barbecue "barbecue" (0.83, 1.31, 0.708) shed::barbecue;
    /// A bath of stone for birds.
    BirdBath "bird-bath" (0.68, 0.897, 0.677) shed::bird_bath;
    /// A house for birds on a post.
    BirdHouse "bird-house" (0.302, 1.72, 0.32) shed::bird_house;
    /// A bed to lie on in the sun.
    SunLounger "sun-lounger" (0.645, 0.82, 1.9) shed::sun_lounger;
    /// A fire in a ring of stones.
    FirePit "fire-pit" (1.04, 0.644, 1.03) shed::fire_pit;
    /// A seat for two that hangs under a roof of cloth.
    GardenSwing "garden-swing" (1.96, 1.85, 1.15) shed::garden_swing;
    /// Flower pots in a pile.
    FlowerPots "flower-pots" (0.394, 0.262, 0.269) shed::flower_pots;
    /// A low bed under glass, with tomatoes.
    ColdFrame "cold-frame" (1.2, 1.13, 0.726) shed::cold_frame;
    /// A bin that makes soil of garden waste.
    CompostBin "compost-bin" (0.76, 0.91, 0.891) shed::compost_bin;
    /// A chair on five wheels.
    DeskChair "desk-chair" (0.65, 1.28, 0.662) civic::desk_chair;
    /// A cupboard full of computers.
    ServerRack "server-rack" (0.6, 2.0, 0.819) civic::server_rack;
    /// A machine that cuts up papers.
    PaperShredder "paper-shredder" (0.42, 0.695, 0.31) civic::paper_shredder;
    /// A white cloth to show pictures on.
    ProjectorScreen "projector-screen" (1.9, 2.15, 0.692) civic::projector_screen;
    /// A safe with a wheel to open it.
    Safe "safe" (0.66, 0.85, 0.716) civic::safe;
    /// An arch that finds metal.
    ScannerArch "scanner-arch" (1.06, 2.26, 0.62) civic::scanner_arch;
    /// A machine that sells crisps and sweets.
    SnackMachine "snack-machine" (0.95, 1.86, 0.797) civic::snack_machine;
    /// A side table with coffee and cups.
    CoffeeStation "coffee-station" (1.24, 1.24, 0.57) civic::coffee_station;
    /// A screen between desks, notes pinned on it.
    OfficeScreen "office-screen" (1.5, 1.55, 0.46) civic::office_screen;
    /// A bed on wheels for the sick.
    Stretcher "stretcher" (0.642, 1.13, 1.9) civic::stretcher;
    /// Rows of letters to test eyes, hung on a wall.
    EyeChart "eye-chart" (0.42, 0.7, 0.035) civic::eye_chart;
    /// A microscope.
    Microscope "microscope" (0.16, 0.376, 0.22) civic::microscope;
    /// Two crutches.
    Crutches "crutches" (0.338, 1.25, 0.2) civic::crutches;
    /// A big lamp on an arm.
    ExamLamp "exam-lamp" (0.554, 1.79, 0.858) civic::exam_lamp;
    /// A box on the wall with a machine for hearts.
    Defibrillator "defibrillator" (0.38, 0.42, 0.218) civic::defibrillator;
    /// A trolley with books.
    BookTrolley "book-trolley" (0.83, 1.07, 0.46) civic::book_trolley;
    /// A glass case with cups that were won.
    TrophyCase "trophy-case" (1.34, 1.97, 0.49) civic::trophy_case;
    /// A bench with glass, a tap and a burner.
    LabBench "lab-bench" (1.8, 1.23, 0.75) civic::lab_bench;
    /// A machine to walk on air with.
    CrossTrainer "cross-trainer" (0.6, 1.6, 1.56) civic::cross_trainer;
    /// A machine to push weights with the legs.
    LegPress "leg-press" (1.0, 1.32, 1.9) civic::leg_press;
    /// A frame to pull oneself up on.
    PullUpFrame "pull-up-frame" (2.0, 2.3, 1.47) civic::pull_up_frame;
    /// Rolled mats and blocks on a rack.
    MatRack "mat-rack" (1.14, 1.3, 0.44) civic::mat_rack;
    /// An organ with its pipes.
    ChurchOrgan "church-organ" (2.1, 2.7, 1.02) civic::church_organ;
    /// The numbers of the hymns, hung on a wall.
    HymnBoard "hymn-board" (0.48, 0.85, 0.041) civic::hymn_board;
    /// A figure of marble that holds up a hand.
    Statue "statue" (0.7, 2.08, 0.7) civic::statue;
    /// An old painted jar on a pillar.
    UrnOnPillar "urn-on-pillar" (0.44, 1.51, 0.44) civic::urn_on_pillar;
    /// The keys of a hotel on their hooks, hung on a wall.
    KeyCabinet "key-cabinet" (1.0, 0.72, 0.108) civic::key_cabinet;
    /// The bones of a hunting dinosaur.
    Fossil "fossil" (1.1, 2.26, 3.2) civic::fossil;
    /// An open wall of cold shelves with milk and juice.
    FridgeWall "fridge-wall" (1.8, 2.06, 0.663) serving::fridge_wall;
    /// Fish on ice.
    FishCounter "fish-counter" (1.56, 1.04, 0.888) serving::fish_counter;
    /// Bread on sloping shelves.
    BreadShelves "bread-shelves" (1.4, 1.97, 0.52) serving::bread_shelves;
    /// A glass case with rings, watches and chains.
    JewelleryCase "jewellery-case" (1.2, 0.994, 0.503) serving::jewellery_case;
    /// Sunglasses on a tower that turns.
    SunglassesRack "sunglasses-rack" (0.48, 1.82, 0.48) serving::sunglasses_rack;
    /// Shoes on steps.
    ShoeStand "shoe-stand" (1.3, 1.24, 0.52) serving::shoe_stand;
    /// A till with its screen and a reader for cards.
    Till "till" (0.42, 0.427, 0.42) serving::till;
    /// A chest with bags of ice.
    IceChest "ice-chest" (1.4, 1.99, 0.851) serving::ice_chest;
    /// A cart that makes popcorn.
    PopcornMachine "popcorn-machine" (0.76, 1.7, 0.678) serving::popcorn_machine;
    /// A machine for soft ice cream.
    SoftServeMachine "soft-serve-machine" (0.5, 0.855, 0.708) serving::soft_serve_machine;
    /// Two tubs in which coloured ice turns.
    SlushMachine "slush-machine" (0.46, 0.64, 0.57) serving::slush_machine;
    /// Hot dogs that roll on hot tubes.
    HotDogRoller "hot-dog-roller" (0.58, 0.406, 0.436) serving::hot_dog_roller;
    /// An oven of bricks with a fire in it.
    PizzaOven "pizza-oven" (1.4, 1.98, 1.3) serving::pizza_oven;
    /// A tower with taps for beer.
    BeerTaps "beer-taps" (0.6, 0.53, 0.249) serving::beer_taps;
    /// A machine that presses oranges.
    JuicePress "juice-press" (0.368, 0.647, 0.444) serving::juice_press;
    /// A machine with a round knife for ham.
    MeatSlicer "meat-slicer" (0.44, 0.406, 0.32) serving::meat_slicer;
    /// Jars full of sweets, on steps.
    SweetJars "sweet-jars" (0.66, 0.51, 0.42) serving::sweet_jars;
    /// Scales that weigh fruit.
    ShopScales "shop-scales" (0.36, 0.565, 0.36) serving::shop_scales;
    /// Greeting cards in a tall rack.
    CardWall "card-wall" (1.2, 1.84, 0.34) serving::card_wall;
    /// Shirts on four arms.
    GarmentTower "garment-tower" (0.76, 1.7, 0.76) serving::garment_tower;
    /// A trolley with dishes.
    ServingTrolley "serving-trolley" (0.9, 1.11, 0.52) serving::serving_trolley;
    /// A bench of planks on feet of concrete.
    PlankBench "plank-bench" (1.7, 0.885, 0.527) kerb::plank_bench;
    /// A bin that runs on sunlight.
    SolarBin "solar-bin" (0.62, 1.3, 0.657) kerb::solar_bin;
    /// A round house for old bottles.
    BottleBank "bottle-bank" (1.39, 1.75, 1.41) kerb::bottle_bank;
    /// A machine that sells tickets for parking.
    TicketMachine "ticket-machine" (0.4, 2.07, 0.34) kerb::ticket_machine;
    /// A booth with a telephone.
    PhoneBooth "phone-booth" (0.93, 2.44, 0.93) kerb::phone_booth;
    /// Four small scooters to hire.
    ScooterRack "scooter-rack" (1.7, 1.07, 1.07) kerb::scooter_rack;
    /// A post with tools and a pump for bicycles.
    RepairPost "repair-post" (0.72, 1.39, 0.42) kerb::repair_post;
    /// A post to call for help.
    EmergencyPhone "emergency-phone" (0.44, 2.82, 0.44) kerb::emergency_phone;
    /// Bags for dog owners, with a bin.
    DogStation "dog-station" (0.36, 1.8, 0.397) kerb::dog_station;
    /// Lockers from which people fetch parcels.
    ParcelLockers "parcel-lockers" (1.9, 2.11, 0.7) kerb::parcel_lockers;
    /// A round pillar with posters.
    PosterPillar "poster-pillar" (1.36, 3.26, 1.35) kerb::poster_pillar;
    /// A seat round a small tree in a planter.
    TreeSeat "tree-seat" (1.6, 3.05, 1.6) kerb::tree_seat;
    /// A cabin with a toilet.
    PortableToilet "portable-toilet" (1.12, 2.5, 1.14) kerb::portable_toilet;
    /// A mixer on two wheels.
    CementMixer "cement-mixer" (0.95, 1.43, 1.0) kerb::cement_mixer;
    /// A low wall of concrete beside a road.
    JerseyBarrier "jersey-barrier" (2.4, 0.87, 0.606) kerb::jersey_barrier;
    /// A striped trestle with a lamp.
    Sawhorse "sawhorse" (1.4, 1.21, 0.601) kerb::sawhorse;
    /// Sandbags laid as a wall.
    Sandbags "sandbags" (1.82, 0.515, 0.363) kerb::sandbags;
    /// A huge reel of cable.
    CableDrum "cable-drum" (0.95, 1.4, 1.4) kerb::cable_drum;
    /// A machine that makes current.
    Generator "generator" (0.838, 0.63, 0.64) kerb::generator;
    /// Lamps on a mast over a trailer.
    LightTower "light-tower" (1.64, 5.04, 2.25) kerb::light_tower;
    /// A great bag of gravel.
    GravelBag "gravel-bag" (0.95, 1.01, 0.954) kerb::gravel_bag;
    /// Bricks on a pallet.
    BrickStack "brick-stack" (0.95, 0.615, 0.82) kerb::brick_stack;
    /// The wide door of a fire station in five sections, one of them of glass.
    StationDoor "station-door" (3.8, 3.6, 0.08) public::station_door;
    /// A rack with the coats, trousers, boots and helmets of a fire crew.
    TurnoutRack "turnout-rack" (2.0, 2.0, 0.5) public::turnout_rack;
    /// The seat of a swing on its chains.
    SwingSeat "swing-seat" (0.54, 1.94, 0.24) outdoors::swing_seat;
    /// The plank of a seesaw with its seats and handles.
    SeesawPlank "seesaw-plank" (0.4, 0.6, 3.56) outdoors::seesaw_plank;
    /// A limb of a tree.
    TreeLimb "tree-limb" (0.75, 0.43, 2.4) outdoors::tree_limb;
    /// A flower with its stem.
    CutFlower "cut-flower" (0.09, 0.31, 0.09) outdoors::cut_flower;
    // The fourth library.
    /// A lifeguard's high chair.
    LifeguardChair "lifeguard-chair" (1.65, 3.66, 1.6) strand::lifeguard_chair;
    /// A lifeguard's float.
    RescueCan "rescue-can" (0.349, 0.179, 0.887) strand::rescue_can;
    /// A life ring on its post.
    LifeRing "life-ring" (0.686, 1.8, 0.239) strand::life_ring;
    /// A striped beach hut.
    BeachHut "beach-hut" (2.14, 2.83, 2.2) strand::beach_hut;
    /// A shower for sandy feet.
    BeachShower "beach-shower" (1.2, 2.32, 1.2) strand::beach_shower;
    /// A small tent against the sun.
    BeachTent "beach-tent" (2.1, 1.14, 1.3) strand::beach_tent;
    /// A cloth against the wind.
    Windbreak "windbreak" (3.03, 1.25, 0.355) strand::windbreak;
    /// A spade, a rake and molds.
    SandToys "sand-toys" (0.474, 0.057, 0.406) strand::sand_toys;
    /// A paddleboard and its paddle.
    Paddleboard "paddleboard" (0.8, 0.161, 3.1) strand::paddleboard;
    /// Driftwood.
    Driftwood "driftwood" (1.98, 0.526, 0.88) strand::driftwood;
    /// A heap of kelp.
    KelpHeap "kelp-heap" (1.32, 0.161, 1.39) strand::kelp_heap;
    /// Three shells.
    SeaShells "sea-shells" (0.213, 0.025, 0.157) strand::sea_shells;
    /// A large twisted shell.
    Conch "conch" (0.174, 0.17, 0.29) strand::conch;
    /// A starfish.
    SeaStar "sea-star" (0.219, 0.054, 0.209) strand::sea_star;
    /// A message in a bottle.
    BottleMessage "bottle-message" (0.126, 0.078, 0.275) strand::bottle_message;
    /// Ribs of a whale.
    WhaleBones "whale-bones" (2.12, 1.55, 2.57) strand::whale_bones;
    /// Glass floats in a net.
    GlassFloats "glass-floats" (0.551, 0.241, 0.413) strand::glass_floats;
    /// A turtle made of sand.
    SandTurtle "sand-turtle" (1.34, 0.575, 1.47) strand::sand_turtle;
    /// A rowing boat.
    RowingBoat "rowing-boat" (1.32, 0.6, 3.42) harbor::rowing_boat;
    /// A rubber dinghy.
    InflatableDinghy "inflatable-dinghy" (1.63, 0.67, 3.06) harbor::inflatable_dinghy;
    /// A canoe with its paddles.
    Canoe "canoe" (0.91, 0.535, 4.41) harbor::canoe;
    /// A small boat with two hulls.
    SmallCatamaran "small-catamaran" (2.26, 5.05, 3.98) harbor::small_catamaran;
    /// A pair of oars.
    BoatOars "boat-oars" (0.527, 0.104, 2.37) harbor::boat_oars;
    /// An outboard motor on its stand.
    OutboardMotor "outboard-motor" (0.635, 1.23, 0.876) harbor::outboard_motor;
    /// A water scooter.
    WaterScooter "water-scooter" (1.12, 1.03, 2.92) harbor::water_scooter;
    /// A ship's wheel on its stand.
    ShipWheel "ship-wheel" (0.94, 1.42, 0.5) harbor::ship_wheel;
    /// An old diving helmet.
    DivingHelmet "diving-helmet" (0.44, 0.469, 0.44) harbor::diving_helmet;
    /// A bollard with a rope.
    ShipBollard "ship-bollard" (0.811, 0.53, 0.703) harbor::ship_bollard;
    /// A cleat with a line.
    DockCleat "dock-cleat" (0.411, 0.118, 0.404) harbor::dock_cleat;
    /// A buoy with a light.
    HarborBuoy "harbor-buoy" (1.62, 2.37, 1.6) harbor::harbor_buoy;
    /// A pot for crabs.
    CrabPot "crab-pot" (0.83, 0.546, 0.631) harbor::crab_pot;
    /// An anchor.
    ShipAnchor "ship-anchor" (1.34, 1.54, 0.36) harbor::ship_anchor;
    /// A locker for a boat's things.
    DockBox "dock-box" (1.28, 0.74, 0.727) harbor::dock_box;
    /// A post with power for boats.
    ShorePowerPost "shore-power-post" (0.574, 1.15, 0.438) harbor::shore_power_post;
    /// Crates of fish on ice.
    FishCrates "fish-crates" (0.826, 0.57, 0.517) harbor::fish_crates;
    /// A heap of fishing net.
    NetHeap "net-heap" (1.43, 0.53, 1.06) harbor::net_heap;
    /// A large rock.
    FieldStone "field-stone" (1.81, 1.07, 1.27) wilds::field_stone;
    /// A group of rocks.
    RockGroup "rock-group" (1.67, 0.701, 1.1) wilds::rock_group;
    /// A mossy rock.
    MossyRock "mossy-rock" (1.0, 0.699, 0.83) wilds::mossy_rock;
    /// A pile of flat stones.
    Cairn "cairn" (0.5, 0.599, 0.42) wilds::cairn;
    /// A fallen log.
    FallenLog "fallen-log" (2.22, 0.762, 0.654) wilds::fallen_log;
    /// A tree stump with an axe cut.
    TreeStump "tree-stump" (0.947, 0.47, 0.9) wilds::tree_stump;
    /// A heap of branches.
    BranchHeap "branch-heap" (1.46, 0.487, 1.34) wilds::branch_heap;
    /// Firewood in a neat stack.
    Firewood "firewood" (1.37, 0.64, 0.462) wilds::firewood;
    /// A round bale of hay.
    HayBale "hay-bale" (1.23, 1.31, 1.31) wilds::hay_bale;
    /// An agave.
    Agave "agave" (1.22, 0.63, 1.2) wilds::agave;
    /// A prickly pear.
    PricklyPear "prickly-pear" (0.918, 0.952, 0.423) wilds::prickly_pear;
    /// Two round cacti.
    BarrelCactus "barrel-cactus" (0.823, 0.468, 0.533) wilds::barrel_cactus;
    /// A tall cactus with arms.
    TallCactus "tall-cactus" (1.2, 2.6, 0.358) wilds::tall_cactus;
    /// Pampas grass.
    PampasGrass "pampas-grass" (1.37, 2.56, 1.31) wilds::pampas_grass;
    /// Reeds with brown heads.
    Reeds "reeds" (0.717, 1.82, 0.738) wilds::reeds;
    /// Water lilies.
    WaterLilies "water-lilies" (1.08, 0.139, 0.929) wilds::water_lilies;
    /// Red toadstools.
    Toadstools "toadstools" (0.304, 0.182, 0.224) wilds::toadstools;
    /// A tumbleweed.
    Tumbleweed "tumbleweed" (0.725, 0.673, 0.662) wilds::tumbleweed;
    /// Sunflowers.
    Sunflowers "sunflowers" (1.17, 1.92, 0.302) wilds::sunflowers;
    /// Tulips.
    Tulips "tulips" (0.7, 0.502, 0.344) wilds::tulips;
    /// Lavender.
    Lavender "lavender" (0.575, 0.637, 0.535) wilds::lavender;
    /// A hydrangea.
    Hydrangea "hydrangea" (1.01, 0.787, 1.01) wilds::hydrangea;
    /// A rose bush.
    RoseBush "rose-bush" (0.758, 0.96, 0.582) wilds::rose_bush;
    /// Golden poppies.
    Poppies "poppies" (0.642, 0.306, 0.597) wilds::poppies;
    /// Daisies.
    Daisies "daisies" (0.62, 0.307, 0.573) wilds::daisies;
    /// Calla lilies.
    CallaLilies "calla-lilies" (0.689, 0.786, 0.764) wilds::calla_lilies;
    /// Cabbages in a row.
    Cabbages "cabbages" (1.2, 0.3, 0.42) wilds::cabbages;
    /// Two bee hives.
    BeeHives "bee-hives" (1.22, 1.04, 0.648) burrows::bee_hives;
    /// A nest with blue eggs.
    BirdNest "bird-nest" (0.2, 0.098, 0.16) burrows::bird_nest;
    /// A house for doves on a post.
    DoveHouse "dove-house" (1.04, 3.46, 1.04) burrows::dove_house;
    /// A table to feed birds.
    BirdFeeder "bird-feeder" (0.612, 1.86, 0.562) burrows::bird_feeder;
    /// A dog's house.
    DogHouse "dog-house" (1.19, 1.07, 1.14) burrows::dog_house;
    /// A house for hens with a run.
    HenHouse "hen-house" (2.11, 1.55, 1.05) burrows::hen_house;
    /// A rabbit hutch.
    RabbitHutch "rabbit-hutch" (1.34, 1.02, 0.678) burrows::rabbit_hutch;
    /// A house for ducks on a float.
    DuckHouse "duck-house" (1.2, 0.922, 0.95) burrows::duck_house;
    /// An ant hill.
    AntHill "ant-hill" (0.612, 0.19, 0.615) burrows::ant_hill;
    /// A wide wooden garden chair.
    LawnChair "lawn-chair" (0.8, 1.03, 1.02) patio::lawn_chair;
    /// A garden table with four chairs.
    PatioSet "patio-set" (2.27, 1.0, 2.27) patio::patio_set;
    /// A hammock on its frame.
    Hammock "hammock" (3.06, 1.16, 1.0) patio::hammock;
    /// A heater for a terrace.
    PatioHeater "patio-heater" (0.86, 2.3, 0.86) patio::patio_heater;
    /// A large parasol on an arm.
    TiltedParasol "tilted-parasol" (3.4, 2.75, 2.71) patio::tilted_parasol;
    /// A hanging chair like an egg.
    RattanEggChair "rattan-egg-chair" (1.06, 1.98, 1.1) patio::rattan_egg_chair;
    /// A woven garden sofa and table.
    GardenSofa "garden-sofa" (1.9, 0.79, 1.63) patio::garden_sofa;
    /// A bench made of half a log.
    LogBench "log-bench" (1.7, 0.455, 0.44) patio::log_bench;
    /// A curved seat of stone.
    StoneSeat "stone-seat" (1.87, 0.97, 0.712) patio::stone_seat;
    /// A garden shed.
    GardenShed "garden-shed" (2.41, 2.62, 1.95) patio::garden_shed;
    /// A small greenhouse.
    Greenhouse "greenhouse" (1.9, 2.25, 2.5) patio::greenhouse;
    /// An arch with roses.
    GardenArch "garden-arch" (1.52, 2.42, 0.614) patio::garden_arch;
    /// A pergola with a vine.
    GardenPergola "garden-pergola" (3.0, 2.7, 2.6) patio::garden_pergola;
    /// A fountain with three bowls.
    StoneFountain "stone-fountain" (1.6, 1.53, 1.6) patio::stone_fountain;
    /// A wishing well.
    WishingWell "wishing-well" (1.6, 2.26, 1.25) patio::wishing_well;
    /// A sundial.
    Sundial "sundial" (0.5, 1.08, 0.5) patio::sundial;
    /// A trellis with a climbing plant.
    Trellis "trellis" (1.3, 1.9, 0.36) patio::trellis;
    /// A store for firewood.
    LogStore "log-store" (1.7, 1.57, 0.739) patio::log_store;
    /// Three bins on wheels.
    WheeledBins "wheeled-bins" (1.92, 1.08, 0.744) porch::wheeled_bins;
    /// Three plastic flamingos.
    Flamingos "flamingos" (1.34, 1.16, 0.861) porch::flamingos;
    /// A swing seat on a frame.
    PorchSwing "porch-swing" (2.08, 1.96, 1.17) porch::porch_swing;
    /// A sign that a house is for sale.
    HouseForSaleSign "house-for-sale-sign" (0.98, 1.7, 0.09) porch::house_for_sale_sign;
    /// A stone urn with flowers.
    GardenUrn "garden-urn" (0.749, 1.02, 0.737) porch::garden_urn;
    /// A lion of stone.
    StoneLion "stone-lion" (0.572, 1.12, 0.9) porch::stone_lion;
    /// A bush cut in three balls.
    Topiary "topiary" (0.531, 1.82, 0.535) porch::topiary;
    /// A scarecrow.
    Scarecrow "scarecrow" (1.5, 1.85, 0.526) porch::scarecrow;
    /// A door mat.
    DoorMat "door-mat" (0.75, 0.027, 0.45) porch::door_mat;
    /// A basketball hoop on wheels.
    BasketballHoop "basketball-hoop" (1.2, 3.6, 1.73) children::basketball_hoop;
    /// A trampoline with a net.
    Trampoline "trampoline" (2.92, 2.54, 2.95) children::trampoline;
    /// A play tower with a slide.
    PlayTower "play-tower" (1.32, 2.87, 3.13) children::play_tower;
    /// A paddling pool.
    PaddlingPool "paddling-pool" (1.8, 0.454, 1.79) children::paddling_pool;
    /// A sandpit.
    Sandpit "sandpit" (1.64, 0.639, 1.64) children::sandpit;
    /// A child's tricycle.
    Tricycle "tricycle" (0.49, 0.594, 0.86) children::tricycle;
    /// A child's bicycle on its stand.
    ChildBike "child-bike" (0.521, 0.737, 1.3) children::child_bike;
    /// A small wagon to pull.
    PullWagon "pull-wagon" (0.5, 0.804, 1.29) children::pull_wagon;
    /// A small ramp to jump from.
    SkateRamp "skate-ramp" (1.16, 0.6, 1.5) children::skate_ramp;
    /// A hot tub.
    HotTub "hot-tub" (2.04, 0.988, 2.54) backyard::hot_tub;
    /// A clothes line with washing.
    ClothesLine "clothes-line" (2.21, 1.95, 2.21) backyard::clothes_line;
    /// A barrel for rain water.
    RainBarrel "rain-barrel" (0.648, 1.75, 0.755) backyard::rain_barrel;
    /// A round grill on legs.
    KettleGrill "kettle-grill" (0.965, 1.1, 0.65) backyard::kettle_grill;
    /// An oven of brick for a garden.
    BrickOven "brick-oven" (1.14, 1.79, 1.12) backyard::brick_oven;
    /// A raised bed with vegetables.
    RaisedBed "raised-bed" (1.71, 1.12, 0.95) backyard::raised_bed;
    /// A lawn sprinkler.
    LawnSprinkler "lawn-sprinkler" (0.459, 0.102, 0.571) backyard::lawn_sprinkler;
    /// A basket of washing with pegs.
    PegBasket "peg-basket" (0.635, 0.407, 0.56) backyard::peg_basket;
    /// A tent to sleep in.
    SleepingTent "sleeping-tent" (2.56, 1.23, 2.69) backyard::sleeping_tent;
    /// Long pipes, stacked.
    PipeStack "pipe-stack" (3.01, 0.955, 1.5) building_site::pipe_stack;
    /// A stack of timber.
    TimberStack "timber-stack" (2.92, 0.7, 1.1) building_site::timber_stack;
    /// Steel beams on blocks.
    SteelBeams "steel-beams" (3.65, 0.77, 1.3) building_site::steel_beams;
    /// A bundle of steel rods.
    RebarBundle "rebar-bundle" (3.3, 0.256, 0.7) building_site::rebar_bundle;
    /// Rings of concrete for a drain.
    ConcreteRings "concrete-rings" (2.5, 1.2, 2.2) building_site::concrete_rings;
    /// Bags of cement on a pallet.
    CementBags "cement-bags" (1.1, 0.738, 0.95) building_site::cement_bags;
    /// Boards for walls, stacked.
    PlasterBoards "plaster-boards" (2.34, 0.525, 1.24) building_site::plaster_boards;
    /// A pallet of roof tiles.
    RoofTiles "roof-tiles" (1.0, 0.886, 0.85) building_site::roof_tiles;
    /// A heap of sand with a shovel.
    SandHeap "sand-heap" (2.2, 1.53, 2.17) building_site::sand_heap;
    /// A scaffold tower.
    Scaffold "scaffold" (2.16, 3.6, 1.16) site_kit::scaffold;
    /// A shipping container.
    ShippingContainer "shipping-container" (2.47, 2.52, 6.12) site_kit::shipping_container;
    /// A cabin for the builders.
    SiteCabin "site-cabin" (4.95, 2.77, 2.98) site_kit::site_cabin;
    /// An open container for rubble.
    WasteSkip "waste-skip" (3.3, 1.53, 1.88) site_kit::waste_skip;
    /// A board with an arrow of lights.
    ArrowBoard "arrow-board" (2.0, 2.35, 1.95) site_kit::arrow_board;
    /// Three orange posts for a road.
    Delineators "delineators" (1.26, 1.14, 0.54) site_kit::delineators;
    /// A sign with the rules of a site.
    SiteSign "site-sign" (1.25, 2.0, 0.107) site_kit::site_sign;
    /// A panel of site fence.
    SiteFence "site-fence" (2.44, 2.0, 0.62) site_kit::site_fence;
    /// A small digger.
    MiniDigger "mini-digger" (1.4, 2.16, 2.98) machines::mini_digger;
    /// A small dumper.
    SiteDumper "site-dumper" (1.51, 2.13, 2.62) machines::site_dumper;
    /// A forklift.
    Forklift "forklift" (1.17, 2.19, 3.12) machines::forklift;
    /// A lift on crossed arms.
    ScissorLift "scissor-lift" (0.886, 2.91, 1.94) machines::scissor_lift;
    /// A road roller.
    RoadRoller "road-roller" (1.34, 2.43, 2.6) machines::road_roller;
    /// A plate that beats the ground.
    PlateCompactor "plate-compactor" (0.48, 1.03, 1.12) machines::plate_compactor;
    /// A jackhammer.
    Jackhammer "jackhammer" (0.503, 1.05, 0.398) machines::jackhammer;
    /// An air compressor.
    AirCompressor "air-compressor" (1.13, 0.89, 0.64) machines::air_compressor;
    /// A drill on a stand.
    ColumnDrill "column-drill" (0.393, 1.64, 0.635) machines::column_drill;
    /// A stack of tyres.
    TyreStack "tyre-stack" (0.887, 1.02, 0.987) workshop_kit::tyre_stack;
    /// A hoist for engines.
    EngineHoist "engine-hoist" (0.92, 1.91, 1.68) workshop_kit::engine_hoist;
    /// A jack on wheels.
    TrolleyJack "trolley-jack" (0.345, 0.931, 1.08) workshop_kit::trolley_jack;
    /// A pressure washer.
    PressureWasher "pressure-washer" (0.614, 0.947, 0.57) workshop_kit::pressure_washer;
    /// A leaf blower.
    LeafBlower "leaf-blower" (0.13, 0.385, 1.04) workshop_kit::leaf_blower;
    /// A chainsaw.
    Chainsaw "chainsaw" (0.224, 0.285, 0.855) workshop_kit::chainsaw;
    /// A vise.
    BenchVise "bench-vise" (0.217, 0.205, 0.365) workshop_kit::bench_vise;
    /// A table saw.
    TableSaw "table-saw" (0.86, 1.04, 0.74) workshop_kit::table_saw;
    /// A water heater.
    WaterHeater "water-heater" (0.578, 1.84, 0.614) workshop_kit::water_heater;
    /// A bath tub on feet.
    ClawfootTub "clawfoot-tub" (0.79, 0.855, 1.7) rooms_bath::clawfoot_tub;
    /// A toilet.
    Toilet "toilet" (0.42, 0.842, 0.665) rooms_bath::toilet;
    /// A shower cabin.
    ShowerCabin "shower-cabin" (0.95, 2.04, 0.975) rooms_bath::shower_cabin;
    /// A wash basin with a cupboard and a mirror.
    VanityUnit "vanity-unit" (0.96, 1.95, 0.501) rooms_bath::vanity_unit;
    /// A kitchen island with stools.
    KitchenIsland "kitchen-island" (1.9, 1.06, 1.29) rooms_bath::kitchen_island;
    /// A hood over a cooker.
    RangeHood "range-hood" (0.9, 0.958, 0.611) rooms_bath::range_hood;
    /// A fridge for wine.
    WineFridge "wine-fridge" (0.6, 1.2, 0.62) rooms_bath::wine_fridge;
    /// A chest freezer for a garage.
    ChestFreezer "chest-freezer" (1.22, 0.9, 0.675) rooms_bath::chest_freezer;
    /// A table to change a baby on.
    ChangingTable "changing-table" (0.885, 1.0, 0.525) rooms_play::changing_table;
    /// A playpen with toys.
    Playpen "playpen" (1.19, 0.708, 1.19) rooms_play::playpen;
    /// A toy kitchen.
    ToyKitchen "toy-kitchen" (0.74, 1.05, 0.357) rooms_play::toy_kitchen;
    /// A tipi to play in.
    PlayTipi "play-tipi" (1.23, 1.77, 1.23) rooms_play::play_tipi;
    /// A bed up a ladder with a desk below.
    LoftBed "loft-bed" (2.04, 1.9, 1.26) rooms_play::loft_bed;
    /// A mobile over a cradle.
    BabyMobile "baby-mobile" (0.618, 1.2, 0.894) rooms_play::baby_mobile;
    /// A heap of cushions with books.
    ReadingNook "reading-nook" (1.24, 0.484, 1.24) rooms_play::reading_nook;
    /// A chair for a player.
    GamingChair "gaming-chair" (0.714, 1.36, 0.733) rooms_work::gaming_chair;
    /// A corner sofa.
    CornerSofa "corner-sofa" (2.62, 0.851, 2.01) rooms_work::corner_sofa;
    /// Three tables that fit together.
    NestedTables "nested-tables" (1.14, 0.642, 0.76) rooms_work::nested_tables;
    /// A folding screen.
    RoomDivider "room-divider" (1.76, 1.76, 0.202) rooms_work::room_divider;
    /// A desk to stand at.
    StandingDesk "standing-desk" (1.4, 1.53, 0.702) rooms_work::standing_desk;
    /// A desk between screens.
    OfficeCubicle "office-cubicle" (1.86, 1.43, 1.54) rooms_work::office_cubicle;
    /// A flip chart.
    FlipChart "flip-chart" (0.787, 1.91, 0.777) rooms_work::flip_chart;
    /// A small room to telephone in.
    PhonePod "phone-pod" (1.06, 2.25, 1.04) rooms_work::phone_pod;
    /// A grand piano.
    GrandPiano "grand-piano" (1.47, 1.92, 2.52) music::grand_piano;
    /// A cello on its stand.
    Cello "cello" (0.504, 1.51, 0.474) music::cello;
    /// A harp.
    Harp "harp" (0.36, 1.65, 0.945) music::harp;
    /// An accordion.
    Accordion "accordion" (0.478, 0.38, 0.31) music::accordion;
    /// A banjo.
    Banjo "banjo" (0.33, 0.975, 0.095) music::banjo;
    /// Two record decks and a mixer.
    DjDecks "dj-decks" (1.7, 1.01, 0.6) music::dj_decks;
    /// Loudspeakers for a stage.
    LoudspeakerTower "loudspeaker-tower" (0.634, 1.86, 0.58) music::loudspeaker_tower;
    /// A music stand.
    MusicStand "music-stand" (0.5, 1.35, 0.389) music::music_stand;
    /// A gong.
    Gong "gong" (1.34, 1.46, 0.5) music::gong;
    /// The skull of a dinosaur.
    DinosaurSkull "dinosaur-skull" (0.7, 1.23, 1.1) rooms_show::dinosaur_skull;
    /// A suit of armor.
    SuitOfArmor "suit-of-armor" (0.847, 2.25, 0.55) rooms_show::suit_of_armor;
    /// The coffin of a pharaoh.
    Sarcophagus "sarcophagus" (0.85, 2.02, 0.6) rooms_show::sarcophagus;
    /// A tall model of a rocket.
    ModelRocket "model-rocket" (1.0, 2.62, 1.0) rooms_show::model_rocket;
    /// The suit of an astronaut.
    SpaceSuit "space-suit" (1.11, 1.93, 0.84) rooms_show::space_suit;
    /// A meteorite on a stand.
    Meteorite "meteorite" (0.56, 1.26, 0.56) rooms_show::meteorite;
    /// Butterflies behind glass.
    ButterflyCase "butterfly-case" (0.806, 0.6, 0.061) rooms_show::butterfly_case;
    /// The chair of a dentist.
    DentistChair "dentist-chair" (0.94, 2.04, 1.94) rooms_show::dentist_chair;
    /// A wall to climb.
    ClimbingWall "climbing-wall" (2.7, 2.71, 2.08) rooms_show::climbing_wall;
    /// A spinning bike.
    SpinBike "spin-bike" (0.534, 1.15, 1.04) rooms_show::spin_bike;
    /// A machine to climb stairs on.
    StairClimber "stair-climber" (0.84, 1.96, 1.35) rooms_show::stair_climber;
    /// A lobster on a dish.
    Lobster "lobster" (0.34, 0.072, 0.34) feast::lobster;
    /// Oysters on ice.
    Oysters "oysters" (0.34, 0.05, 0.34) feast::oysters;
    /// Paella in its pan.
    Paella "paella" (0.5, 0.06, 0.43) feast::paella;
    /// Shrimps in a glass.
    ShrimpCocktail "shrimp-cocktail" (0.144, 0.18, 0.164) feast::shrimp_cocktail;
    /// A roast turkey.
    Turkey "turkey" (0.5, 0.23, 0.5) feast::turkey;
    /// A ham with cloves.
    GlazedHam "glazed-ham" (0.42, 0.19, 0.26) feast::glazed_ham;
    /// Ribs on a board.
    Ribs "ribs" (0.42, 0.078, 0.26) feast::ribs;
    /// Cheese and grapes on a board.
    CheeseBoard "cheese-board" (0.42, 0.087, 0.28) feast::cheese_board;
    /// Lasagna in its dish.
    Lasagna "lasagna" (0.41, 0.074, 0.202) feast::lasagna;
    /// A burrito in foil.
    Burrito "burrito" (0.2, 0.076, 0.076) world_food::burrito;
    /// A kebab in bread.
    Kebab "kebab" (0.17, 0.109, 0.054) world_food::kebab;
    /// Dumplings in a steamer.
    DimSum "dim-sum" (0.218, 0.125, 0.218) world_food::dim_sum;
    /// A bowl of rice and fish.
    PokeBowl "poke-bowl" (0.225, 0.088, 0.22) world_food::poke_bowl;
    /// Falafel with a dip.
    Falafel "falafel" (0.26, 0.058, 0.26) world_food::falafel;
    /// Curry with rice.
    Curry "curry" (0.3, 0.083, 0.3) world_food::curry;
    /// Spring rolls.
    SpringRolls "spring-rolls" (0.26, 0.071, 0.16) world_food::spring_rolls;
    /// A bowl of ramen.
    Ramen "ramen" (0.22, 0.115, 0.217) world_food::ramen;
    /// Filled pasties on a board.
    Empanadas "empanadas" (0.28, 0.047, 0.201) world_food::empanadas;
    /// Waffles with fruit.
    Waffles "waffles" (0.28, 0.098, 0.28) sweets_and_drinks::waffles;
    /// A bagel with cream cheese.
    Bagel "bagel" (0.2, 0.073, 0.2) sweets_and_drinks::bagel;
    /// A birthday cake with candles.
    BirthdayCake "birthday-cake" (0.38, 0.244, 0.38) sweets_and_drinks::birthday_cake;
    /// A gingerbread house.
    GingerbreadHouse "gingerbread-house" (0.3, 0.215, 0.28) sweets_and_drinks::gingerbread_house;
    /// An ice-cream sundae.
    Sundae "sundae" (0.113, 0.257, 0.1) sweets_and_drinks::sundae;
    /// A smoothie with a straw.
    Smoothie "smoothie" (0.111, 0.217, 0.086) sweets_and_drinks::smoothie;
    /// A bubble tea.
    BubbleTea "bubble-tea" (0.091, 0.216, 0.091) sweets_and_drinks::bubble_tea;
    /// A drink in a coconut.
    CoconutDrink "coconut-drink" (0.151, 0.216, 0.139) sweets_and_drinks::coconut_drink;
    /// A basket of pastries.
    PastryBasket "pastry-basket" (0.31, 0.237, 0.304) sweets_and_drinks::pastry_basket;
    /// A seahorse on a spring to rock on.
    SpringRider "spring-rider" (0.48, 1.03, 0.94) parkland::spring_rider;
    /// A chess table with seats.
    StoneChessTable "stone-chess-table" (2.04, 0.841, 2.03) parkland::stone_chess_table;
    /// A round bed of flowers.
    FlowerBed "flower-bed" (2.02, 0.78, 2.0) parkland::flower_bed;
    /// An arched bridge over a pond.
    ArchedBridge "arched-bridge" (1.1, 1.45, 3.05) parkland::arched_bridge;
    /// A signpost for walkers.
    TrailSigns "trail-signs" (1.23, 2.19, 0.365) parkland::trail_signs;
    /// A campfire in a ring of stones.
    CampfireRing "campfire-ring" (1.14, 0.707, 1.09) parkland::campfire_ring;
    /// A bandstand.
    Bandstand "bandstand" (4.5, 4.37, 4.8) parkland::bandstand;
    /// A round seat under a small roof.
    ShelterSeat "shelter-seat" (3.04, 3.0, 3.04) parkland::shelter_seat;
    /// A stone with a map of a park.
    ParkMapStone "park-map-stone" (1.23, 0.91, 0.856) parkland::park_map_stone;
    /// A hot dog cart.
    HotDogCart "hot-dog-cart" (2.1, 2.35, 2.1) sidewalk::hot_dog_cart;
    /// A cart of flowers.
    FlowerCart "flower-cart" (1.1, 1.97, 1.9) sidewalk::flower_cart;
    /// A kiosk for newspapers.
    NewspaperKiosk "newspaper-kiosk" (2.44, 2.92, 2.44) sidewalk::newspaper_kiosk;
    /// A stand to have shoes shined.
    ShoeshineStand "shoeshine-stand" (0.8, 1.52, 1.2) sidewalk::shoeshine_stand;
    /// A bunch of balloons on a stand.
    BalloonStand "balloon-stand" (1.06, 2.68, 1.06) sidewalk::balloon_stand;
    /// A popcorn cart on tall wheels.
    PopcornCart "popcorn-cart" (0.92, 1.79, 1.21) sidewalk::popcorn_cart;
    /// Two bicycles in a dock to borrow.
    BikeShare "bike-share" (1.9, 1.5, 1.81) sidewalk::bike_share;
    /// A charging post for two cars.
    CarCharger "car-charger" (0.627, 1.73, 0.36) sidewalk::car_charger;
    /// A tall advertising screen.
    AdvertTotem "advert-totem" (1.1, 2.6, 0.4) gates::advert_totem;
    /// An old gas lamp.
    GasLamp "gas-lamp" (0.642, 3.32, 0.46) gates::gas_lamp;
    /// A barrier for a car park.
    BarrierArm "barrier-arm" (3.76, 1.15, 0.52) gates::barrier_arm;
    /// A booth for a guard.
    GuardBooth "guard-booth" (2.24, 2.77, 2.24) gates::guard_booth;
    /// A mast with cameras.
    CameraMast "camera-mast" (1.21, 4.33, 0.507) gates::camera_mast;
    /// A sign that forbids parking.
    NoParkingSign "no-parking-sign" (0.4, 2.3, 0.083) gates::no_parking_sign;
    /// A post that points to sights.
    FingerPost "finger-post" (1.59, 3.03, 1.54) gates::finger_post;
    /// Lockers for bicycles.
    BikeLocker "bike-locker" (2.85, 1.26, 2.0) gates::bike_locker;
    /// A hut for lifeguards with a ramp.
    LifeguardHut "lifeguard-hut" (4.0, 4.21, 2.9) gates::lifeguard_hut;
    /// An obelisk.
    Obelisk "obelisk" (2.0, 5.0, 2.0) monuments::obelisk;
    /// A statue of a horse.
    HorseStatue "horse-statue" (1.3, 3.85, 2.4) monuments::horse_statue;
    /// A statue on a column.
    HeroStatue "hero-statue" (1.7, 5.04, 1.7) monuments::hero_statue;
    /// A wide fountain for a square.
    PlazaFountain "plaza-fountain" (4.5, 3.15, 4.5) monuments::plaza_fountain;
    /// An old cannon.
    OldCannon "old-cannon" (1.27, 1.09, 2.36) monuments::old_cannon;
    /// A small clock tower.
    ClockTower "clock-tower" (1.84, 6.74, 1.84) monuments::clock_tower;
    /// A sculpture of a whale's tail.
    WhaleSculpture "whale-sculpture" (2.5, 2.75, 1.9) monuments::whale_sculpture;
    /// A sculpture of a ball cut open.
    SphereSculpture "sphere-sculpture" (2.09, 2.5, 2.05) monuments::sphere_sculpture;
    /// Tall chess pieces on a board.
    GiantChess "giant-chess" (3.6, 1.28, 3.6) monuments::giant_chess;
    // The fifth library.
    /// A small sailing boat.
    SailingDinghy "sailing-dinghy" (1.37, 4.67, 3.8) smallcraft::sailing_dinghy;
    /// A fishing boat with a small cabin.
    FishingSkiff "fishing-skiff" (2.16, 3.0, 5.02) smallcraft::fishing_skiff;
    /// A pedal boat like a swan.
    SwanPedalBoat "swan-pedal-boat" (1.55, 2.06, 3.23) smallcraft::swan_pedal_boat;
    /// A long sea kayak.
    SeaKayak "sea-kayak" (2.44, 0.49, 4.6) smallcraft::sea_kayak;
    /// A rowing shell on trestles.
    RacingShell "racing-shell" (4.74, 1.21, 5.81) smallcraft::racing_shell;
    /// A rack of kayaks.
    KayakRack "kayak-rack" (1.15, 2.0, 3.1) smallcraft::kayak_rack;
    /// A boat on stands under a cover.
    BoatOnStands "boat-on-stands" (2.83, 2.32, 5.37) smallcraft::boat_on_stands;
    /// A boat trailer.
    DinghyTrailer "dinghy-trailer" (1.66, 1.03, 3.7) smallcraft::dinghy_trailer;
    /// A rack of paddles and life vests.
    PaddleRack "paddle-rack" (1.7, 1.9, 0.7) smallcraft::paddle_rack;
    /// A ladder for swimmers on a dock.
    DockLadder "dock-ladder" (0.56, 1.84, 0.645) dockside::dock_ladder;
    /// Steps to climb aboard.
    DockSteps "dock-steps" (0.66, 1.54, 0.84) dockside::dock_steps;
    /// A cart to take things to a boat.
    DockCart "dock-cart" (0.94, 0.9, 1.53) dockside::dock_cart;
    /// A rope coiled flat.
    RopeMat "rope-mat" (1.02, 0.036, 0.862) dockside::rope_mat;
    /// A rack of boat fenders.
    BoatFenders "boat-fenders" (1.28, 0.973, 0.44) dockside::boat_fenders;
    /// A table to clean fish on.
    FishCleaningTable "fish-cleaning-table" (1.6, 1.38, 0.72) dockside::fish_cleaning_table;
    /// A life ring on a post.
    LifeRingPost "life-ring-post" (0.8, 1.77, 0.28) dockside::life_ring_post;
    /// A water tap with a hose.
    WaterHosePost "water-hose-post" (0.709, 1.04, 0.363) dockside::water_hose_post;
    /// A fuel pump for boats.
    FuelDockPump "fuel-dock-pump" (0.992, 1.62, 0.6) dockside::fuel_dock_pump;
    /// A tank of live bait.
    BaitTank "bait-tank" (1.3, 1.26, 1.2) dockside::bait_tank;
    /// A scale to weigh a catch.
    FishScale "fish-scale" (1.5, 2.36, 0.9) dockside::fish_scale;
    /// A gate to a dock.
    GangwayGate "gangway-gate" (2.0, 2.73, 0.12) dockside::gangway_gate;
    /// A pile with a pelican.
    MooringPile "mooring-pile" (0.414, 2.69, 0.835) dockside::mooring_pile;
    /// A small crane on a quay.
    QuayCrane "quay-crane" (1.3, 4.21, 3.51) quayside::quay_crane;
    /// A hoist that lifts boats out of the water.
    BoatHoist "boat-hoist" (4.68, 4.31, 4.7) quayside::boat_hoist;
    /// A stack of lobster traps.
    LobsterTrapStack "lobster-trap-stack" (1.19, 1.35, 0.92) quayside::lobster_trap_stack;
    /// A heap of net floats.
    BuoyHeap "buoy-heap" (1.32, 0.831, 1.14) quayside::buoy_heap;
    /// A large ship's propeller.
    GiantPropeller "giant-propeller" (1.99, 2.35, 0.8) quayside::giant_propeller;
    /// A heap of anchor chain.
    ChainHeap "chain-heap" (1.22, 0.523, 1.25) quayside::chain_heap;
    /// A marker of a channel.
    ChannelMarker "channel-marker" (0.95, 3.27, 0.407) quayside::channel_marker;
    /// A small harbor light.
    HarborLight "harbor-light" (2.5, 5.69, 2.5) quayside::harbor_light;
    /// A hut that sells boat trips.
    TicketHut "ticket-hut" (2.8, 2.75, 2.3) quayside::ticket_hut;
    /// Nets hung up to dry.
    NetRack "net-rack" (3.0, 2.02, 1.08) quayside::net_rack;
    /// Sails rolled up on a rack.
    SailRack "sail-rack" (2.65, 1.4, 0.63) quayside::sail_rack;
    /// A board with the tides.
    TideBoard "tide-board" (1.61, 2.37, 0.4) quayside::tide_board;
    /// Baskets of oysters.
    OysterBaskets "oyster-baskets" (1.2, 0.736, 0.61) quayside::oyster_baskets;
    /// A barrel full of ropes.
    RopeBarrel "rope-barrel" (0.944, 0.915, 0.692) quayside::rope_barrel;
    /// A stone with an iron ring.
    MooringRingStone "mooring-ring-stone" (1.07, 0.734, 0.965) quayside::mooring_ring_stone;
    /// A bell on a frame.
    HarborBell "harbor-bell" (1.4, 2.05, 0.8) quayside::harbor_bell;
    /// Fish hung up to dry.
    FishDryingRack "fish-drying-rack" (2.04, 1.76, 0.867) quayside::fish_drying_rack;
    /// A mast with signal flags.
    SignalMast "signal-mast" (3.09, 5.88, 0.68) quayside::signal_mast;
    /// A ship's bell on a stand.
    ShipBell "ship-bell" (0.24, 0.35, 0.18) shiphouse::ship_bell;
    /// A sextant.
    Sextant "sextant" (0.3, 0.312, 0.16) shiphouse::sextant;
    /// A ship's compass in a box.
    CompassBox "compass-box" (0.22, 0.309, 0.269) shiphouse::compass_box;
    /// A ship in a bottle.
    ShipInABottle "ship-in-a-bottle" (0.372, 0.161, 0.127) shiphouse::ship_in_a_bottle;
    /// A large fish on a board.
    MountedFish "mounted-fish" (1.27, 0.56, 0.171) shiphouse::mounted_fish;
    /// Rolled sea charts.
    SeaChart "sea-chart" (0.634, 0.076, 0.49) shiphouse::sea_chart;
    /// A barometer.
    Barometer "barometer" (0.24, 0.509, 0.086) shiphouse::barometer;
    /// A yellow rain hat.
    OilSkinHat "oil-skin-hat" (0.4, 0.172, 0.499) shiphouse::oil_skin_hat;
    /// A life jacket.
    LifeJacket "life-jacket" (0.5, 0.56, 0.264) shiphouse::life_jacket;
    /// Two loungers under a parasol.
    LoungerPair "lounger-pair" (2.57, 2.5, 2.7) lounging::lounger_pair;
    /// A cabana with curtains.
    BeachCabana "beach-cabana" (2.21, 2.75, 2.0) lounging::beach_cabana;
    /// A parasol of straw.
    StrawParasol "straw-parasol" (2.8, 2.83, 2.8) lounging::straw_parasol;
    /// A wicker beach chair with a hood.
    HoodedBeachChair "hooded-beach-chair" (1.29, 1.71, 1.14) lounging::hooded_beach_chair;
    /// A low beach chair.
    LowBeachChair "low-beach-chair" (0.62, 0.85, 0.832) lounging::low_beach_chair;
    /// A towel with a bag and a book.
    TowelAndBag "towel-and-bag" (1.3, 0.489, 1.8) lounging::towel_and_bag;
    /// A sail for shade on poles.
    SunShelter "sun-shelter" (4.76, 2.21, 3.86) lounging::sun_shelter;
    /// An air bed for the water.
    AirBed "air-bed" (0.75, 0.226, 1.8) lounging::air_bed;
    /// A swim ring like a flamingo.
    SwimRing "swim-ring" (1.18, 1.09, 1.54) lounging::swim_ring;
    /// A great castle of sand.
    SandCastleLarge "sand-castle-large" (1.85, 1.78, 1.82) sand_play::sand_castle_large;
    /// Two dolphins of sand.
    SandDolphins "sand-dolphins" (1.92, 0.495, 1.76) sand_play::sand_dolphins;
    /// Boards to throw bean bags at.
    BeanBagBoards "bean-bag-boards" (0.784, 0.343, 4.38) sand_play::bean_bag_boards;
    /// A small round net to bounce a ball on.
    BounceNet "bounce-net" (1.08, 0.388, 1.04) sand_play::bounce_net;
    /// Paddles and a ball.
    PaddleBallSet "paddle-ball-set" (0.525, 0.07, 0.436) sand_play::paddle_ball_set;
    /// A goal for beach soccer.
    BeachGoal "beach-goal" (3.0, 1.85, 1.18) sand_play::beach_goal;
    /// Pegs to throw rings at.
    RingToss "ring-toss" (0.898, 0.386, 0.848) sand_play::ring_toss;
    /// A sled to slide down dunes.
    SandSled "sand-sled" (0.607, 0.21, 1.59) sand_play::sand_sled;
    /// A rack of surfboards.
    SurfboardRack "surfboard-rack" (2.3, 2.49, 0.9) beach_service::surfboard_rack;
    /// A rescue board on a stand.
    RescueBoard "rescue-board" (0.846, 0.837, 3.1) beach_service::rescue_board;
    /// Flags that tell of the surf.
    WarningFlags "warning-flags" (1.1, 3.48, 0.48) beach_service::warning_flags;
    /// A sign that tells of currents.
    RipCurrentSign "rip-current-sign" (1.1, 1.82, 0.126) beach_service::rip_current_sign;
    /// A tap to wash sand off feet.
    FootWash "foot-wash" (1.5, 0.92, 1.5) beach_service::foot_wash;
    /// Two huts to change in.
    ChangingHut "changing-hut" (3.01, 2.56, 1.6) beach_service::changing_hut;
    /// A wheelchair for sand.
    SandWheelchair "sand-wheelchair" (1.1, 1.02, 1.38) beach_service::sand_wheelchair;
    /// A wagon with things for the beach.
    BeachWagon "beach-wagon" (0.776, 1.11, 1.56) beach_service::beach_wagon;
    /// Wetsuits hung up to dry.
    WetsuitRail "wetsuit-rail" (2.0, 1.87, 0.64) beach_service::wetsuit_rail;
    /// A ring of concrete for a beach fire.
    BeachFireRing "beach-fire-ring" (1.5, 0.457, 1.5) beach_service::beach_fire_ring;
    /// A snack bar on the beach.
    BeachSnackBar "beach-snack-bar" (3.5, 3.25, 2.93) beach_service::beach_snack_bar;
    /// A fence that holds the sand.
    SandFence "sand-fence" (3.0, 1.27, 0.073) beach_service::sand_fence;
    /// A mat to walk over the sand on.
    BoardwalkMat "boardwalk-mat" (1.51, 0.395, 3.32) beach_service::boardwalk_mat;
    /// A tractor that cleans the sand.
    BeachTractor "beach-tractor" (1.9, 2.59, 4.34) beach_service::beach_tractor;
    /// Painted drums for litter.
    BeachBins "beach-bins" (1.34, 1.45, 0.611) beach_service::beach_bins;
    /// A first aid hut.
    FirstAidHut "first-aid-hut" (2.36, 2.82, 2.1) beach_service::first_aid_hut;
    /// Lockers for swimmers.
    BeachLockerWall "beach-locker-wall" (2.0, 1.89, 0.75) beach_service::beach_locker_wall;
    /// Rings to swing along.
    HangingRings "hanging-rings" (4.3, 3.27, 1.9) exercise::hanging_rings;
    /// Parallel bars.
    ParallelBars "parallel-bars" (0.76, 1.38, 2.6) exercise::parallel_bars;
    /// Three bars to pull up on.
    HighBars "high-bars" (3.73, 2.56, 0.28) exercise::high_bars;
    /// Ropes to climb.
    ClimbingRopeFrame "climbing-rope-frame" (2.8, 3.43, 1.93) exercise::climbing_rope_frame;
    /// A low beam to walk along.
    BalanceBeam "balance-beam" (3.2, 0.41, 0.6) exercise::balance_beam;
    /// A bench to do sit-ups on.
    SitUpBench "sit-up-bench" (0.6, 0.984, 1.6) exercise::sit_up_bench;
    /// Posts to step from one to the next.
    StepPosts "step-posts" (2.97, 0.627, 0.968) exercise::step_posts;
    /// A rowing machine outdoors.
    OutdoorRower "outdoor-rower" (0.664, 1.43, 1.57) exercise::outdoor_rower;
    /// A post with wheels to stretch arms.
    StretchPost "stretch-post" (1.72, 1.85, 0.46) exercise::stretch_post;
    /// A sand dollar.
    SandDollar "sand-dollar" (0.08, 0.012, 0.079) shore_finds::sand_dollar;
    /// A sea urchin.
    SeaUrchin "sea-urchin" (0.16, 0.096, 0.16) shore_finds::sea_urchin;
    /// The shell of a crab.
    CrabShell "crab-shell" (0.221, 0.05, 0.177) shore_finds::crab_shell;
    /// A jellyfish on the sand.
    StrandedJellyfish "stranded-jellyfish" (0.643, 0.07, 0.634) shore_finds::stranded_jellyfish;
    /// A branch of coral.
    CoralBranch "coral-branch" (0.209, 0.201, 0.139) shore_finds::coral_branch;
    /// A rock with mussels and anemones.
    TidePoolRock "tide-pool-rock" (1.43, 0.589, 1.17) shore_finds::tide_pool_rock;
    /// Grass on a small dune.
    DuneGrass "dune-grass" (1.33, 0.97, 1.14) shore_finds::dune_grass;
    /// Ice plant in flower.
    IcePlant "ice-plant" (1.19, 0.135, 1.27) shore_finds::ice_plant;
    /// Pieces of sea glass.
    SeaGlass "sea-glass" (0.156, 0.014, 0.118) shore_finds::sea_glass;
    /// A statue of a surfer.
    SurferStatue "surfer-statue" (2.28, 2.56, 1.3) statues_people::surfer_statue;
    /// A statue of a fisherman.
    FishermanStatue "fisherman-statue" (1.3, 3.31, 1.61) statues_people::fisherman_statue;
    /// A bench with somebody reading, in bronze.
    ReadingStatue "reading-statue" (1.9, 1.45, 1.0) statues_people::reading_statue;
    /// A statue of a dancer.
    DancerStatue "dancer-statue" (1.29, 3.0, 1.35) statues_people::dancer_statue;
    /// An angel of stone.
    AngelStatue "angel-statue" (1.7, 3.05, 1.1) statues_people::angel_statue;
    /// A statue of a sea captain.
    ExplorerStatue "explorer-statue" (1.3, 3.16, 1.49) statues_people::explorer_statue;
    /// A statue of a guitar player.
    MusicianStatue "musician-statue" (1.53, 1.75, 1.5) statues_people::musician_statue;
    /// A statue of a runner.
    RunnerStatue "runner-statue" (1.8, 2.31, 1.1) statues_people::runner_statue;
    /// Leaping dolphins in bronze.
    DolphinStatue "dolphin-statue" (1.7, 2.26, 1.7) statues_beasts::dolphin_statue;
    /// A sea lion in bronze.
    SeaLionStatue "sea-lion-statue" (1.38, 1.83, 1.85) statues_beasts::sea_lion_statue;
    /// A pelican in bronze.
    PelicanStatue "pelican-statue" (0.9, 2.1, 1.27) statues_beasts::pelican_statue;
    /// A bear in bronze.
    BearStatue "bear-statue" (1.4, 1.87, 2.54) statues_beasts::bear_statue;
    /// An eagle on a column.
    EagleStatue "eagle-statue" (2.24, 3.27, 1.11) statues_beasts::eagle_statue;
    /// A stag in bronze.
    DeerStatue "deer-statue" (1.1, 2.81, 1.9) statues_beasts::deer_statue;
    /// An elephant of stone.
    ElephantStatue "elephant-statue" (1.33, 2.05, 2.55) statues_beasts::elephant_statue;
    /// A great tortoise in bronze.
    TortoiseStatue "tortoise-statue" (1.11, 0.835, 1.69) statues_beasts::tortoise_statue;
    /// An owl carved from a trunk.
    OwlPost "owl-post" (0.71, 1.95, 0.715) statues_beasts::owl_post;
    /// A sculpture of three sails.
    SailSculpture "sail-sculpture" (2.3, 4.63, 2.2) sculptures::sail_sculpture;
    /// A sculpture of a wave.
    WaveSculpture "wave-sculpture" (2.6, 1.46, 1.1) sculptures::wave_sculpture;
    /// A leaning arch of steel.
    ArchSculpture "arch-sculpture" (3.3, 3.19, 1.3) sculptures::arch_sculpture;
    /// A sculpture of stacked cubes.
    CubeSculpture "cube-sculpture" (1.6, 2.65, 1.6) sculptures::cube_sculpture;
    /// A spiral of steel.
    SpiralSculpture "spiral-sculpture" (1.9, 3.62, 1.9) sculptures::spiral_sculpture;
    /// A knot of stone.
    KnotSculpture "knot-sculpture" (1.64, 2.35, 1.2) sculptures::knot_sculpture;
    /// Great stones, one on another.
    BalancedStones "balanced-stones" (1.24, 2.56, 1.04) sculptures::balanced_stones;
    /// A tall flower of steel.
    SteelFlower "steel-flower" (1.52, 3.35, 1.13) sculptures::steel_flower;
    /// A wheel that turns in the wind.
    WindSpinner "wind-spinner" (1.7, 3.29, 0.8) sculptures::wind_spinner;
    /// A fountain with a dolphin.
    DolphinFountain "dolphin-fountain" (3.16, 1.62, 3.13) fountains::dolphin_fountain;
    /// Jets of water out of the ground.
    GroundJets "ground-jets" (3.0, 1.83, 3.0) fountains::ground_jets;
    /// A fountain with a lion's head.
    WallFountain "wall-fountain" (1.8, 2.26, 1.14) fountains::wall_fountain;
    /// A ball of stone that water turns.
    BallFountain "ball-fountain" (2.0, 1.5, 2.0) fountains::ball_fountain;
    /// A wall with names cut in it.
    MemorialWall "memorial-wall" (3.2, 2.05, 1.0) fountains::memorial_wall;
    /// A round gate of stone.
    MoonGate "moon-gate" (3.1, 2.82, 0.7) fountains::moon_gate;
    /// A lantern of stone.
    StoneLantern "stone-lantern" (0.84, 1.7, 0.728) fountains::stone_lantern;
    /// A winding bench in mosaic.
    MosaicBench "mosaic-bench" (3.54, 0.86, 1.26) fountains::mosaic_bench;
    /// An ice cream cart.
    IceCreamCart "ice-cream-cart" (2.0, 2.35, 2.1) food_carts::ice_cream_cart;
    /// A cart of fruit.
    FruitCart "fruit-cart" (2.0, 2.3, 1.3) food_carts::fruit_cart;
    /// A coffee cart.
    CoffeeCart "coffee-cart" (1.8, 2.44, 1.2) food_carts::coffee_cart;
    /// A pretzel cart.
    PretzelCart "pretzel-cart" (1.28, 1.81, 0.84) food_carts::pretzel_cart;
    /// A cart that presses oranges.
    JuiceCart "juice-cart" (1.6, 2.22, 0.826) food_carts::juice_cart;
    /// A cart of roasted corn.
    CornCart "corn-cart" (1.9, 2.3, 2.0) food_carts::corn_cart;
    /// A cotton candy cart.
    CottonCandyCart "cotton-candy-cart" (1.2, 2.15, 1.09) food_carts::cotton_candy_cart;
    /// A taco stand.
    TacoStand "taco-stand" (2.3, 2.5, 1.5) food_carts::taco_stand;
    /// A lemonade stand.
    LemonadeStand "lemonade-stand" (1.4, 2.13, 0.62) food_carts::lemonade_stand;
    /// A cart of souvenirs.
    SouvenirCart "souvenir-cart" (1.8, 2.35, 1.2) trade_carts::souvenir_cart;
    /// A cart of hats and sunglasses.
    HatCart "hat-cart" (1.4, 2.07, 0.773) trade_carts::hat_cart;
    /// A cart of old books.
    BookCart "book-cart" (1.62, 1.62, 0.9) trade_carts::book_cart;
    /// The stand of a portrait painter.
    PaintersStand "painters-stand" (2.13, 1.76, 0.914) trade_carts::painters_stand;
    /// A stand of shirts.
    ShirtStand "shirt-stand" (2.3, 2.6, 1.5) trade_carts::shirt_stand;
    /// A stall of potted plants.
    PlantStall "plant-stall" (1.8, 1.34, 0.96) trade_carts::plant_stall;
    /// A small robot that brings things.
    DeliveryRobot "delivery-robot" (0.626, 1.3, 0.84) trade_carts::delivery_robot;
    /// A bike that carries things.
    CargoBike "cargo-bike" (0.65, 1.06, 2.64) trade_carts::cargo_bike;
    /// A bike taxi.
    Pedicab "pedicab" (1.18, 1.88, 2.5) trade_carts::pedicab;
    /// A street sweeper's cart.
    SweepersCart "sweepers-cart" (1.32, 1.83, 0.616) trade_carts::sweepers_cart;
    /// A hand truck with boxes.
    HandTruck "hand-truck" (0.586, 1.31, 0.623) trade_carts::hand_truck;
    /// A mobility scooter.
    MobilityScooter "mobility-scooter" (0.706, 1.16, 1.3) trade_carts::mobility_scooter;
    /// A stroller.
    Stroller "stroller" (0.586, 1.02, 0.98) trade_carts::stroller;
    /// A shopping bag on wheels.
    ShoppingTrolleyBag "shopping-trolley-bag" (0.441, 1.0, 0.39) trade_carts::shopping_trolley_bag;
    /// A curved bench.
    CurvedBench "curved-bench" (2.58, 0.472, 0.828) street_seats::curved_bench;
    /// A bench that swings from a frame.
    SwingBench "swing-bench" (2.39, 2.21, 1.28) street_seats::swing_bench;
    /// A bench with arms of iron.
    IronBench "iron-bench" (1.69, 0.966, 0.703) street_seats::iron_bench;
    /// A bench that charges phones.
    ChargingBench "charging-bench" (1.8, 0.518, 0.5) street_seats::charging_bench;
    /// A small deck with seats and plants.
    StreetDeck "street-deck" (3.8, 0.88, 1.8) street_seats::street_deck;
    /// A ping-pong table of stone.
    StonePingPong "stone-ping-pong" (2.74, 0.915, 1.6) street_seats::stone_ping_pong;
    /// A painted piano for everyone.
    StreetPiano "street-piano" (1.52, 1.25, 1.26) street_seats::street_piano;
    /// Round seats of stone.
    StoneSeats "stone-seats" (2.31, 0.5, 1.36) street_seats::stone_seats;
    /// A bike pump for everyone.
    BikePump "bike-pump" (0.482, 1.2, 0.4) street_seats::bike_pump;
    /// A palm in a large pot.
    PottedPalm "potted-palm" (1.98, 2.17, 1.96) street_pots::potted_palm;
    /// An olive tree in a pot.
    PottedOlive "potted-olive" (1.19, 2.12, 1.11) street_pots::potted_olive;
    /// An orange tree in a white tub.
    PottedOrangeTree "potted-orange-tree" (0.89, 1.98, 0.936) street_pots::potted_orange_tree;
    /// A clipped box tree in a pot.
    ClippedBoxPot "clipped-box-pot" (0.536, 1.7, 0.532) street_pots::clipped_box_pot;
    /// Bougainvillea in a pot.
    BougainvilleaPot "bougainvillea-pot" (0.925, 1.77, 0.702) street_pots::bougainvillea_pot;
    /// Birds of paradise in a pot.
    ParadiseFlowerPot "paradise-flower-pot" (1.2, 1.5, 1.11) street_pots::paradise_flower_pot;
    /// A trough of agaves.
    AgaveTrough "agave-trough" (1.6, 0.992, 0.635) street_pots::agave_trough;
    /// A bowl of succulents.
    SucculentBowl "succulent-bowl" (0.88, 0.351, 0.867) street_pots::succulent_bowl;
    /// A box of lavender.
    LavenderBox "lavender-box" (1.12, 0.91, 0.46) street_pots::lavender_box;
    /// A post with hanging flowers.
    HangingBaskets "hanging-baskets" (1.63, 3.2, 0.539) street_posts::hanging_baskets;
    /// A post with banners.
    BannerPost "banner-post" (1.44, 4.36, 0.32) street_posts::banner_post;
    /// Posts with chains between them.
    ChainedPosts "chained-posts" (2.82, 0.955, 0.22) street_posts::chained_posts;
    /// A post that fills water bottles.
    WaterRefillPost "water-refill-post" (0.69, 1.3, 0.377) street_posts::water_refill_post;
    /// Three bins for sorting.
    SortingBins "sorting-bins" (1.49, 1.09, 0.53) street_posts::sorting_bins;
    /// A post for cigarette ends.
    AshPost "ash-post" (0.34, 1.22, 0.34) street_posts::ash_post;
    /// An arch that sprays cool mist.
    MistArch "mist-arch" (2.6, 2.55, 0.6) street_posts::mist_arch;
    /// A mirror on a post at a corner.
    CornerMirror "corner-mirror" (0.8, 2.74, 0.338) street_posts::corner_mirror;
    /// A sign that shows how fast you go.
    SpeedDisplay "speed-display" (0.75, 3.2, 0.35) street_posts::speed_display;
    /// A button for crossing the street.
    CrossingButton "crossing-button" (0.2, 1.38, 0.23) street_posts::crossing_button;
    /// A stand for parking cars for guests.
    ValetStand "valet-stand" (1.9, 2.3, 2.0) street_posts::valet_stand;
    /// A stand where guests are greeted.
    HostsStand "hosts-stand" (0.66, 1.48, 0.45) street_posts::hosts_stand;
    /// A case with the menu outside.
    MenuCase "menu-case" (0.52, 1.62, 0.4) street_posts::menu_case;
    /// A rail with flowers round a patio.
    PatioRail "patio-rail" (2.18, 1.07, 0.395) street_posts::patio_rail;
    /// A sign where cabs wait.
    CabRankSign "cab-rank-sign" (0.62, 2.75, 0.28) street_posts::cab_rank_sign;
    /// A pillar that shows the way.
    WayPillar "way-pillar" (0.7, 2.35, 0.35) street_posts::way_pillar;
    /// A tall sign at a stop.
    TramTotem "tram-totem" (0.56, 3.0, 0.4) street_posts::tram_totem;
    /// A guard round the trunk of a tree.
    TrunkGuard "trunk-guard" (0.717, 1.55, 0.736) street_posts::trunk_guard;
    /// A metal rail for crowds.
    CrowdRail "crowd-rail" (2.14, 1.09, 0.6) roadworks::crowd_rail;
    /// A plastic barrier filled with water.
    WaterBarrier "water-barrier" (1.58, 0.91, 0.51) roadworks::water_barrier;
    /// Steel plates over a trench.
    RoadPlates "road-plates" (2.48, 0.057, 1.83) roadworks::road_plates;
    /// A guard round an open manhole.
    HoleGuard "hole-guard" (1.71, 1.05, 1.04) roadworks::hole_guard;
    /// A striped drum for the road.
    TrafficDrum "traffic-drum" (0.72, 1.06, 0.72) roadworks::traffic_drum;
    /// A sign for a way round.
    DetourSign "detour-sign" (1.15, 1.31, 0.688) roadworks::detour_sign;
    /// A sign for works ahead.
    RoadworksSign "roadworks-sign" (1.3, 2.26, 0.87) roadworks::roadworks_sign;
    /// A traffic light on wheels.
    RoadLightTrailer "road-light-trailer" (1.15, 2.98, 1.55) roadworks::road_light_trailer;
    /// A pile of traffic cones.
    ConePile "cone-pile" (0.887, 1.02, 0.47) roadworks::cone_pile;
    // The sixth library.
    /// A speed limit sign.
    SpeedLimitSign "speed-limit-sign" (0.61, 2.68, 0.18) signs_rules::speed_limit_sign;
    /// A no entry sign.
    NoEntrySign "no-entry-sign" (0.76, 2.68, 0.18) signs_rules::no_entry_sign;
    /// A one way sign.
    OneWaySign "one-way-sign" (0.941, 2.6, 0.18) signs_rules::one_way_sign;
    /// A wrong way sign.
    WrongWaySign "wrong-way-sign" (0.91, 2.6, 0.18) signs_rules::wrong_way_sign;
    /// A no U-turn sign.
    NoUTurnSign "no-u-turn-sign" (0.61, 2.65, 0.18) signs_rules::no_u_turn_sign;
    /// A keep right sign.
    KeepRightSign "keep-right-sign" (0.61, 2.68, 0.18) signs_rules::keep_right_sign;
    /// A sign for turning lanes.
    TurnLanesSign "turn-lanes-sign" (0.91, 2.68, 0.18) signs_rules::turn_lanes_sign;
    /// A sign for street cleaning days.
    StreetCleaningSign "street-cleaning-sign" (0.31, 2.43, 0.18) signs_rules::street_cleaning_sign;
    /// A sign for disabled parking.
    DisabledParkingSign "disabled-parking-sign" (0.31, 2.13, 0.18) signs_rules::disabled_parking_sign;
    /// A sign for people crossing.
    WalkersAheadSign "walkers-ahead-sign" (1.06, 2.88, 0.18) signs_warn::walkers_ahead_sign;
    /// A school crossing sign.
    SchoolSign "school-sign" (0.8, 2.75, 0.18) signs_warn::school_sign;
    /// A sign for a winding road.
    BendsSign "bends-sign" (1.06, 2.88, 0.18) signs_warn::bends_sign;
    /// A steep hill sign.
    SteepHillSign "steep-hill-sign" (1.06, 2.88, 0.18) signs_warn::steep_hill_sign;
    /// A sign for deer on the road.
    DeerSign "deer-sign" (1.06, 2.88, 0.18) signs_warn::deer_sign;
    /// A slippery road sign.
    SlipperySign "slippery-sign" (1.06, 2.88, 0.18) signs_warn::slippery_sign;
    /// A dead end sign.
    DeadEndSign "dead-end-sign" (1.06, 2.88, 0.18) signs_warn::dead_end_sign;
    /// A speed bump sign.
    BumpAheadSign "bump-ahead-sign" (1.06, 2.88, 0.18) signs_warn::bump_ahead_sign;
    /// A sign for traffic lights ahead.
    LightsAheadSign "lights-ahead-sign" (1.06, 2.88, 0.18) signs_warn::lights_ahead_sign;
    /// Two street name signs.
    StreetNameSign "street-name-sign" (0.86, 3.06, 0.86) signs_ways::street_name_sign;
    /// A parking sign.
    ParkingPlaceSign "parking-place-sign" (0.61, 2.65, 0.18) signs_ways::parking_place_sign;
    /// A hospital sign.
    HospitalSign "hospital-sign" (0.61, 2.65, 0.18) signs_ways::hospital_sign;
    /// A highway number sign.
    HighwayShield "highway-shield" (0.62, 2.98, 0.18) signs_ways::highway_shield;
    /// A bike route sign.
    BikeRouteSign "bike-route-sign" (0.61, 2.53, 0.18) signs_ways::bike_route_sign;
    /// A carved sign to the beach.
    BeachWaySign "beach-way-sign" (1.4, 1.89, 0.127) signs_ways::beach_way_sign;
    /// A stone sign at the edge of town.
    WelcomeToTown "welcome-to-town" (3.38, 2.05, 0.868) signs_ways::welcome_to_town;
    /// A sign for a scenic view.
    ViewpointSign "viewpoint-sign" (1.2, 2.0, 0.126) signs_ways::viewpoint_sign;
    /// A freeway entrance sign.
    FreewayEntranceSign "freeway-entrance-sign" (1.22, 2.7, 0.062) signs_ways::freeway_entrance_sign;
    /// A traffic light on a post.
    TrafficLight "traffic-light" (0.56, 3.58, 0.56) signals::traffic_light;
    /// A signal for people crossing.
    WalkSignal "walk-signal" (0.48, 2.75, 0.47) signals::walk_signal;
    /// A flashing light at a crossing.
    FlashingBeacon "flashing-beacon" (1.0, 3.24, 0.309) signals::flashing_beacon;
    /// A street lamp with two arms.
    DoubleStreetLamp "double-street-lamp" (2.16, 4.29, 0.449) signals::double_street_lamp;
    /// A street lamp with five globes.
    GlobeStreetLamp "globe-street-lamp" (1.18, 3.41, 1.18) signals::globe_street_lamp;
    /// A low light beside a path.
    PathLight "path-light" (0.22, 0.91, 0.22) signals::path_light;
    /// A street lamp with its own solar panel.
    SolarStreetLamp "solar-street-lamp" (1.0, 4.57, 1.8) signals::solar_street_lamp;
    /// A mast with floodlights.
    FloodlightMast "floodlight-mast" (2.0, 6.7, 0.68) signals::floodlight_mast;
    /// A speed hump.
    SpeedHump "speed-hump" (3.6, 0.085, 1.8) street_set::speed_hump;
    /// A block that stops wheels.
    WheelStop "wheel-stop" (1.8, 0.117, 0.2) street_set::wheel_stop;
    /// A drain in the gutter.
    StreetDrain "street-drain" (1.0, 0.07, 0.6) street_set::street_drain;
    /// A manhole cover.
    ManholeCover "manhole-cover" (0.84, 0.04, 0.84) street_set::manhole_cover;
    /// A ramp down a curb.
    CurbRamp "curb-ramp" (1.5, 0.15, 1.2) street_set::curb_ramp;
    /// A grate round a street tree.
    TreeGrate "tree-grate" (1.4, 0.04, 1.4) street_set::tree_grate;
    /// A bench with an advertisement.
    BusBench "bus-bench" (1.9, 0.94, 0.51) street_set::bus_bench;
    /// Flexible posts on a strip.
    RoadTubes "road-tubes" (2.4, 0.91, 0.18) street_set::road_tubes;
    /// A heavy planter that keeps cars out.
    PlanterBarrier "planter-barrier" (2.06, 1.25, 1.0) street_set::planter_barrier;
    /// A power pole with a transformer.
    PowerPole "power-pole" (2.4, 8.4, 0.845) services::power_pole;
    /// A transformer on the ground.
    GroundTransformer "ground-transformer" (1.4, 1.17, 1.3) services::ground_transformer;
    /// A cabinet with telephone lines.
    TelephoneCabinet "telephone-cabinet" (1.1, 1.45, 0.5) services::telephone_cabinet;
    /// A gas meter.
    GasMeter "gas-meter" (0.46, 0.86, 0.304) services::gas_meter;
    /// Water pipes with valves.
    WaterValves "water-valves" (1.42, 0.872, 0.248) services::water_valves;
    /// A mast for mobile phones.
    PhoneMast "phone-mast" (2.1, 11.3, 1.87) services::phone_mast;
    /// A large dish antenna.
    LargeDishAntenna "large-dish-antenna" (3.0, 3.44, 2.16) services::large_dish_antenna;
    /// A post that marks a buried pipe.
    PipelineMarker "pipeline-marker" (0.18, 1.27, 0.18) services::pipeline_marker;
    /// A hibiscus bush.
    HibiscusBush "hibiscus-bush" (1.29, 1.2, 1.25) bushes::hibiscus_bush;
    /// An oleander bush.
    OleanderBush "oleander-bush" (1.82, 2.27, 1.92) bushes::oleander_bush;
    /// An azalea in full flower.
    AzaleaBush "azalea-bush" (1.13, 0.724, 1.11) bushes::azalea_bush;
    /// A lantana bush.
    LantanaBush "lantana-bush" (1.33, 0.68, 1.25) bushes::lantana_bush;
    /// A camellia bush.
    CamelliaBush "camellia-bush" (1.2, 1.87, 1.23) bushes::camellia_bush;
    /// A rosemary bush.
    RosemaryBush "rosemary-bush" (0.818, 0.751, 0.812) bushes::rosemary_bush;
    /// A manzanita with red branches.
    ManzanitaBush "manzanita-bush" (2.06, 1.72, 1.91) bushes::manzanita_bush;
    /// A sagebrush of the hills.
    SageBrush "sage-brush" (1.14, 0.894, 1.17) bushes::sage_brush;
    /// A butterfly bush.
    ButterflyBush "butterfly-bush" (1.92, 1.75, 1.69) bushes::butterfly_bush;
    /// A lemon tree.
    LemonTree "lemon-tree" (1.93, 2.69, 1.95) young_trees::lemon_tree;
    /// A fig tree.
    FigTree "fig-tree" (1.88, 1.98, 1.98) young_trees::fig_tree;
    /// A banana plant.
    BananaPlant "banana-plant" (3.01, 2.41, 2.44) young_trees::banana_plant;
    /// A Joshua tree.
    JoshuaTree "joshua-tree" (2.99, 3.32, 1.48) young_trees::joshua_tree;
    /// A small maple with red leaves.
    RedMaple "red-maple" (2.09, 2.27, 2.04) young_trees::red_maple;
    /// A birch with a white trunk.
    WhiteBirch "white-birch" (1.97, 4.52, 1.65) young_trees::white_birch;
    /// A cherry tree in blossom.
    BlossomTree "blossom-tree" (2.49, 2.92, 2.55) young_trees::blossom_tree;
    /// A young tree tied to stakes.
    StakedSapling "staked-sapling" (1.1, 2.51, 1.1) young_trees::staked_sapling;
    /// A tree fern.
    TreeFern "tree-fern" (2.49, 1.54, 2.49) young_trees::tree_fern;
    /// A clump of bamboo.
    BambooClump "bamboo-clump" (2.02, 3.21, 2.11) leaves_and_spikes::bamboo_clump;
    /// Tufts of blue grass.
    BlueFescue "blue-fescue" (1.35, 0.462, 0.854) leaves_and_spikes::blue_fescue;
    /// A plant with huge leaves.
    ElephantEars "elephant-ears" (1.99, 1.38, 1.84) leaves_and_spikes::elephant_ears;
    /// A clump of birds of paradise.
    ParadiseClump "paradise-clump" (1.48, 1.8, 1.5) leaves_and_spikes::paradise_clump;
    /// A yucca in flower.
    SpanishYucca "spanish-yucca" (1.46, 2.08, 1.51) leaves_and_spikes::spanish_yucca;
    /// A large aloe in flower.
    AloePlant "aloe-plant" (1.02, 1.12, 1.01) leaves_and_spikes::aloe_plant;
    /// A dragon tree.
    DragonTree "dragon-tree" (1.87, 2.11, 2.03) leaves_and_spikes::dragon_tree;
    /// A sago palm.
    SagoPalm "sago-palm" (1.76, 0.706, 1.73) leaves_and_spikes::sago_palm;
    /// An agave with a tall flower.
    CenturyBloom "century-bloom" (1.81, 4.14, 1.9) leaves_and_spikes::century_bloom;
    /// Irises.
    IrisBed "iris-bed" (0.868, 0.73, 0.541) flower_beds::iris_bed;
    /// Blue African lilies.
    AfricanLilies "african-lilies" (0.927, 1.11, 0.939) flower_beds::african_lilies;
    /// Golden poppies.
    GoldenPoppies "golden-poppies" (1.14, 0.411, 1.08) flower_beds::golden_poppies;
    /// Daffodils.
    Daffodils "daffodils" (0.8, 0.48, 0.549) flower_beds::daffodils;
    /// Marigolds.
    Marigolds "marigolds" (1.08, 0.312, 0.734) flower_beds::marigolds;
    /// Tall hollyhocks.
    Hollyhocks "hollyhocks" (1.33, 1.99, 0.806) flower_beds::hollyhocks;
    /// Red geraniums.
    GeraniumBed "geranium-bed" (1.06, 0.396, 0.709) flower_beds::geranium_bed;
    /// Foxgloves.
    Foxgloves "foxgloves" (0.981, 1.25, 0.576) flower_beds::foxgloves;
    /// Large dahlias.
    Dahlias "dahlias" (1.14, 0.991, 0.717) flower_beds::dahlias;
    /// A clipped hedge.
    ClippedHedge "clipped-hedge" (2.21, 1.15, 0.764) hedges::clipped_hedge;
    /// A hedge in flower.
    FloweringHedge "flowering-hedge" (2.24, 1.39, 0.831) hedges::flowering_hedge;
    /// A wall grown over with ivy.
    IvyWall "ivy-wall" (2.1, 1.85, 0.386) hedges::ivy_wall;
    /// Roses on a lattice.
    ClimbingRoses "climbing-roses" (1.42, 2.01, 0.199) hedges::climbing_roses;
    /// An arch cut out of a hedge.
    HedgeArch "hedge-arch" (2.73, 3.08, 0.905) hedges::hedge_arch;
    /// A bush cut in a spiral.
    SpiralTopiary "spiral-topiary" (0.698, 2.02, 0.759) hedges::spiral_topiary;
    /// A bush cut in a cone.
    ConeTopiary "cone-topiary" (0.794, 1.9, 0.823) hedges::cone_topiary;
    /// A bush cut like a rabbit.
    RabbitTopiary "rabbit-topiary" (0.889, 2.04, 1.56) hedges::rabbit_topiary;
    /// A fern in a hanging basket.
    HangingFern "hanging-fern" (0.896, 0.815, 0.797) hedges::hanging_fern;
    /// Tomatoes in wire cages.
    TomatoPlants "tomato-plants" (1.7, 1.1, 0.5) crops::tomato_plants;
    /// A patch of corn.
    CornRows "corn-rows" (2.3, 2.46, 2.32) crops::corn_rows;
    /// A row of grape vines.
    GrapeVines "grape-vines" (2.29, 1.54, 0.4) crops::grape_vines;
    /// Pumpkins on their vines.
    PumpkinPatch "pumpkin-patch" (1.85, 0.453, 1.34) crops::pumpkin_patch;
    /// Rows of lettuce.
    LettuceRows "lettuce-rows" (1.9, 0.3, 1.05) crops::lettuce_rows;
    /// A spiral bed of herbs.
    HerbSpiral "herb-spiral" (1.58, 0.852, 1.73) crops::herb_spiral;
    /// Strawberries in stacked pots.
    StrawberryTower "strawberry-tower" (0.758, 1.23, 0.77) crops::strawberry_tower;
    /// Beans on poles.
    BeanPoles "bean-poles" (1.0, 2.11, 1.14) crops::bean_poles;
    /// Potatoes grown in a sack.
    PotatoSack "potato-sack" (0.862, 0.873, 0.763) crops::potato_sack;
    /// An outdoor unit for cooling.
    CoolingUnit "cooling-unit" (0.95, 0.902, 1.01) house_machines::cooling_unit;
    /// A cooler for a window.
    WindowCooler "window-cooler" (0.66, 0.44, 0.557) house_machines::window_cooler;
    /// A large propane tank.
    PropaneTank "propane-tank" (2.2, 1.44, 1.0) house_machines::propane_tank;
    /// A generator for power cuts.
    StandbyGenerator "standby-generator" (1.4, 0.88, 0.85) house_machines::standby_generator;
    /// A pump and a filter for a pool.
    PoolPump "pool-pump" (1.5, 1.02, 0.8) house_machines::pool_pump;
    /// A solar water heater.
    RoofWaterHeater "roof-water-heater" (1.8, 1.49, 1.49) house_machines::roof_water_heater;
    /// A battery for a house with solar panels.
    HomeBattery "home-battery" (1.08, 1.5, 0.179) house_machines::home_battery;
    /// A satellite dish for television.
    SatelliteDish "satellite-dish" (0.74, 0.989, 0.77) house_machines::satellite_dish;
    /// A vent that turns in the wind.
    RoofVent "roof-vent" (0.52, 0.54, 0.52) house_machines::roof_vent;
    /// A mailbox on a post.
    CurbMailbox "curb-mailbox" (0.204, 1.21, 0.557) front_yard::curb_mailbox;
    /// A mailbox in a brick pillar.
    BrickMailbox "brick-mailbox" (0.76, 1.4, 0.76) front_yard::brick_mailbox;
    /// A stone with the number of the house.
    NumberStone "number-stone" (1.25, 0.651, 0.389) front_yard::number_stone;
    /// A lantern on a post by the path.
    PorchLanternPost "porch-lantern-post" (0.44, 2.24, 0.26) front_yard::porch_lantern_post;
    /// A white bench with slats.
    PorchBench "porch-bench" (1.43, 0.98, 0.56) front_yard::porch_bench;
    /// A box for parcels by the door.
    ParcelDropBox "parcel-drop-box" (0.55, 1.03, 0.5) front_yard::parcel_drop_box;
    /// Flowers in crates by a door.
    MilkCratePlanter "milk-crate-planter" (0.845, 0.749, 0.435) front_yard::milk_crate_planter;
    /// A tall board that says welcome.
    WelcomePlank "welcome-plank" (0.26, 1.49, 0.367) front_yard::welcome_plank;
    /// A flag on a slanted pole.
    WallFlag "wall-flag" (0.1, 1.63, 1.29) front_yard::wall_flag;
    /// A striped awning.
    StripedAwning "striped-awning" (2.43, 0.87, 1.13) house_parts::striped_awning;
    /// A box of flowers under a window.
    WindowBox "window-box" (1.36, 0.491, 0.316) house_parts::window_box;
    /// A small iron balcony.
    IronBalcony "iron-balcony" (1.8, 1.32, 0.8) house_parts::iron_balcony;
    /// A window with wooden shutters.
    WoodenShutters "wooden-shutters" (2.0, 1.48, 0.24) house_parts::wooden_shutters;
    /// A brick chimney.
    BrickChimney "brick-chimney" (1.1, 2.29, 0.8) house_parts::brick_chimney;
    /// A window for a sloping roof.
    DormerWindow "dormer-window" (1.66, 1.74, 1.5) house_parts::dormer_window;
    /// Brick steps with a rail.
    FrontSteps "front-steps" (1.56, 1.4, 1.09) house_parts::front_steps;
    /// A small roof on two columns.
    PorchRoof "porch-roof" (3.17, 3.61, 1.7) house_parts::porch_roof;
    /// A bay window.
    BayWindow "bay-window" (2.42, 2.45, 0.624) house_parts::bay_window;
    /// A sign that hangs over a door.
    HangingShopSign "hanging-shop-sign" (0.1, 1.19, 1.06) roof_and_front::hanging_shop_sign;
    /// A striped barber pole.
    BarberPole "barber-pole" (0.24, 0.89, 0.27) roof_and_front::barber_pole;
    /// A neon sign that says open.
    NeonOpenSign "neon-open-sign" (1.0, 0.7, 0.049) roof_and_front::neon_open_sign;
    /// A wooden water tank on legs.
    RoofWaterTank "roof-water-tank" (2.68, 4.75, 2.68) roof_and_front::roof_water_tank;
    /// A weather vane with a rooster.
    WeatherVane "weather-vane" (1.09, 1.3, 0.68) roof_and_front::weather_vane;
    /// An aerial for television.
    RoofAerial "roof-aerial" (1.34, 2.41, 1.66) roof_and_front::roof_aerial;
    /// A window in a roof.
    RoofSkylight "roof-skylight" (1.2, 0.519, 1.0) roof_and_front::roof_skylight;
    /// A large machine for a flat roof.
    RoofFanBox "roof-fan-box" (2.75, 1.58, 1.56) roof_and_front::roof_fan_box;
    /// A clock that stands out from a wall.
    WallClockSign "wall-clock-sign" (0.224, 0.837, 0.89) roof_and_front::wall_clock_sign;
    /// A gazebo with six posts.
    GardenGazebo "garden-gazebo" (3.9, 4.15, 3.38) large_yard::garden_gazebo;
    /// A tree house with a ladder.
    TreeHouse "tree-house" (4.16, 5.51, 4.2) large_yard::tree_house;
    /// A slide for a swimming pool.
    PoolSlide "pool-slide" (1.15, 2.62, 3.3) large_yard::pool_slide;
    /// A diving board.
    DivingBoard "diving-board" (0.634, 1.25, 3.22) large_yard::diving_board;
    /// A bench for potting plants.
    PottingBench "potting-bench" (1.4, 1.58, 0.627) large_yard::potting_bench;
    /// A pond with koi.
    KoiPond "koi-pond" (2.3, 0.903, 2.2) large_yard::koi_pond;
    /// A kitchen for a garden.
    OutdoorKitchen "outdoor-kitchen" (2.52, 1.34, 0.82) large_yard::outdoor_kitchen;
    /// A shower in the open.
    OutdoorShower "outdoor-shower" (1.19, 2.3, 0.98) large_yard::outdoor_shower;
    /// Stepping stones in gravel.
    SteppingStones "stepping-stones" (1.0, 0.07, 2.6) large_yard::stepping_stones;
    /// A double gate of iron.
    IronGate "iron-gate" (4.14, 2.52, 0.64) walls_and_gates::iron_gate;
    /// A white garden gate under an arch.
    PicketGate "picket-gate" (1.26, 2.51, 0.132) walls_and_gates::picket_gate;
    /// A piece of white picket fence.
    PicketFence "picket-fence" (2.1, 1.08, 0.14) walls_and_gates::picket_fence;
    /// A piece of iron railing.
    IronRailing "iron-railing" (2.1, 1.2, 0.097) walls_and_gates::iron_railing;
    /// A piece of wall of loose stones.
    DryStoneWall "dry-stone-wall" (2.11, 0.992, 0.48) walls_and_gates::dry_stone_wall;
    /// A brick pillar with a lamp.
    GatePillar "gate-pillar" (0.72, 2.22, 0.72) walls_and_gates::gate_pillar;
    /// Steps of timber and gravel.
    TimberSteps "timber-steps" (1.3, 0.7, 1.55) walls_and_gates::timber_steps;
    /// A tall gate of boards.
    BoardGate "board-gate" (1.52, 2.09, 0.2) walls_and_gates::board_gate;
    /// A piece of wire fence.
    WireFencePanel "wire-fence-panel" (2.47, 1.91, 0.07) walls_and_gates::wire_fence_panel;
    /// A soccer goal with a net.
    SoccerGoal "soccer-goal" (3.75, 1.88, 1.47) ball_games::soccer_goal;
    /// Goal posts for football.
    FieldGoalPosts "field-goal-posts" (6.0, 8.5, 2.28) ball_games::field_goal_posts;
    /// A tennis net.
    TennisNet "tennis-net" (6.5, 1.13, 0.097) ball_games::tennis_net;
    /// A high chair for a tennis umpire.
    UmpireChair "umpire-chair" (0.962, 3.1, 1.05) ball_games::umpire_chair;
    /// A tall fence behind home plate.
    BattingBackstop "batting-backstop" (6.09, 3.6, 1.39) ball_games::batting_backstop;
    /// Home plate with two boxes.
    HomePlate "home-plate" (3.19, 0.04, 1.87) ball_games::home_plate;
    /// A machine that throws baseballs.
    PitchingMachine "pitching-machine" (1.08, 1.7, 1.52) ball_games::pitching_machine;
    /// Rows of benches for watching.
    Grandstand "grandstand" (4.5, 2.44, 3.29) ball_games::grandstand;
    /// A scoreboard for a ball field.
    BallScoreboard "ball-scoreboard" (3.4, 3.85, 0.3) field_sports::ball_scoreboard;
    /// A shelter with a bench for a team.
    TeamShelter "team-shelter" (3.06, 2.16, 1.15) field_sports::team_shelter;
    /// A flag in the hole of a golf green.
    PuttingFlag "putting-flag" (2.56, 2.2, 2.2) field_sports::putting_flag;
    /// A washer for golf balls.
    BallWasher "ball-washer" (0.41, 1.28, 0.292) field_sports::ball_washer;
    /// A target for archery with arrows.
    ArcheryTarget "archery-target" (1.24, 1.67, 1.54) field_sports::archery_target;
    /// Two hurdles on a track.
    TrackHurdle "track-hurdle" (2.56, 1.06, 0.57) field_sports::track_hurdle;
    /// A bar and a mat for the high jump.
    HighJump "high-jump" (4.0, 2.1, 2.15) field_sports::high_jump;
    /// Starting blocks for a runner.
    StartingBlocks "starting-blocks" (0.39, 0.172, 0.9) field_sports::starting_blocks;
    /// A net for volleyball on sand.
    SandNet "sand-net" (7.4, 2.5, 0.2) field_sports::sand_net;
    /// A curved ramp for skating.
    QuarterPipe "quarter-pipe" (3.01, 2.12, 2.48) skate_park::quarter_pipe;
    /// A low rail for tricks.
    GrindRail "grind-rail" (3.0, 0.45, 0.4) skate_park::grind_rail;
    /// A box with ramps for skating.
    SkateBox "skate-box" (4.2, 0.94, 1.76) skate_park::skate_box;
    /// A small ramp for jumping.
    KickerRamp "kicker-ramp" (1.2, 0.46, 1.26) skate_park::kicker_ramp;
    /// Mounds of earth for bicycles.
    BikePumpTrack "bike-pump-track" (6.0, 0.51, 2.12) skate_park::bike_pump_track;
    /// A slide that winds down.
    SpiralSlide "spiral-slide" (2.45, 3.45, 2.13) play_ground::spiral_slide;
    /// A pyramid of ropes to climb.
    RopePyramid "rope-pyramid" (3.49, 3.43, 4.0) play_ground::rope_pyramid;
    /// A roundabout children push round.
    SpinningRoundabout "spinning-roundabout" (2.3, 0.98, 2.3) play_ground::spinning_roundabout;
    /// A dome of bars to climb.
    ClimbingDome "climbing-dome" (3.11, 1.67, 3.27) play_ground::climbing_dome;
    /// A tunnel to crawl through.
    CrawlTunnel "crawl-tunnel" (2.47, 1.02, 1.04) play_ground::crawl_tunnel;
    /// Bars to swing along by the hands.
    MonkeyBars "monkey-bars" (3.09, 2.31, 0.89) play_ground::monkey_bars;
    /// A tire that hangs from a frame.
    HangingTire "hanging-tire" (3.11, 2.69, 1.91) play_ground::hanging_tire;
    /// A panel with games for small children.
    GamePanel "game-panel" (1.57, 1.45, 0.16) play_ground::game_panel;
    /// A digger to sit on in the sand.
    SandDigger "sand-digger" (0.48, 1.01, 1.58) play_ground::sand_digger;
    /// A board with a map of the trails.
    TrailMapBoard "trail-map-board" (2.5, 2.63, 1.34) trail_things::trail_map_board;
    /// A bin that animals cannot open.
    BearProofBin "bear-proof-bin" (0.95, 1.34, 0.95) trail_things::bear_proof_bin;
    /// A small toilet building at a trail.
    TrailToilet "trail-toilet" (2.29, 3.6, 2.53) trail_things::trail_toilet;
    /// An iron grill on a post.
    CampGrill "camp-grill" (0.53, 1.01, 0.545) trail_things::camp_grill;
    /// A rail for tying horses.
    HitchingRail "hitching-rail" (2.9, 1.15, 0.198) trail_things::hitching_rail;
    /// A board that shows the danger of fire.
    FireDangerBoard "fire-danger-board" (1.9, 2.0, 0.155) trail_things::fire_danger_board;
    /// Steps over a fence.
    WoodenStile "wooden-stile" (2.31, 1.2, 1.5) trail_things::wooden_stile;
    /// A pitched tent with packs beside it.
    PackedTentSite "packed-tent-site" (3.11, 1.31, 2.75) trail_things::packed_tent_site;
    /// A log cut to sit on.
    FallenLogSeat "fallen-log-seat" (2.22, 0.546, 0.56) trail_things::fallen_log_seat;
    /// A trough of water for horses.
    WaterTrough "water-trough" (1.88, 0.973, 0.69) stable_things::water_trough;
    /// A rack full of hay.
    HayRack "hay-rack" (1.66, 1.49, 0.758) stable_things::hay_rack;
    /// A saddle on a stand.
    SaddleStand "saddle-stand" (0.761, 1.25, 0.8) stable_things::saddle_stand;
    /// Steps for getting on a horse.
    MountingBlock "mounting-block" (0.6, 0.62, 0.86) stable_things::mounting_block;
    /// A fence for horses to jump.
    ShowJump "show-jump" (4.13, 1.5, 0.791) stable_things::show_jump;
    /// A large round bale of hay.
    RoundHayBale "round-hay-bale" (1.25, 1.54, 1.55) stable_things::round_hay_bale;
    /// The front of a stall for a horse.
    StallFront "stall-front" (3.1, 2.3, 0.338) stable_things::stall_front;
    /// A post with a hose for washing horses.
    HorseWashPost "horse-wash-post" (2.2, 2.42, 1.9) stable_things::horse_wash_post;
    /// A cart with a fork for the stable.
    ManureCart "manure-cart" (0.996, 1.76, 1.34) stable_things::manure_cart;
    /// A windmill that pumps water.
    FarmWindmill "farm-windmill" (2.7, 7.86, 3.18) farm_things::farm_windmill;
    /// An old farm tractor.
    FarmTractor "farm-tractor" (1.79, 1.98, 2.95) farm_things::farm_tractor;
    /// A wagon loaded with bales.
    HayWagon "hay-wagon" (1.73, 2.01, 4.24) farm_things::hay_wagon;
    /// Three old milk churns.
    MilkChurns "milk-churns" (0.917, 0.69, 0.735) farm_things::milk_churns;
    /// A small silo for grain.
    GrainSilo "grain-silo" (2.08, 4.8, 2.15) farm_things::grain_silo;
    /// An old plow.
    OldPlow "old-plow" (0.553, 0.902, 2.16) farm_things::old_plow;
    /// A wide gate for a field.
    FieldGate "field-gate" (3.69, 1.45, 0.207) farm_things::field_gate;
    /// A house for hens with a ramp.
    RaisedHenHouse "raised-hen-house" (1.63, 1.64, 1.89) farm_things::raised_hen_house;
    /// Farm tools leaning on a rack.
    FarmToolRack "farm-tool-rack" (1.7, 1.8, 0.6) farm_things::farm_tool_rack;
    /// A market stall with fruit.
    FruitStand "fruit-stand" (2.7, 2.45, 1.5) farm_market::fruit_stand;
    /// A market stall with vegetables.
    VegetableStand "vegetable-stand" (2.7, 2.45, 1.5) farm_market::vegetable_stand;
    /// A market stall with flowers.
    CutFlowerStall "cut-flower-stall" (2.04, 2.12, 1.06) farm_market::cut_flower_stall;
    /// A table with jars of honey.
    HoneyStand "honey-stand" (1.5, 1.14, 0.708) farm_market::honey_stand;
    /// A table with bread and pastry.
    BreadStand "bread-stand" (1.74, 1.22, 0.758) farm_market::bread_stand;
    /// A pile of pumpkins.
    PumpkinPile "pumpkin-pile" (1.73, 0.82, 1.54) farm_market::pumpkin_pile;
    /// A table with a scale and a till.
    MarketScale "market-scale" (1.1, 1.26, 0.657) farm_market::market_scale;
    /// A white tent for a market.
    MarketCanopy "market-canopy" (3.18, 3.1, 3.17) farm_market::market_canopy;
    /// A table with trays of eggs.
    EggStand "egg-stand" (1.2, 1.18, 0.618) farm_market::egg_stand;
    /// A Christmas tree with lights.
    ChristmasTree "christmas-tree" (2.03, 2.76, 2.03) winter_holidays::christmas_tree;
    /// A pile of wrapped gifts.
    PileOfGifts "pile-of-gifts" (1.09, 0.684, 0.859) winter_holidays::pile_of_gifts;
    /// A snowman with a hat and scarf.
    Snowman "snowman" (1.82, 1.93, 0.84) winter_holidays::snowman;
    /// Two large striped canes of candy.
    CandyCanes "candy-canes" (1.02, 1.32, 0.198) winter_holidays::candy_canes;
    /// A large lamp with nine lights.
    HanukkahLamp "hanukkah-lamp" (1.7, 1.72, 0.6) winter_holidays::hanukkah_lamp;
    /// A red sleigh full of gifts.
    RedSleigh "red-sleigh" (0.92, 1.28, 2.29) winter_holidays::red_sleigh;
    /// A reindeer made of lights.
    WireReindeer "wire-reindeer" (0.639, 1.79, 1.4) winter_holidays::wire_reindeer;
    /// A tall wooden toy soldier.
    ToySoldier "toy-soldier" (0.83, 2.25, 0.5) winter_holidays::toy_soldier;
    /// A pumpkin with a face cut in it.
    CarvedPumpkin "carved-pumpkin" (0.461, 0.515, 0.488) autumn_scares::carved_pumpkin;
    /// A ghost of cloth on a stake.
    ClothGhost "cloth-ghost" (1.24, 1.67, 1.05) autumn_scares::cloth_ghost;
    /// Two gravestones for decoration.
    ToyGravestones "toy-gravestones" (1.46, 0.823, 0.266) autumn_scares::toy_gravestones;
    /// A cauldron that bubbles green.
    BubblingCauldron "bubbling-cauldron" (0.996, 0.734, 1.0) autumn_scares::bubbling_cauldron;
    /// A giant spider of fur.
    GiantSpider "giant-spider" (2.36, 0.993, 1.85) autumn_scares::giant_spider;
    /// Dry corn stalks with pumpkins.
    CornAndPumpkins "corn-and-pumpkins" (1.24, 2.26, 1.27) autumn_scares::corn_and_pumpkins;
    /// An altar with candles and marigolds.
    RemembranceAltar "remembrance-altar" (1.91, 1.98, 1.21) autumn_scares::remembrance_altar;
    /// A crooked sign that says beware.
    HauntedSign "haunted-sign" (1.07, 1.3, 0.119) autumn_scares::haunted_sign;
    /// A castle to jump in.
    BounceCastle "bounce-castle" (3.92, 2.87, 4.25) party_things::bounce_castle;
    /// A large tent for a party.
    PartyMarquee "party-marquee" (5.0, 3.8, 6.0) party_things::party_marquee;
    /// An arch of balloons.
    BalloonArch "balloon-arch" (3.16, 2.38, 0.439) party_things::balloon_arch;
    /// A donkey of paper full of candy.
    PaperPinata "paper-pinata" (0.34, 1.5, 1.07) party_things::paper_pinata;
    /// A table set for a birthday.
    BirthdayTable "birthday-table" (1.8, 1.14, 0.857) party_things::birthday_table;
    /// A booth that takes pictures.
    PhotoBooth "photo-booth" (1.7, 2.31, 0.85) party_things::photo_booth;
    /// Coloured lights between two poles.
    PartyLights "party-lights" (4.34, 2.6, 0.34) party_things::party_lights;
    /// A cart that sells cotton candy.
    SpunSugarCart "spun-sugar-cart" (1.31, 2.16, 0.838) party_things::spun_sugar_cart;
    /// The head of a dancing lion.
    LionDanceHead "lion-dance-head" (1.56, 1.25, 1.78) world_feasts::lion_dance_head;
    /// Red paper lanterns on a line.
    PaperLanternString "paper-lantern-string" (4.2, 2.7, 0.4) world_feasts::paper_lantern_string;
    /// Rockets and a box of fireworks.
    FireworksRack "fireworks-rack" (1.22, 0.84, 0.405) world_feasts::fireworks_rack;
    /// Large painted eggs in grass.
    PaintedEggs "painted-eggs" (1.59, 0.79, 0.982) world_feasts::painted_eggs;
    /// An arch of roses like a heart.
    HeartArch "heart-arch" (2.62, 2.42, 0.5) world_feasts::heart_arch;
    /// Small flags on a line.
    FlagBunting "flag-bunting" (4.36, 2.5, 0.36) world_feasts::flag_bunting;
    /// A small stage with lights.
    PartyStage "party-stage" (4.96, 3.5, 2.82) evening_things::party_stage;
    /// A large smoker for meat.
    BarrelSmoker "barrel-smoker" (2.02, 2.15, 1.09) evening_things::barrel_smoker;
    /// A tub of ice and bottles.
    DrinksTub "drinks-tub" (0.9, 0.498, 0.9) evening_things::drinks_tub;
    /// A tower of champagne glasses.
    GlassTower "glass-tower" (0.9, 1.35, 0.907) evening_things::glass_tower;
    /// A swan cut out of ice.
    IceSwan "ice-swan" (1.1, 1.66, 0.807) evening_things::ice_swan;
    /// A red rope between brass posts.
    VelvetRopeLine "velvet-rope-line" (2.94, 1.05, 0.332) evening_things::velvet_rope_line;
    /// A red carpet with a welcome mat.
    RedCarpet "red-carpet" (1.4, 0.14, 4.05) evening_things::red_carpet;
    /// A mirror ball on a stand of lights.
    DanceLights "dance-lights" (1.54, 2.34, 0.78) evening_things::dance_lights;
    // The seventh library.
    /// A heap of bin bags.
    TrashBagHeap "trash-bag-heap" (1.48, 0.948, 1.01) rubbish::trash_bag_heap;
    /// A burst bin bag.
    BurstTrashBag "burst-trash-bag" (1.05, 0.46, 0.797) rubbish::burst_trash_bag;
    /// A heap of flat cardboard boxes.
    CardboardHeap "cardboard-heap" (1.13, 0.875, 1.05) rubbish::cardboard_heap;
    /// A pressed bale of cardboard.
    CardboardBale "cardboard-bale" (1.46, 1.24, 1.1) rubbish::cardboard_bale;
    /// A wheeled bin that fell over.
    TippedBin "tipped-bin" (0.86, 0.86, 1.58) rubbish::tipped_bin;
    /// Cups and paper on the ground.
    ScatteredLitter "scattered-litter" (1.34, 0.071, 1.07) rubbish::scattered_litter;
    /// Crates of empty bottles.
    EmptyBottles "empty-bottles" (0.845, 0.58, 0.305) rubbish::empty_bottles;
    /// Paper bags of garden waste.
    YardWasteBags "yard-waste-bags" (1.35, 1.02, 0.445) rubbish::yard_waste_bags;
    /// A heap of swept leaves.
    SweptLeaves "swept-leaves" (1.43, 0.349, 1.38) rubbish::swept_leaves;
    /// A bin for old cooking oil.
    GreaseBin "grease-bin" (1.14, 1.08, 1.04) back_of_shop::grease_bin;
    /// Stacks of milk crates.
    MilkCrateStack "milk-crate-stack" (1.12, 1.12, 0.35) back_of_shop::milk_crate_stack;
    /// A tall stack of bread trays.
    BreadTrayStack "bread-tray-stack" (0.72, 1.52, 0.6) back_of_shop::bread_tray_stack;
    /// A cage on wheels with goods.
    RollCage "roll-cage" (0.8, 1.71, 0.7) back_of_shop::roll_cage;
    /// A stack of beer kegs.
    KegStack "keg-stack" (1.32, 1.18, 0.427) back_of_shop::keg_stack;
    /// A cage of gas bottles.
    BottledGasCage "bottled-gas-cage" (1.5, 1.77, 0.78) back_of_shop::bottled_gas_cage;
    /// A mop in a bucket on wheels.
    MopBucket "mop-bucket" (0.48, 1.35, 0.48) back_of_shop::mop_bucket;
    /// Electric meters on a wall.
    ElectricMeters "electric-meters" (1.5, 2.3, 0.284) back_of_shop::electric_meters;
    /// Kitchen vents with pipes.
    WallVents "wall-vents" (1.52, 2.18, 0.525) back_of_shop::wall_vents;
    /// An old sofa with a note.
    CurbSofa "curb-sofa" (1.92, 0.8, 0.906) at_the_curb::curb_sofa;
    /// A mattress against a wall.
    OldMattress "old-mattress" (1.9, 1.34, 0.398) at_the_curb::old_mattress;
    /// An old heavy television.
    OldTelevision "old-television" (0.84, 1.09, 0.55) at_the_curb::old_television;
    /// An old fridge without its door.
    OldFridge "old-fridge" (1.02, 1.6, 0.693) at_the_curb::old_fridge;
    /// A box of things to take.
    FreeStuffBox "free-stuff-box" (0.605, 0.68, 0.75) at_the_curb::free_stuff_box;
    /// A chair with a broken leg.
    BrokenChair "broken-chair" (0.927, 1.01, 0.569) at_the_curb::broken_chair;
    /// A rolled old carpet.
    RolledCarpet "rolled-carpet" (2.22, 0.361, 0.471) at_the_curb::rolled_carpet;
    /// Boxes for moving house.
    MovingBoxes "moving-boxes" (1.33, 1.09, 0.583) at_the_curb::moving_boxes;
    /// An old toilet left outside.
    OldToilet "old-toilet" (0.47, 0.78, 0.6) at_the_curb::old_toilet;
    /// A place to leave shopping carts.
    CartReturn "cart-return" (1.96, 2.55, 3.86) car_lots::cart_return;
    /// A row of shopping carts.
    RowOfCarts "row-of-carts" (0.56, 1.04, 1.39) car_lots::row_of_carts;
    /// A booth where one pays to park.
    LotPayBooth "lot-pay-booth" (2.22, 2.35, 1.68) car_lots::lot_pay_booth;
    /// A tall lamp of a car park.
    LotLamp "lot-lamp" (2.66, 7.37, 2.66) car_lots::lot_lamp;
    /// A large sign of a car park.
    LotEntranceSign "lot-entrance-sign" (1.2, 3.9, 0.5) car_lots::lot_entrance_sign;
    /// A rail for parking motorbikes.
    MotorbikeStand "motorbike-stand" (3.0, 1.1, 0.7) car_lots::motorbike_stand;
    /// A planted island of a car park.
    ParkingIsland "parking-island" (1.42, 0.823, 3.2) car_lots::parking_island;
    /// A post that gives parking tickets.
    TicketBarrierPost "ticket-barrier-post" (0.7, 1.35, 1.0) car_lots::ticket_barrier_post;
    /// A yellow rail that stops cars.
    BumperRail "bumper-rail" (2.06, 0.785, 0.26) car_lots::bumper_rail;
    /// A tall sign with fuel prices.
    FuelPriceSign "fuel-price-sign" (1.9, 5.25, 0.7) filling_station::fuel_price_sign;
    /// A machine for air and water.
    AirAndWaterPost "air-and-water-post" (0.833, 1.54, 0.701) filling_station::air_and_water_post;
    /// A bucket and wipers for car windows.
    WindowWashStand "window-wash-stand" (0.48, 1.39, 0.34) filling_station::window_wash_stand;
    /// A large box that sells ice.
    IceBoxOutside "ice-box-outside" (1.74, 2.17, 0.83) filling_station::ice_box_outside;
    /// A vacuum cleaner for cars.
    CarVacuum "car-vacuum" (1.13, 2.13, 0.84) filling_station::car_vacuum;
    /// Brushes of a car wash.
    CarWashArch "car-wash-arch" (3.9, 3.2, 1.5) filling_station::car_wash_arch;
    /// A stand with motor oil.
    OilCanShelf "oil-can-shelf" (1.04, 1.72, 0.463) filling_station::oil_can_shelf;
    /// Bundles of firewood for sale.
    FirewoodStand "firewood-stand" (1.29, 1.51, 0.54) filling_station::firewood_stand;
    /// A car under a cover.
    CoveredCar "covered-car" (1.88, 1.45, 4.45) driveway::covered_car;
    /// A motorbike under a cover.
    CoveredMotorbike "covered-motorbike" (0.924, 1.13, 2.16) driveway::covered_motorbike;
    /// An old car up on stands.
    CarOnStands "car-on-stands" (2.52, 1.44, 4.36) driveway::car_on_stands;
    /// A roof box for a car.
    RoofBoxAndRacks "roof-box-and-racks" (1.1, 0.65, 1.9) driveway::roof_box_and_racks;
    /// A pedal car for children.
    PedalGoKart "pedal-go-kart" (0.766, 0.636, 1.29) driveway::pedal_go_kart;
    /// A container for moving house.
    MovingContainer "moving-container" (2.37, 2.37, 3.71) driveway::moving_container;
    /// A caravan.
    Caravan "caravan" (2.49, 2.53, 5.19) driveway::caravan;
    /// A small rounded camper.
    TeardropCamper "teardrop-camper" (1.84, 1.62, 3.52) driveway::teardrop_camper;
    /// A speedboat on a trailer.
    BoatOnTrailer "boat-on-trailer" (2.3, 1.8, 5.9) driveway::boat_on_trailer;
    /// An open trailer with a mower.
    UtilityTrailer "utility-trailer" (2.08, 1.54, 3.98) driveway::utility_trailer;
    /// A yellow phone by the freeway.
    FreewayCallBox "freeway-call-box" (0.5, 2.95, 0.37) freeway_side::freeway_call_box;
    /// Barrels that soften a crash.
    CrashBarrels "crash-barrels" (1.9, 1.01, 3.96) freeway_side::crash_barrels;
    /// A board with messages for drivers.
    MessageBoard "message-board" (2.6, 3.35, 2.0) freeway_side::message_board;
    /// The end of a guard rail.
    GuardRailEnd "guard-rail-end" (3.58, 0.92, 0.5) freeway_side::guard_rail_end;
    /// Posts with reflectors.
    ReflectorPosts "reflector-posts" (3.16, 1.05, 0.16) freeway_side::reflector_posts;
    /// A post with a mile number.
    MilePost "mile-post" (0.2, 1.85, 0.053) freeway_side::mile_post;
    /// Strips of a burst tyre.
    ShreddedTyre "shredded-tyre" (1.88, 0.136, 1.21) freeway_side::shredded_tyre;
    /// A freeway exit sign.
    ExitGoreSign "exit-gore-sign" (1.64, 2.4, 0.113) freeway_side::exit_gore_sign;
    /// A storm drain at the curb.
    DrainGrilleAndCurb "drain-grille-and-curb" (1.9, 0.212, 1.0) freeway_side::drain_grille_and_curb;
    /// A film camera on a tripod.
    FilmCamera "film-camera" (0.906, 1.77, 1.14) camera_things::film_camera;
    /// A camera cart on rails.
    CameraDolly "camera-dolly" (0.95, 1.38, 3.0) camera_things::camera_dolly;
    /// A crane with a film camera.
    CameraCrane "camera-crane" (1.19, 2.59, 5.42) camera_things::camera_crane;
    /// A strong light on a stand.
    FilmLight "film-light" (1.0, 2.43, 0.854) camera_things::film_light;
    /// A large soft light.
    SoftLight "soft-light" (1.74, 2.88, 0.928) camera_things::soft_light;
    /// A white board that throws back light.
    BounceBoard "bounce-board" (2.12, 1.97, 0.631) camera_things::bounce_board;
    /// A cart for recording sound.
    SoundCart "sound-cart" (0.7, 2.24, 0.68) camera_things::sound_cart;
    /// A tent with screens for the director.
    MonitorTent "monitor-tent" (3.44, 2.62, 3.44) camera_things::monitor_tent;
    /// A large generator for a film set.
    FilmGenerator "film-generator" (1.86, 2.0, 4.15) camera_things::film_generator;
    /// A folding director's chair.
    DirectorsChair "directors-chair" (0.59, 1.26, 0.52) film_sets::directors_chair;
    /// A clapperboard on a case.
    Clapperboard "clapperboard" (0.6, 0.827, 0.427) film_sets::clapperboard;
    /// A mirror with bulbs for make-up.
    MakeupStation "makeup-station" (1.1, 1.74, 0.99) film_sets::makeup_station;
    /// A rail of costumes.
    CostumeRail "costume-rail" (2.03, 1.88, 0.68) film_sets::costume_rail;
    /// A table of food for a film crew.
    CrewFoodTable "crew-food-table" (2.2, 1.17, 0.807) film_sets::crew_food_table;
    /// A trailer with a star on its door.
    StarTrailer "star-trailer" (2.96, 3.12, 5.7) film_sets::star_trailer;
    /// A large fan that makes wind.
    WindMachine "wind-machine" (1.29, 1.68, 0.84) film_sets::wind_machine;
    /// The front of a house with nothing behind.
    FalseFront "false-front" (3.4, 3.18, 1.49) film_sets::false_front;
    /// A frame of lights for a stage.
    StageTruss "stage-truss" (5.1, 3.55, 0.7) stage_things::stage_truss;
    /// A lectern with many microphones.
    PressMicrophones "press-microphones" (0.779, 1.41, 0.55) stage_things::press_microphones;
    /// Buckets to drum on in the street.
    BucketDrums "bucket-drums" (1.71, 0.4, 1.32) stage_things::bucket_drums;
    /// A drum with cymbals and a horn.
    OneManBand "one-man-band" (0.818, 1.34, 0.451) stage_things::one_man_band;
    /// A picture in chalk on the ground.
    ChalkDrawing "chalk-drawing" (2.2, 0.1, 1.85) stage_things::chalk_drawing;
    /// A backdrop for photographs.
    PhotoLightAndBackdrop "photo-light-and-backdrop" (2.63, 2.34, 1.71) stage_things::photo_light_and_backdrop;
    /// A table with a top hat and cards.
    MagiciansTable "magicians-table" (0.8, 1.23, 0.505) stage_things::magicians_table;
    /// A screen for films outdoors.
    OutdoorFilmScreen "outdoor-film-screen" (5.6, 3.8, 1.83) stage_things::outdoor_film_screen;
    /// A row of folding chairs.
    RowOfFoldingChairs "row-of-folding-chairs" (2.5, 0.893, 0.46) stage_things::row_of_folding_chairs;
    /// A large scanner one is slid into.
    BodyScanner "body-scanner" (2.16, 2.23, 3.55) clinic_rooms::body_scanner;
    /// A curved arm that looks through a body.
    XRayArm "x-ray-arm" (0.806, 1.92, 1.5) clinic_rooms::x_ray_arm;
    /// A table for operations.
    OperatingTable "operating-table" (1.54, 1.47, 1.9) clinic_rooms::operating_table;
    /// A round lamp over an operation.
    OperatingLamp "operating-lamp" (0.76, 2.31, 1.57) clinic_rooms::operating_lamp;
    /// A glass bed for a very small baby.
    Incubator "incubator" (1.0, 1.75, 0.6) clinic_rooms::incubator;
    /// A curtain round a hospital bed.
    BedCurtain "bed-curtain" (2.26, 2.12, 1.26) clinic_rooms::bed_curtain;
    /// A screen that shows a heart beat.
    HeartMonitor "heart-monitor" (0.663, 1.52, 0.602) clinic_rooms::heart_monitor;
    /// A machine that shows babies on a screen.
    UltrasoundMachine "ultrasound-machine" (0.746, 1.48, 0.699) clinic_rooms::ultrasound_machine;
    /// Oxygen bottles on a cart.
    OxygenBottles "oxygen-bottles" (0.576, 1.21, 0.42) clinic_rooms::oxygen_bottles;
    /// A round door to a bank's vault.
    VaultDoor "vault-door" (2.72, 2.6, 0.68) bank_and_desk::vault_door;
    /// A bank counter behind glass.
    TellerWindow "teller-window" (1.6, 2.27, 0.7) bank_and_desk::teller_window;
    /// A wall of small locked boxes.
    DepositBoxes "deposit-boxes" (1.6, 2.1, 0.519) bank_and_desk::deposit_boxes;
    /// A machine that counts coins.
    CoinCounter "coin-counter" (0.6, 1.43, 0.58) bank_and_desk::coin_counter;
    /// A cart with sacks of money.
    MoneyCart "money-cart" (0.6, 0.954, 0.9) bank_and_desk::money_cart;
    /// A large desk with a leather top.
    BossDesk "boss-desk" (2.0, 1.27, 1.0) bank_and_desk::boss_desk;
    /// Shelves of ring binders.
    FileShelves "file-shelves" (1.0, 2.0, 0.35) bank_and_desk::file_shelves;
    /// Small open boxes for letters.
    Pigeonholes "pigeonholes" (1.43, 1.8, 0.34) bank_and_desk::pigeonholes;
    /// A cart with clean towels and sheets.
    HousekeepingCart "housekeeping-cart" (1.75, 1.5, 0.594) hotel_rooms::housekeeping_cart;
    /// A long table with breakfast for all.
    BreakfastBuffet "breakfast-buffet" (2.4, 1.5, 0.807) hotel_rooms::breakfast_buffet;
    /// A rack of leaflets for visitors.
    BrochureRack "brochure-rack" (0.91, 1.8, 0.36) hotel_rooms::brochure_rack;
    /// A spare bed folded up on wheels.
    FoldingBed "folding-bed" (0.91, 1.36, 0.52) hotel_rooms::folding_bed;
    /// A folding rack for a suitcase.
    LuggageRack "luggage-rack" (0.66, 0.764, 0.462) hotel_rooms::luggage_rack;
    /// A small fridge with drinks in a hotel room.
    Minibar "minibar" (0.64, 1.02, 1.03) hotel_rooms::minibar;
    /// A meal brought to a hotel room.
    RoomServiceTable "room-service-table" (0.9, 1.1, 0.707) hotel_rooms::room_service_table;
    /// Drawers of cards that name every book.
    CardCatalogue "card-catalogue" (1.22, 1.34, 0.71) library_rooms::card_catalogue;
    /// A screen for reading old newspapers on film.
    FilmReader "film-reader" (0.9, 1.32, 0.7) library_rooms::film_reader;
    /// Low boxes of picture books for children.
    BookBins "book-bins" (1.25, 0.666, 0.611) library_rooms::book_bins;
    /// A box to give books back.
    BookReturn "book-return" (0.8, 1.24, 0.81) library_rooms::book_return;
    /// A large atlas open on a stand.
    AtlasStand "atlas-stand" (0.86, 1.19, 0.541) library_rooms::atlas_stand;
    /// A desk with walls to read in peace.
    StudyBooth "study-booth" (1.04, 1.35, 0.75) library_rooms::study_booth;
    /// Wooden steps to reach the top shelf.
    LibrarySteps "library-steps" (0.596, 1.77, 0.9) library_rooms::library_steps;
    /// A bench with flasks and a burner.
    ScienceBench "science-bench" (1.9, 1.27, 0.8) class_rooms::science_bench;
    /// A table with paint pots and wet pictures.
    ArtTable "art-table" (1.4, 0.841, 0.9) class_rooms::art_table;
    /// Hooks and boxes for children's coats.
    CoatCubbies "coat-cubbies" (1.8, 1.48, 0.38) class_rooms::coat_cubbies;
    /// A long table with round seats.
    LunchTable "lunch-table" (2.42, 0.82, 1.6) class_rooms::lunch_table;
    /// A box to jump over in a school gym.
    VaultingBox "vaulting-box" (1.5, 1.11, 0.69) class_rooms::vaulting_box;
    /// The planets turning round the sun.
    PlanetModel "planet-model" (1.0, 0.86, 1.11) class_rooms::planet_model;
    /// An oven for clay pots.
    PotteryKiln "pottery-kiln" (0.768, 1.01, 0.864) class_rooms::pottery_kiln;
    /// Coloured beads on wires for counting.
    CountingFrame "counting-frame" (0.85, 1.1, 0.4) class_rooms::counting_frame;
    /// A mat with roads for toy cars.
    StoryMat "story-mat" (2.0, 0.085, 1.4) class_rooms::story_mat;
    /// A raised place to preach from.
    Pulpit "pulpit" (1.14, 1.84, 1.9) church_rooms::pulpit;
    /// A wooden room with three curtains.
    Confessional "confessional" (2.3, 2.7, 1.0) church_rooms::confessional;
    /// A stable with a child in a crib.
    NativityScene "nativity-scene" (1.8, 1.71, 0.824) church_rooms::nativity_scene;
    /// Steps for a choir to stand on.
    ChoirSteps "choir-steps" (2.4, 1.57, 1.35) church_rooms::choir_steps;
    /// A small desk to kneel at.
    PrayerDesk "prayer-desk" (0.66, 0.926, 0.604) church_rooms::prayer_desk;
    /// A window of coloured glass on a stand.
    ColouredWindow "coloured-window" (1.1, 2.08, 0.4) church_rooms::coloured_window;
    /// Coloured plates that hang in balance.
    HangingMobile "hanging-mobile" (2.07, 2.53, 0.9) museum_rooms::hanging_mobile;
    /// A large canvas with splashes of paint.
    LargeAbstractCanvas "large-abstract-canvas" (2.24, 2.01, 0.5) museum_rooms::large_abstract_canvas;
    /// An old black vase with red figures.
    GreekVase "greek-vase" (0.42, 1.72, 0.42) museum_rooms::greek_vase;
    /// A crown under glass.
    CrownCase "crown-case" (0.6, 1.56, 0.6) museum_rooms::crown_case;
    /// An early aeroplane with two wings.
    OldBiplane "old-biplane" (6.8, 2.41, 5.37) museum_rooms::old_biplane;
    /// A hairy mammoth with long tusks.
    Mammoth "mammoth" (1.55, 3.1, 4.33) museum_rooms::mammoth;
    /// A large spiral shell turned to stone.
    GiantAmmonite "giant-ammonite" (1.19, 1.71, 0.505) museum_rooms::giant_ammonite;
    /// A small town under glass.
    ModelTown "model-town" (1.8, 1.32, 1.2) museum_rooms::model_town;
    /// One of the first motor cars.
    FirstMotorCar "first-motor-car" (1.64, 1.99, 3.13) museum_rooms::first_motor_car;
    /// Two heavy ropes to shake.
    BattleRopes "battle-ropes" (0.961, 0.287, 3.6) training_rooms::battle_ropes;
    /// Three boxes to jump onto.
    JumpingBoxes "jumping-boxes" (1.78, 0.762, 0.606) training_rooms::jumping_boxes;
    /// A ring for boxers with its ropes.
    BoxingRing "boxing-ring" (5.0, 1.95, 5.9) training_rooms::boxing_ring;
    /// A hot wooden room with a stove.
    SaunaCabin "sauna-cabin" (2.06, 2.1, 1.68) training_rooms::sauna_cabin;
    /// A frame with weights on cables.
    CableMachine "cable-machine" (2.78, 2.3, 0.836) training_rooms::cable_machine;
    /// Heavy balls on a rack.
    MedicineBalls "medicine-balls" (1.05, 1.35, 0.55) training_rooms::medicine_balls;
    /// A sled with weights to push.
    PushSled "push-sled" (0.68, 1.0, 1.1) training_rooms::push_sled;
    /// A wooden tub of ice and water.
    IceBath "ice-bath" (1.38, 0.8, 1.86) training_rooms::ice_bath;
    /// A table for painting nails.
    NailTable "nail-table" (1.1, 1.21, 0.48) beauty_rooms::nail_table;
    /// A soft table with a hole for the face.
    MassageTable "massage-table" (0.74, 0.86, 2.19) beauty_rooms::massage_table;
    /// A wall of nail polish in every colour.
    PolishRack "polish-rack" (1.0, 1.7, 0.3) beauty_rooms::polish_rack;
    /// Wigs on four heads.
    WigHeads "wig-heads" (1.5, 1.21, 0.4) beauty_rooms::wig_heads;
    /// A chair with a basin to wash hair.
    HairWashChair "hair-wash-chair" (0.73, 1.11, 1.72) beauty_rooms::hair_wash_chair;
    /// A cabinet of hot towels.
    TowelWarmer "towel-warmer" (0.53, 1.17, 0.86) beauty_rooms::towel_warmer;
    /// A soft chair with a bath for the feet.
    FootBathChair "foot-bath-chair" (0.88, 1.34, 1.79) beauty_rooms::foot_bath_chair;
    /// Bottles of air for firefighters.
    AirBottleRack "air-bottle-rack" (1.25, 1.69, 0.62) crew_rooms::air_bottle_rack;
    /// A pole to slide down to the engines.
    FirePole "fire-pole" (1.29, 3.04, 1.29) crew_rooms::fire_pole;
    /// A bed with a locker for a firefighter.
    CrewBunk "crew-bunk" (1.57, 1.94, 2.08) crew_rooms::crew_bunk;
    /// Cutters and spreaders for wrecked cars.
    RescueTools "rescue-tools" (1.5, 1.15, 0.7) crew_rooms::rescue_tools;
    /// Wet hoses hung over a rack.
    HoseDryingRack "hose-drying-rack" (1.68, 1.99, 1.1) crew_rooms::hose_drying_rack;
    /// Boots and trousers ready to jump into.
    ReadyBoots "ready-boots" (0.51, 0.567, 0.597) crew_rooms::ready_boots;
    /// Two soft benches with a table between them.
    DinerBooth "diner-booth" (2.1, 1.1, 1.22) eating_places::diner_booth;
    /// A counter with round stools before it.
    DinerCounter "diner-counter" (2.72, 1.16, 1.21) eating_places::diner_counter;
    /// A counter where small plates go past.
    SushiBelt "sushi-belt" (2.7, 1.1, 1.08) eating_places::sushi_belt;
    /// A cold counter of salads to help oneself.
    SaladBar "salad-bar" (2.3, 1.41, 1.11) eating_places::salad_bar;
    /// A machine that pours fizzy drinks.
    DrinksFountain "drinks-fountain" (1.26, 1.65, 0.7) eating_places::drinks_fountain;
    /// A bin with trays stacked on top.
    TrayStand "tray-stand" (0.74, 1.34, 0.64) eating_places::tray_stand;
    /// A stand of sauces, straws and napkins.
    SauceStand "sauce-stand" (1.06, 1.23, 0.56) eating_places::sauce_stand;
    /// A round table laid for a feast.
    BanquetTable "banquet-table" (1.92, 1.2, 1.92) eating_places::banquet_table;
    /// A table with a grill set in the middle.
    GrillTable "grill-table" (1.3, 1.49, 0.9) eating_places::grill_table;
    /// A deep fryer with two baskets.
    DeepFryer "deep-fryer" (0.8, 1.2, 0.98) kitchens_for_many::deep_fryer;
    /// A large cooker with six flames.
    LargeCooker "large-cooker" (1.2, 1.61, 0.871) kitchens_for_many::large_cooker;
    /// A shelf where dishes wait under warm lamps.
    HeatLampPass "heat-lamp-pass" (1.7, 1.61, 0.5) kitchens_for_many::heat_lamp_pass;
    /// Pots and pans hung from a frame.
    HangingPots "hanging-pots" (1.45, 2.02, 0.67) kitchens_for_many::hanging_pots;
    /// A tall mixer for dough.
    DoughMixer "dough-mixer" (0.61, 1.52, 0.926) kitchens_for_many::dough_mixer;
    /// A steel table for chopping.
    PreparingTable "preparing-table" (1.7, 1.04, 0.75) kitchens_for_many::preparing_table;
    /// Three sinks in a row for dishes.
    ThreeSinks "three-sinks" (2.44, 1.64, 0.665) kitchens_for_many::three_sinks;
    /// Meat that turns beside the fire.
    MeatSpit "meat-spit" (0.8, 1.94, 0.75) kitchens_for_many::meat_spit;
    /// A tall oven with trays of bread.
    BreadOven "bread-oven" (1.0, 2.05, 0.963) kitchens_for_many::bread_oven;
    /// A wall of sports shoes.
    TrainersWall "trainers-wall" (1.8, 2.2, 0.355) shop_walls::trainers_wall;
    /// Shelves of handbags with lights.
    HandbagShelves "handbag-shelves" (1.62, 2.14, 0.36) shop_walls::handbag_shelves;
    /// A table of telephones to try.
    PhoneDisplay "phone-display" (1.9, 1.11, 0.9) shop_walls::phone_display;
    /// A wall of television sets that are on.
    TelevisionWall "television-wall" (2.5, 2.3, 0.29) shop_walls::television_wall;
    /// Bins of nuts and grains sold by weight.
    LooseGoodsBins "loose-goods-bins" (1.64, 1.85, 0.435) shop_walls::loose_goods_bins;
    /// Rolls of wallpaper and samples.
    WallpaperRolls "wallpaper-rolls" (1.45, 2.04, 0.36) shop_walls::wallpaper_rolls;
    /// Every colour of paint on small cards.
    ColourCards "colour-cards" (1.7, 2.0, 0.3) shop_walls::colour_cards;
    /// A wall hung with guitars.
    GuitarWall "guitar-wall" (2.0, 2.2, 0.3) shop_walls::guitar_wall;
    /// Cards for birthdays and weddings.
    GreetingCards "greeting-cards" (1.2, 1.95, 0.34) shop_walls::greeting_cards;
    /// A counter with shelves of medicine.
    PharmacyCounter "pharmacy-counter" (2.06, 2.48, 1.16) special_shops::pharmacy_counter;
    /// A cold counter of meat.
    ButchersCounter "butchers-counter" (1.94, 2.0, 0.811) special_shops::butchers_counter;
    /// A machine for cutting keys and a wall of blanks.
    KeyCutter "key-cutter" (1.04, 1.84, 0.54) special_shops::key_cutter;
    /// A row of washing machines with slots for coins.
    WasherWall "washer-wall" (2.7, 1.98, 0.774) special_shops::washer_wall;
    /// Clean clothes in bags on a long rail.
    CleanedClothesRail "cleaned-clothes-rail" (2.28, 2.0, 0.7) special_shops::cleaned_clothes_rail;
    /// A wedding dress on a stand.
    WeddingDress "wedding-dress" (1.24, 1.52, 1.77) special_shops::wedding_dress;
    /// A small room to try clothes on.
    TryOnRoom "try-on-room" (1.15, 2.13, 1.15) special_shops::try_on_room;
    /// Bicycles hung on a wall.
    BicycleWall "bicycle-wall" (2.0, 2.39, 0.365) special_shops::bicycle_wall;
    /// Two posts that beep at thieves.
    DoorAlarmPosts "door-alarm-posts" (1.2, 1.52, 0.5) special_shops::door_alarm_posts;
    /// A bed that is a sofa by day.
    DayBed "day-bed" (2.02, 0.89, 1.03) home_rooms::day_bed;
    /// A bed that folds down out of a cupboard.
    WallBed "wall-bed" (1.76, 2.2, 2.25) home_rooms::wall_bed;
    /// A cabinet of bottles and glasses.
    DrinksCabinet "drinks-cabinet" (1.0, 1.54, 0.472) home_rooms::drinks_cabinet;
    /// A chest with blankets in it.
    BlanketBox "blanket-box" (1.14, 0.973, 0.548) home_rooms::blanket_box;
    /// Shelves that lean like a ladder.
    LadderShelf "ladder-shelf" (0.74, 1.91, 0.576) home_rooms::ladder_shelf;
    /// Shelves made of cubes.
    CubeShelves "cube-shelves" (1.5, 1.5, 0.38) home_rooms::cube_shelves;
    /// A long seat to lie back on.
    ChaiseLongue "chaise-longue" (0.66, 0.941, 1.76) home_rooms::chaise_longue;
    /// A round chair hung from a stand.
    HangingChair "hanging-chair" (1.0, 2.05, 1.08) home_rooms::hanging_chair;
    /// A small bath on a stand.
    BabyBath "baby-bath" (0.86, 0.963, 0.5) for_small_ones::baby_bath;
    /// A soft seat a baby can bounce in.
    BabyBouncer "baby-bouncer" (0.464, 0.61, 0.692) for_small_ones::baby_bouncer;
    /// A mat with toys over it for a baby.
    BabyPlayArch "baby-play-arch" (1.0, 0.592, 1.0) for_small_ones::baby_play_arch;
    /// A low table with a wooden railway.
    TrainTable "train-table" (1.3, 0.595, 0.9) for_small_ones::train_table;
    /// A small stage for puppets.
    PuppetTheatre "puppet-theatre" (1.03, 1.72, 0.56) for_small_ones::puppet_theatre;
    /// A soft ring filled with balls.
    BallPit "ball-pit" (1.43, 0.365, 1.22) for_small_ones::ball_pit;
    /// Two bowls for a dog on a mat.
    PetBowls "pet-bowls" (0.62, 0.082, 0.36) for_small_ones::pet_bowls;
    /// A cage with a wheel for a hamster.
    HamsterCage "hamster-cage" (0.6, 0.487, 0.36) for_small_ones::hamster_cage;
    /// A covered box for a cat.
    CatLitterBox "cat-litter-box" (0.61, 0.501, 0.724) for_small_ones::cat_litter_box;
    /// A wire crate with a cushion for a dog.
    DogCrate "dog-crate" (0.7, 0.726, 1.02) for_small_ones::dog_crate;
    /// Shelves of boxes with labels.
    StorageBoxes "storage-boxes" (1.6, 2.2, 0.5) utility_rooms::storage_boxes;
    /// A deep sink with a washboard.
    LaundrySink "laundry-sink" (0.66, 1.13, 0.6) utility_rooms::laundry_sink;
    /// Washing that dries on a rack.
    ClothesAirer "clothes-airer" (1.02, 1.02, 0.719) utility_rooms::clothes_airer;
    /// A bicycle hung by its front wheel.
    BicycleHook "bicycle-hook" (0.5, 2.25, 0.88) utility_rooms::bicycle_hook;
    /// Balls, bats and a board in a rack.
    SportsRack "sports-rack" (1.14, 1.9, 0.44) utility_rooms::sports_rack;
    /// Tools hung in a row on a wall.
    WallOfGardenTools "wall-of-garden-tools" (1.6, 2.0, 0.16) utility_rooms::wall_of_garden_tools;
    /// A tank and a pump for clean water.
    WaterSoftener "water-softener" (1.05, 1.41, 0.495) utility_rooms::water_softener;
    /// A bench with shoes under it.
    ShoeBench "shoe-bench" (1.0, 0.52, 0.36) utility_rooms::shoe_bench;
    /// A game with a steel ball and flippers.
    PinballMachine "pinball-machine" (0.7, 1.8, 1.38) game_rooms::pinball_machine;
    /// A long table to slide pucks on.
    ShuffleboardTable "shuffleboard-table" (2.81, 0.92, 0.57) game_rooms::shuffleboard_table;
    /// A table for cards with chips on it.
    PokerTable "poker-table" (1.48, 0.856, 1.48) game_rooms::poker_table;
    /// Three soft seats for films at home.
    CinemaSeats "cinema-seats" (2.54, 1.09, 1.38) game_rooms::cinema_seats;
    /// A race track for small electric cars.
    SlotCarTrack "slot-car-track" (1.8, 0.26, 1.1) game_rooms::slot_car_track;
    /// A model railway with hills and houses.
    ModelRailway "model-railway" (1.9, 1.07, 1.1) game_rooms::model_railway;
    /// A puzzle half finished on a table.
    JigsawTable "jigsaw-table" (1.2, 0.8, 0.85) game_rooms::jigsaw_table;
    /// A seat with a wheel for racing games.
    RacingSeat "racing-seat" (1.0, 1.18, 1.63) game_rooms::racing_seat;
    /// A basket with chains to throw discs at.
    DiscBasket "disc-basket" (0.704, 1.63, 0.704) park_games::disc_basket;
    /// A lane of sand with balls to roll.
    BocceLane "bocce-lane" (2.6, 0.16, 5.2) park_games::bocce_lane;
    /// A pit with a stake to throw horseshoes at.
    HorseshoeStakes "horseshoe-stakes" (1.3, 0.6, 1.38) park_games::horseshoe_stakes;
    /// Hoops, mallets and balls for croquet.
    CroquetSet "croquet-set" (1.65, 0.6, 1.34) park_games::croquet_set;
    /// A net with rackets for badminton.
    BadmintonNet "badminton-net" (5.04, 1.56, 1.45) park_games::badminton_net;
    /// A tower of large wooden blocks.
    GiantTumblingTower "giant-tumbling-tower" (1.25, 1.26, 0.698) park_games::giant_tumbling_tower;
    /// A tall game of four in a row.
    FourInARow "four-in-a-row" (1.34, 1.3, 0.6) park_games::four_in_a_row;
    /// A ball on a rope round a pole.
    TetherballPole "tetherball-pole" (0.798, 2.95, 0.7) park_games::tetherball_pole;
    /// Two balls on a string to throw at a ladder.
    LadderToss "ladder-toss" (0.696, 1.09, 0.903) park_games::ladder_toss;
    /// A bar for dogs to jump over.
    DogHurdle "dog-hurdle" (2.35, 1.0, 0.5) dog_park::dog_hurdle;
    /// A long tunnel for dogs to run through.
    DogTunnel "dog-tunnel" (1.06, 0.635, 3.45) dog_park::dog_tunnel;
    /// Two ramps leaning together for dogs.
    DogAFrame "dog-a-frame" (0.92, 1.56, 2.9) dog_park::dog_a_frame;
    /// A row of poles for dogs to weave through.
    DogWeavePoles "dog-weave-poles" (0.4, 1.02, 3.4) dog_park::dog_weave_poles;
    /// A tyre in a frame for dogs to leap through.
    DogTyreJump "dog-tyre-jump" (1.54, 1.57, 0.7) dog_park::dog_tyre_jump;
    /// A raised plank for dogs to walk along.
    DogWalkPlank "dog-walk-plank" (0.646, 0.955, 4.41) dog_park::dog_walk_plank;
    /// A plank that tips under a dog.
    DogSeesaw "dog-seesaw" (0.549, 1.05, 3.37) dog_park::dog_seesaw;
    /// A tap with a bowl at the height of a dog.
    DogDrinkingPost "dog-drinking-post" (1.0, 1.17, 1.0) dog_park::dog_drinking_post;
    /// A roof on posts over a picnic table.
    PicnicShelter "picnic-shelter" (5.1, 3.48, 4.1) park_houses::picnic_shelter;
    /// A small house with toilets in a park.
    ParkToilets "park-toilets" (4.8, 2.92, 3.4) park_houses::park_toilets;
    /// A wooden hut where a ranger sits.
    RangerBooth "ranger-booth" (3.7, 3.3, 3.7) park_houses::ranger_booth;
    /// A blanket with food laid on the grass.
    PicnicBlanket "picnic-blanket" (1.8, 0.498, 1.5) park_houses::picnic_blanket;
    /// A grill built of stones.
    StoneGrill "stone-grill" (1.33, 0.643, 0.923) park_houses::stone_grill;
    /// A bin for hot coals.
    HotCoalBin "hot-coal-bin" (0.9, 0.8, 0.9) park_houses::hot_coal_bin;
    /// A steel box that keeps food from animals.
    FoodStorageLocker "food-storage-locker" (1.36, 1.08, 0.78) park_houses::food_storage_locker;
    /// A wooden screen with slots to watch birds from.
    BirdBlind "bird-blind" (3.2, 2.35, 1.01) park_houses::bird_blind;
    /// Dry palm leaves blown down.
    FallenPalmFronds "fallen-palm-fronds" (1.93, 0.189, 1.77) wild_ground::fallen_palm_fronds;
    /// Strips of bark under a eucalyptus.
    EucalyptusBark "eucalyptus-bark" (1.55, 0.133, 1.59) wild_ground::eucalyptus_bark;
    /// A hollow log an animal might live in.
    HollowLog "hollow-log" (2.1, 0.998, 1.1) wild_ground::hollow_log;
    /// A dead tree with holes and bare branches.
    DeadTree "dead-tree" (2.38, 4.77, 1.15) wild_ground::dead_tree;
    /// A tree blown over with its roots in the air.
    UprootedTree "uprooted-tree" (6.01, 2.14, 2.42) wild_ground::uprooted_tree;
    /// A rotting log with mushrooms on it.
    MushroomLog "mushroom-log" (1.42, 0.433, 0.445) wild_ground::mushroom_log;
    /// Pine cones and needles on the ground.
    PineCones "pine-cones" (0.799, 0.124, 0.923) wild_ground::pine_cones;
    /// Round stones along a dry creek.
    DryCreekStones "dry-creek-stones" (1.72, 0.297, 3.07) wild_ground::dry_creek_stones;
    /// Tall thistles in flower.
    ThistlePatch "thistle-patch" (0.806, 1.17, 1.07) wild_ground::thistle_patch;
    /// A small house for bees and beetles.
    InsectHotel "insect-hotel" (1.16, 1.55, 0.4) wild_homes::insect_hotel;
    /// A narrow box for bats high on a pole.
    BatHouse "bat-house" (0.6, 3.69, 0.328) wild_homes::bat_house;
    /// A grey paper nest on a branch.
    WaspNest "wasp-nest" (1.48, 2.38, 0.668) wild_homes::wasp_nest;
    /// A large web between two posts.
    SpiderWeb "spider-web" (1.2, 1.3, 0.062) wild_homes::spider_web;
    /// A trunk where woodpeckers keep acorns.
    AcornTree "acorn-tree" (0.72, 2.55, 0.853) wild_homes::acorn_tree;
    /// A heap of sticks where a wood rat lives.
    PackRatNest "pack-rat-nest" (1.58, 0.862, 1.61) wild_homes::pack_rat_nest;
    /// A red feeder with two small birds.
    HummingbirdFeeder "hummingbird-feeder" (0.492, 1.81, 0.2) wild_homes::hummingbird_feeder;
    /// Mud nests of swallows under a beam.
    SwallowNests "swallow-nests" (1.8, 2.55, 0.901) wild_homes::swallow_nests;
    /// A large transformer with its coolers.
    SubstationTransformer "substation-transformer" (2.6, 2.83, 2.0) substation::substation_transformer;
    /// A steel frame that power lines come down to.
    SubstationGantry "substation-gantry" (4.7, 6.2, 0.7) substation::substation_gantry;
    /// A row of cabinets with switches.
    SwitchCabinets "switch-cabinets" (2.5, 1.96, 0.9) substation::switch_cabinets;
    /// A small brick house with water pumps.
    PumpHouse "pump-house" (3.2, 2.71, 2.69) substation::pump_house;
    // The eighth library.
    /// A mirrored wall of bottles behind a bar.
    BackBar "back-bar" (2.5, 2.3, 0.402) bar_shelves::back_bar;
    /// A low fridge of bottles with a glass door.
    BeerFridge "beer-fridge" (1.3, 0.9, 0.555) bar_shelves::beer_fridge;
    /// A row of taps for beer.
    TallBeerTaps "tall-beer-taps" (0.9, 0.6, 0.3) bar_shelves::tall_beer_taps;
    /// Glasses hung over a bar.
    HangingGlasses "hanging-glasses" (1.8, 2.2, 0.5) bar_shelves::hanging_glasses;
    /// A steel sink full of ice.
    IceWell "ice-well" (0.91, 1.07, 0.725) bar_shelves::ice_well;
    /// A board where drinks are mixed.
    CocktailStation "cocktail-station" (1.4, 1.21, 0.62) bar_shelves::cocktail_station;
    /// A machine that washes glasses.
    GlassWasher "glass-washer" (0.6, 0.965, 0.612) bar_shelves::glass_washer;
    /// A wall of wine bottles lying down.
    WineWall "wine-wall" (2.1, 2.22, 0.36) bar_shelves::wine_wall;
    /// Crates of empty bottles by the bar.
    CrateOfEmpties "crate-of-empties" (0.42, 0.82, 0.32) bar_shelves::crate_of_empties;
    /// A shaker with a strainer.
    CocktailShaker "cocktail-shaker" (0.199, 0.24, 0.183) on_the_bar::cocktail_shaker;
    /// A bucket of ice with a bottle.
    IceBucket "ice-bucket" (0.246, 0.383, 0.227) on_the_bar::ice_bucket;
    /// A tray of small glasses.
    ShotGlasses "shot-glasses" (0.36, 0.07, 0.2) on_the_bar::shot_glasses;
    /// Three mugs of beer.
    BeerMugs "beer-mugs" (0.343, 0.16, 0.236) on_the_bar::beer_mugs;
    /// A cut glass decanter with two tumblers.
    WhiskeyDecanter "whiskey-decanter" (0.34, 0.24, 0.2) on_the_bar::whiskey_decanter;
    /// Six bottles of beer.
    RowOfBeerBottles "row-of-beer-bottles" (0.438, 0.238, 0.063) on_the_bar::row_of_beer_bottles;
    /// Lemons and limes cut for drinks.
    SlicedLemons "sliced-lemons" (0.325, 0.072, 0.2) on_the_bar::sliced_lemons;
    /// Bowls of nuts, olives and crisps.
    BarNuts "bar-nuts" (0.39, 0.063, 0.228) on_the_bar::bar_nuts;
    /// A jar with coins and notes in it.
    TipJar "tip-jar" (0.112, 0.21, 0.115) on_the_bar::tip_jar;
    /// A bar with a rail and three stools.
    BarWithStools "bar-with-stools" (2.34, 1.2, 1.11) bar_rooms::bar_with_stools;
    /// A high round table with two stools.
    HighBarTable "high-bar-table" (1.56, 1.19, 0.68) bar_rooms::high_bar_table;
    /// A barrel with a round top to stand at.
    BarrelTable "barrel-table" (0.82, 1.13, 0.82) bar_rooms::barrel_table;
    /// A curved seat round a small table.
    RoundBooth "round-booth" (2.47, 1.17, 1.81) bar_rooms::round_booth;
    /// A screen and microphones to sing with.
    KaraokeCorner "karaoke-corner" (1.52, 1.86, 0.919) bar_rooms::karaoke_corner;
    /// A mirror ball on a stand, with lamps.
    MirrorBall "mirror-ball" (0.896, 2.3, 0.87) bar_rooms::mirror_ball;
    /// A machine with three reels and a lever.
    OneArmedBandit "one-armed-bandit" (0.719, 1.55, 1.11) bar_rooms::one_armed_bandit;
    /// A low stage with a stool and a lamp.
    SmallStageCorner "small-stage-corner" (2.4, 2.3, 1.6) bar_rooms::small_stage_corner;
    /// A wall of pictures of happy guests.
    PhotoStripWall "photo-strip-wall" (1.6, 1.2, 0.051) bar_rooms::photo_strip_wall;
    /// A rope and a stand for the list.
    DoorRopeAndStand "door-rope-and-stand" (1.94, 1.24, 0.386) bar_doors::door_rope_and_stand;
    /// A tall heater with a flame in glass.
    FlameHeater "flame-heater" (0.56, 2.3, 0.56) bar_doors::flame_heater;
    /// A half barrel to smoke by.
    StandingAshtrayBarrel "standing-ashtray-barrel" (0.701, 0.5, 0.684) bar_doors::standing_ashtray_barrel;
    /// A chalkboard that says what is on tonight.
    BarChalkboard "bar-chalkboard" (0.7, 1.1, 0.517) bar_doors::bar_chalkboard;
    /// A large arrow with bulbs along its edge.
    BulbArrowSign "bulb-arrow-sign" (1.41, 1.84, 0.5) bar_doors::bulb_arrow_sign;
    /// Two half barrels with palms.
    BarrelPlanterPair "barrel-planter-pair" (1.99, 1.26, 0.935) bar_doors::barrel_planter_pair;
    /// Beer kegs with cushions to sit on.
    KegSeats "keg-seats" (1.42, 0.59, 0.65) bar_doors::keg_seats;
    /// Two posts with a string of bulbs.
    StringLightPosts "string-light-posts" (4.28, 2.4, 0.48) bar_doors::string_light_posts;
    /// A pallet stacked with boxes.
    PalletOfBoxes "pallet-of-boxes" (1.11, 1.39, 1.02) deliveries::pallet_of_boxes;
    /// A pallet of drinks in crates.
    PalletOfDrinks "pallet-of-drinks" (1.1, 0.97, 1.02) deliveries::pallet_of_drinks;
    /// A jack that lifts pallets.
    PalletJack "pallet-jack" (0.56, 1.37, 1.64) deliveries::pallet_jack;
    /// A hand truck stacked with crates.
    LoadedHandTruck "loaded-hand-truck" (0.566, 1.31, 0.588) deliveries::loaded_hand_truck;
    /// A heap of parcels of every size.
    ParcelHeap "parcel-heap" (1.48, 0.999, 0.768) deliveries::parcel_heap;
    /// Buckets of cut flowers just brought.
    CratesOfFlowers "crates-of-flowers" (1.41, 0.643, 0.75) deliveries::crates_of_flowers;
    /// Boxes of fish on ice.
    FishOnIce "fish-on-ice" (1.26, 0.38, 0.42) deliveries::fish_on_ice;
    /// Crates of vegetables just brought.
    StackOfVegetableCrates "stack-of-vegetable-crates" (1.23, 0.85, 0.395) deliveries::stack_of_vegetable_crates;
    /// A tall rack of trays of bread.
    RackOfWarmBread "rack-of-warm-bread" (0.6, 1.69, 0.7) deliveries::rack_of_warm_bread;
    /// A low dock with a ramp for goods.
    LoadingRamp "loading-ramp" (3.8, 1.92, 1.91) loading::loading_ramp;
    /// A stack of empty pallets.
    StackOfPallets "stack-of-pallets" (1.19, 1.28, 1.06) loading::stack_of_pallets;
    /// A pallet of goods wrapped in film.
    WrappedPallet "wrapped-pallet" (1.1, 1.59, 1.0) loading::wrapped_pallet;
    /// Two gas bottles on a trolley for welding.
    GasBottleTrolley "gas-bottle-trolley" (0.746, 1.54, 0.48) loading::gas_bottle_trolley;
    /// A cage on wheels full of white linen.
    LinenCage "linen-cage" (0.805, 1.51, 0.68) loading::linen_cage;
    /// A rack of large water bottles.
    WaterJugRack "water-jug-rack" (1.28, 1.4, 0.515) loading::water_jug_rack;
    /// Sacks of flour and rice on a pallet.
    StackOfSacks "stack-of-sacks" (1.1, 0.835, 0.9) loading::stack_of_sacks;
    /// A belt of rollers that boxes slide on.
    RollerConveyor "roller-conveyor" (0.6, 1.06, 2.6) loading::roller_conveyor;
    /// A large air conditioner for a roof.
    RoofAirUnit "roof-air-unit" (2.53, 1.46, 1.44) roof_machines::roof_air_unit;
    /// A bent duct that runs over a roof.
    RoofDuctRun "roof-duct-run" (3.02, 0.82, 1.61) roof_machines::roof_duct_run;
    /// A row of pipes and turning vents.
    RowOfRoofVents "row-of-roof-vents" (1.98, 0.8, 0.351) roof_machines::row_of_roof_vents;
    /// A tower that cools water for a building.
    RoofCoolingTower "roof-cooling-tower" (2.53, 2.8, 2.22) roof_machines::roof_cooling_tower;
    /// A fan that blows out the air of a kitchen.
    KitchenExhaustFan "kitchen-exhaust-fan" (1.23, 0.95, 1.02) roof_machines::kitchen_exhaust_fan;
    /// Pipes on low stands across a roof.
    RoofPipes "roof-pipes" (3.2, 0.42, 0.8) roof_machines::roof_pipes;
    /// A mast of antennas with a red lamp.
    RoofAntennaMast "roof-antenna-mast" (0.923, 6.83, 0.808) roof_machines::roof_antenna_mast;
    /// Satellite dishes side by side.
    RoofDishCluster "roof-dish-cluster" (2.77, 1.71, 1.01) roof_machines::roof_dish_cluster;
    /// Four heat pumps in a row.
    HeatPumpRow "heat-pump-row" (3.88, 0.89, 0.518) roof_machines::heat_pump_row;
    /// A skylight like a small pyramid.
    PyramidSkylight "pyramid-skylight" (2.1, 1.27, 2.1) roof_lights::pyramid_skylight;
    /// A long roof window with two slopes.
    LongSkylight "long-skylight" (3.2, 0.8, 1.3) roof_lights::long_skylight;
    /// Glass tubes that heat water in the sun.
    SunTubeHeater "sun-tube-heater" (2.0, 1.47, 1.76) roof_lights::sun_tube_heater;
    /// A small house for the motor of a lift.
    LiftMotorHouse "lift-motor-house" (2.6, 2.32, 2.4) roof_lights::lift_motor_house;
    /// A white dome that lets smoke out.
    SmokeVentDome "smoke-vent-dome" (1.36, 0.55, 1.38) roof_lights::smoke_vent_dome;
    /// A hatch with the top of a ladder.
    RoofHatchAndLadder "roof-hatch-and-ladder" (1.14, 1.34, 1.23) roof_lights::roof_hatch_and_ladder;
    /// An arm that lowers window cleaners.
    WindowCleanersArm "window-cleaners-arm" (1.2, 1.97, 2.8) roof_lights::window_cleaners_arm;
    /// A black water tank on a frame.
    RoofWaterDrum "roof-water-drum" (1.16, 2.04, 1.02) roof_lights::roof_water_drum;
    /// Beds of vegetables for a roof.
    RoofGardenBeds "roof-garden-beds" (3.2, 0.988, 0.9) roof_life::roof_garden_beds;
    /// Low seats and a table for a roof.
    RoofLounge "roof-lounge" (2.4, 0.72, 2.25) roof_life::roof_lounge;
    /// A cloth stretched over a roof for shade.
    RoofSunSail "roof-sun-sail" (3.64, 2.5, 3.04) roof_life::roof_sun_sail;
    /// A house for racing pigeons.
    PigeonLoft "pigeon-loft" (2.5, 2.18, 1.82) roof_life::pigeon_loft;
    /// A wooden deck with mats.
    RoofYogaDeck "roof-yoga-deck" (3.11, 1.15, 2.42) roof_life::roof_yoga_deck;
    /// A small bar with a straw roof.
    RoofBarHut "roof-bar-hut" (3.1, 3.01, 3.1) roof_life::roof_bar_hut;
    /// Washing on lines over a roof.
    RoofWashing "roof-washing" (3.4, 2.0, 1.0) roof_life::roof_washing;
    /// Three bee hives on a roof.
    RoofBeehives "roof-beehives" (2.04, 1.03, 0.48) roof_life::roof_beehives;
    /// Two wedges that hold an aeroplane's wheel.
    WheelChocks "wheel-chocks" (0.532, 0.18, 1.08) apron_things::wheel_chocks;
    /// Steps on wheels up to an aeroplane.
    AircraftStairs "aircraft-stairs" (1.43, 3.52, 4.0) apron_things::aircraft_stairs;
    /// A small tanker of fuel for aeroplanes.
    FuelBowser "fuel-bowser" (1.99, 1.93, 4.26) apron_things::fuel_bowser;
    /// A cart full of suitcases.
    LoadedBaggageCart "loaded-baggage-cart" (1.5, 1.82, 3.15) apron_things::loaded_baggage_cart;
    /// A small tractor that pulls baggage carts.
    BaggageTug "baggage-tug" (1.39, 2.01, 2.64) apron_things::baggage_tug;
    /// A cart that gives an aeroplane power.
    GroundPowerCart "ground-power-cart" (1.53, 1.69, 2.38) apron_things::ground_power_cart;
    /// A long bar that pushes aeroplanes.
    TowBar "tow-bar" (0.516, 0.377, 4.02) apron_things::tow_bar;
    /// A small aeroplane tied to the ground.
    AeroplaneTiedDown "aeroplane-tied-down" (9.4, 2.4, 5.7) apron_things::aeroplane_tied_down;
    /// A jet engine on a stand.
    JetEngineOnStand "jet-engine-on-stand" (1.68, 2.19, 3.27) airfield::jet_engine_on_stand;
    /// A propeller on a wooden stand.
    PropellerOnAStand "propeller-on-a-stand" (2.04, 1.92, 0.7) airfield::propeller_on_a_stand;
    /// A work platform on wheels for mechanics.
    MaintenanceSteps "maintenance-steps" (1.63, 2.82, 2.4) airfield::maintenance_steps;
    /// A large extinguisher on wheels.
    FireBottleOnWheels "fire-bottle-on-wheels" (0.686, 1.58, 0.735) airfield::fire_bottle_on_wheels;
    /// A bench and a board where pilots wait.
    PilotsBench "pilots-bench" (1.9, 2.3, 0.559) airfield::pilots_bench;
    /// A cloth tube that shows the wind.
    AirfieldWindsock "airfield-windsock" (2.77, 5.22, 0.7) pilots_signs::airfield_windsock;
    /// A white arrow that tells pilots the wind.
    WindTeeAndCircle "wind-tee-and-circle" (4.65, 0.994, 4.48) pilots_signs::wind_tee_and_circle;
    /// A lit sign for taxiways.
    TaxiwaySign "taxiway-sign" (2.2, 0.895, 0.5) pilots_signs::taxiway_sign;
    /// A row of small lights by a runway.
    RunwayEdgeLights "runway-edge-lights" (4.3, 0.43, 0.4) pilots_signs::runway_edge_lights;
    /// Floodlights on a trailer for the apron.
    ApronFloodlights "apron-floodlights" (2.04, 4.83, 2.73) pilots_signs::apron_floodlights;
    /// A turning radar on a tower.
    AirfieldRadar "airfield-radar" (3.02, 6.27, 2.28) pilots_signs::airfield_radar;
    /// A small house of stone for a family's dead.
    Mausoleum "mausoleum" (3.5, 3.9, 3.6) burial_ground::mausoleum;
    /// A grave with an angel.
    PrayingAngelGrave "praying-angel-grave" (0.9, 1.95, 0.7) burial_ground::praying_angel_grave;
    /// A wide polished stone with flowers.
    FamilyGrave "family-grave" (2.1, 1.42, 1.0) burial_ground::family_grave;
    /// An old cross with a ring.
    CelticCross "celtic-cross" (0.95, 2.15, 0.6) burial_ground::celtic_cross;
    /// A small stone with fresh flowers.
    GraveWithFlowers "grave-with-flowers" (0.8, 1.12, 1.37) burial_ground::grave_with_flowers;
    /// A stone bench with a name on it.
    MemorialBench "memorial-bench" (1.7, 0.585, 0.6) burial_ground::memorial_bench;
    /// An iron arch over the way in.
    CemeteryGateway "cemetery-gateway" (4.55, 3.38, 1.52) burial_ground::cemetery_gateway;
    /// A wall with small doors for ashes.
    WallOfUrns "wall-of-urns" (3.0, 2.34, 0.7) burial_ground::wall_of_urns;
    /// Three lanterns with candles on a stone.
    GraveLanterns "grave-lanterns" (1.0, 0.676, 0.45) burial_ground::grave_lanterns;
    /// A long table where a school eats outside.
    LongLunchTable "long-lunch-table" (2.6, 0.908, 1.78) school_yard::long_lunch_table;
    /// A classroom in a wooden hut.
    PortableClassroom "portable-classroom" (7.6, 3.06, 6.75) school_yard::portable_classroom;
    /// A cage where pupils lock their bicycles.
    BikeCage "bike-cage" (4.1, 2.33, 2.4) school_yard::bike_cage;
    /// Squares painted for hopping.
    HopscotchSquares "hopscotch-squares" (0.89, 0.014, 3.67) school_yard::hopscotch_squares;
    /// A tall wall for throwing a ball against.
    HandballWall "handball-wall" (4.7, 3.7, 3.43) school_yard::handball_wall;
    /// A school bell on a post.
    YardSchoolBell "yard-school-bell" (0.95, 2.17, 0.6) school_yard::yard_school_bell;
    /// A bed of plants with names made by a class.
    ClassGarden "class-garden" (2.4, 0.69, 1.28) school_yard::class_garden;
    /// A sign with letters in front of a school.
    SchoolMarquee "school-marquee" (2.95, 2.0, 0.55) school_yard::school_marquee;
    /// Stumps of wood to step along.
    BalanceStumps "balance-stumps" (3.69, 0.494, 0.829) school_yard::balance_stumps;
    /// A tall white tank of oxygen.
    OxygenTank "oxygen-tank" (3.0, 5.75, 2.4) hospital_door::oxygen_tank;
    /// A lit red sign that shows the emergency door.
    EmergencySign "emergency-sign" (2.5, 2.05, 0.6) hospital_door::emergency_sign;
    /// Wheelchairs waiting in a row.
    RowOfWheelchairs "row-of-wheelchairs" (1.41, 0.989, 0.956) hospital_door::row_of_wheelchairs;
    /// A sign that keeps a place for ambulances.
    AmbulanceOnlySign "ambulance-only-sign" (0.6, 2.3, 0.077) hospital_door::ambulance_only_sign;
    /// A roof over the way to a hospital's door.
    HospitalCanopy "hospital-canopy" (3.8, 3.05, 3.41) hospital_door::hospital_canopy;
    /// Red bins for waste of the sick.
    RedWasteBins "red-waste-bins" (2.02, 0.94, 0.78) hospital_door::red_waste_bins;
    /// A sign that asks people not to smoke.
    SmokeFreeSign "smoke-free-sign" (0.552, 1.9, 0.083) hospital_door::smoke_free_sign;
    /// Flowers and balloons for somebody ill.
    FlowersAndBalloons "flowers-and-balloons" (0.68, 1.65, 0.512) hospital_door::flowers_and_balloons;
    /// A bowl of water for passing dogs.
    DogWaterBowl "dog-water-bowl" (0.7, 0.55, 0.47) shop_doors::dog_water_bowl;
    /// A board with today's offers.
    SaleChalkboard "sale-chalkboard" (0.64, 1.03, 0.473) shop_doors::sale_chalkboard;
    /// A rail of cheap clothes on the pavement.
    SaleRail "sale-rail" (1.64, 1.82, 0.6) shop_doors::sale_rail;
    /// A wire bin full of bargains.
    BargainBin "bargain-bin" (1.03, 1.65, 0.73) shop_doors::bargain_bin;
    /// Steps full of small plants for sale.
    PlantsForSale "plants-for-sale" (1.5, 1.16, 0.81) shop_doors::plants_for_sale;
    /// Bouquets in buckets on a stand.
    BucketsOfBouquets "buckets-of-bouquets" (1.31, 0.95, 0.8) shop_doors::buckets_of_bouquets;
    /// A painted bench between two pots.
    ShopBenchAndPots "shop-bench-and-pots" (2.4, 0.9, 0.522) shop_doors::shop_bench_and_pots;
    /// A tall flag that says a shop is open.
    FeatherFlag "feather-flag" (0.93, 3.07, 0.5) shop_doors::feather_flag;
    /// A basket of bread by a baker's door.
    BasketOfLoaves "basket-of-loaves" (0.74, 1.22, 0.74) shop_doors::basket_of_loaves;
    /// The armour of a samurai on its stand.
    SamuraiArmour "samurai-armour" (0.853, 1.85, 0.64) old_times::samurai_armour;
    /// The skeleton of a whale on stands.
    WhaleSkeleton "whale-skeleton" (2.94, 2.16, 8.93) old_times::whale_skeleton;
    /// The bones of a dinosaur with three horns.
    HornedDinosaur "horned-dinosaur" (2.2, 2.45, 5.19) old_times::horned_dinosaur;
    /// The dragon's head of an old ship.
    VikingBoatProw "viking-boat-prow" (1.2, 2.75, 3.13) old_times::viking_boat_prow;
    /// An old engine that ran on steam.
    SteamEngine "steam-engine" (1.6, 2.59, 3.4) old_times::steam_engine;
    /// A craft that landed on the moon.
    MoonLander "moon-lander" (3.6, 2.65, 3.58) old_times::moon_lander;
    /// A tall stone with very old writing.
    StoneTablet "stone-tablet" (1.0, 2.0, 0.6) old_times::stone_tablet;
    /// A tall pole carved with animals.
    TotemPole "totem-pole" (2.1, 3.35, 1.2) old_times::totem_pole;
    /// A wall of water with fish.
    AquariumWall "aquarium-wall" (3.2, 2.6, 0.9) hall_pieces::aquarium_wall;
    /// A chair for tattoos with a tray of inks.
    TattooChair "tattoo-chair" (1.66, 1.28, 1.8) hall_pieces::tattoo_chair;
    /// A frame with a loaded bar.
    SquatRack "squat-rack" (2.2, 2.3, 1.62) hall_pieces::squat_rack;
    /// An old fire pump drawn by men.
    HandDrawnFirePump "hand-drawn-fire-pump" (1.6, 1.85, 3.5) hall_pieces::hand_drawn_fire_pump;
    /// A ball of lamps that shows the stars.
    PlanetariumProjector "planetarium-projector" (1.2, 2.24, 1.2) hall_pieces::planetarium_projector;
    /// Old typewriters in a row on a desk.
    RowOfTypewriters "row-of-typewriters" (2.2, 1.16, 0.7) hall_pieces::row_of_typewriters;
    /// A wooden loom with half a carpet.
    WeavingLoom "weaving-loom" (1.7, 1.6, 1.65) hall_pieces::weaving_loom;
    /// A wheel for clay with a half made pot.
    PottersWheel "potters-wheel" (0.81, 0.852, 1.25) hall_pieces::potters_wheel;
    /// Tall lockers with a bench before them.
    RowOfLockersAndBench "row-of-lockers-and-bench" (2.4, 2.0, 1.38) hall_pieces::row_of_lockers_and_bench;
    /// A curved desk with a bell and a lamp.
    ConciergeDesk "concierge-desk" (3.2, 1.42, 1.03) guest_pieces::concierge_desk;
    /// A small fountain with plants for a lobby.
    HotelFountain "hotel-fountain" (2.18, 1.34, 2.19) guest_pieces::hotel_fountain;
    /// A stand that gives a number for waiting.
    QueueNumberStand "queue-number-stand" (0.4, 1.32, 0.4) guest_pieces::queue_number_stand;
    /// Bars of gold piled on a pallet.
    StackOfGold "stack-of-gold" (1.0, 0.491, 0.8) guest_pieces::stack_of_gold;
    /// A machine that reads what makes us.
    GeneSequencer "gene-sequencer" (0.8, 1.76, 0.71) guest_pieces::gene_sequencer;
    /// A chair with a machine that cleans blood.
    DialysisChair "dialysis-chair" (1.65, 1.57, 1.67) guest_pieces::dialysis_chair;
    /// A quiet booth where hearing is tried.
    HearingBooth "hearing-booth" (1.5, 2.17, 1.44) guest_pieces::hearing_booth;
    /// A mountain in small with a railway.
    ModelOfAMountain "model-of-a-mountain" (2.6, 1.72, 1.8) hall_giants::model_of_a_mountain;
    /// A great globe of the stars.
    GlobeOfTheNightSky "globe-of-the-night-sky" (1.68, 1.52, 1.68) hall_giants::globe_of_the_night_sky;
    /// A bench behind glass for dangerous work.
    ChemistryHood "chemistry-hood" (1.64, 2.8, 0.852) hall_giants::chemistry_hood;
    /// A gold throne with red cushions.
    TheatreThrone "theatre-throne" (1.6, 2.26, 1.6) hall_giants::theatre_throne;
    /// A tower of screens that all show pictures.
    TallTotemOfScreens "tall-totem-of-screens" (1.3, 3.15, 1.3) hall_giants::tall_totem_of_screens;
    /// An old press that printed by hand.
    IronPrintingPress "iron-printing-press" (1.45, 2.25, 1.6) hall_giants::iron_printing_press;
    /// Plates, forks and glasses for four.
    PlaceSettings "place-settings" (1.02, 0.094, 1.02) laid_tables::place_settings;
    /// A wooden bowl of salad.
    BowlOfSalad "bowl-of-salad" (0.328, 0.204, 0.32) laid_tables::bowl_of_salad;
    /// A pot of pasta with plates beside it.
    PastaPotAndPlates "pasta-pot-and-plates" (0.615, 0.15, 0.244) laid_tables::pasta_pot_and_plates;
    /// A board with bread, cheese and a knife.
    BoardOfBreadAndCheese "board-of-bread-and-cheese" (0.49, 0.114, 0.28) laid_tables::board_of_bread_and_cheese;
    /// A pot of tea with two cups and biscuits.
    TeaForTwo "tea-for-two" (0.51, 0.16, 0.398) laid_tables::tea_for_two;
    /// Breakfast on a tray.
    BreakfastTray "breakfast-tray" (0.502, 0.105, 0.342) laid_tables::breakfast_tray;
    /// Wine, two glasses and a candle.
    CandleAndWine "candle-and-wine" (0.33, 0.32, 0.258) laid_tables::candle_and_wine;
    /// Cards and chips from a game.
    CardsAndChips "cards-and-chips" (0.68, 0.045, 0.68) laid_tables::cards_and_chips;
    /// A bowl of cereal with milk and a spoon.
    BowlOfCereal "bowl-of-cereal" (0.29, 0.17, 0.176) laid_tables::bowl_of_cereal;
    /// An open notebook, a pen and a mug.
    NotebookAndMug "notebook-and-mug" (0.496, 0.09, 0.23) desk_things::notebook_and_mug;
    /// A pot of pens and scissors.
    PensInAPot "pens-in-a-pot" (0.18, 0.21, 0.08) desk_things::pens_in_a_pot;
    /// Letters nobody has opened yet.
    PileOfPost "pile-of-post" (0.28, 0.03, 0.193) desk_things::pile_of_post;
    /// A dish with keys and coins.
    BowlOfKeys "bowl-of-keys" (0.22, 0.045, 0.214) desk_things::bowl_of_keys;
    /// Three small framed pictures of a family.
    FramedFamily "framed-family" (0.466, 0.258, 0.128) desk_things::framed_family;
    /// A book left open with glasses on it.
    ReadingGlassesOnBook "reading-glasses-on-book" (0.32, 0.045, 0.235) desk_things::reading_glasses_on_book;
    /// Sunflowers in a jug.
    VaseOfSunflowers "vase-of-sunflowers" (0.319, 0.501, 0.278) desk_things::vase_of_sunflowers;
    /// Shells from the beach in a dish.
    SmallSeaShellsDish "small-sea-shells-dish" (0.24, 0.053, 0.234) desk_things::small_sea_shells_dish;
    /// A newspaper folded on the table.
    FoldedNewspaper "folded-newspaper" (0.304, 0.015, 0.205) desk_things::folded_newspaper;
    /// A round sofa.
    CurvedSofa "curved-sofa" (2.95, 0.79, 1.29) more_seats::curved_sofa;
    /// A green armchair with brass feet.
    VelvetArmchair "velvet-armchair" (0.848, 1.07, 0.79) more_seats::velvet_armchair;
    /// A seat with cushions and books under it.
    WindowSeat "window-seat" (1.6, 0.89, 0.5) more_seats::window_seat;
    /// A bench with baskets for shoes.
    BenchWithBaskets "bench-with-baskets" (1.1, 0.55, 0.38) more_seats::bench_with_baskets;
    /// A lamp on three wooden legs.
    TripodLamp "tripod-lamp" (0.553, 1.54, 0.553) more_seats::tripod_lamp;
    /// A tall lamp of paper.
    PaperGlobeLamp "paper-globe-lamp" (0.325, 1.3, 0.325) more_seats::paper_globe_lamp;
    /// A coat stand with coats on it.
    BranchCoatStand "branch-coat-stand" (0.523, 1.89, 0.523) more_seats::branch_coat_stand;
    /// Plants on a stand of three steps.
    ThreeTierPlantStand "three-tier-plant-stand" (0.94, 1.35, 0.371) more_seats::three_tier_plant_stand;
    /// A narrow shelf with odds and ends.
    TallThinShelf "tall-thin-shelf" (0.43, 1.9, 0.28) more_seats::tall_thin_shelf;
    /// A cat's cushion by the window with toys.
    CatOnACushion "cat-on-a-cushion" (0.83, 0.13, 0.671) house_corners::cat_on_a_cushion;
    /// A robot vacuum at its charger.
    RobotVacuumDock "robot-vacuum-dock" (0.36, 0.14, 0.47) house_corners::robot_vacuum_dock;
    /// A rolled mat, blocks and weights.
    YogaCorner "yoga-corner" (1.17, 0.64, 0.77) house_corners::yoga_corner;
    /// A guitar on a stand with a small amplifier.
    GuitarOnStand "guitar-on-stand" (0.8, 1.18, 0.418) house_corners::guitar_on_stand;
    /// A printer on a low cabinet with paper.
    HomeOfficePrinterStand "home-office-printer-stand" (0.7, 1.0, 0.575) house_corners::home_office_printer_stand;
    /// A low shelf full of toys.
    ToyShelf "toy-shelf" (1.23, 1.05, 0.34) house_corners::toy_shelf;
    /// A wall shelf with trailing plants.
    ShelfOfPlantsHanging "shelf-of-plants-hanging" (0.9, 0.638, 0.224) house_corners::shelf_of_plants_hanging;
    /// Straw hats on a wall.
    GalleryOfHats "gallery-of-hats" (1.16, 0.773, 0.129) house_corners::gallery_of_hats;
    /// A wave of light on the wall.
    NeonWave "neon-wave" (0.9, 0.5, 0.044) house_corners::neon_wave;
    /// A torn bag with its shopping on the ground.
    SpilledGroceries "spilled-groceries" (0.813, 0.353, 0.973) left_lying::spilled_groceries;
    /// Broken glass on the ground.
    BrokenGlass "broken-glass" (0.836, 0.069, 0.721) left_lying::broken_glass;
    /// An ice cream that fell on the ground.
    DroppedIceCream "dropped-ice-cream" (0.234, 0.173, 0.198) left_lying::dropped_ice_cream;
    /// One shoe that somebody lost.
    LostShoe "lost-shoe" (0.09, 0.09, 0.27) left_lying::lost_shoe;
    /// Cans that cars have run over.
    FlattenedCans "flattened-cans" (0.424, 0.051, 0.618) left_lying::flattened_cans;
    /// Sheets of newspaper blown about.
    OldNewspapersBlown "old-newspapers-blown" (0.906, 0.079, 1.25) left_lying::old_newspapers_blown;
    /// A lost glove put on a small post.
    LostGloveOnPost "lost-glove-on-post" (0.145, 1.0, 0.11) left_lying::lost_glove_on_post;
    /// Yellow tape between two cones.
    PoliceTape "police-tape" (2.56, 0.73, 0.36) left_lying::police_tape;
    /// An umbrella the wind has broken.
    LostUmbrella "lost-umbrella" (0.953, 0.84, 0.86) left_lying::lost_umbrella;
    /// A table of old things for sale at a home.
    YardSaleTable "yard-sale-table" (2.0, 1.08, 1.02) street_lives::yard_sale_table;
    /// A hand written sign for a yard sale.
    YardSaleSign "yard-sale-sign" (0.7, 1.1, 0.056) street_lives::yard_sale_sign;
    /// A poster of a lost cat on a board.
    LostCatPoster "lost-cat-poster" (0.5, 1.35, 0.059) street_lives::lost_cat_poster;
    /// Hire scooters that have fallen over.
    FallenScooters "fallen-scooters" (1.5, 0.142, 1.83) street_lives::fallen_scooters;
    /// A bicycle locked to a post.
    BikeLockedToPost "bike-locked-to-post" (1.7, 1.05, 0.44) street_lives::bike_locked_to_post;
    /// A white bicycle that remembers a rider.
    WhiteGhostBike "white-ghost-bike" (1.7, 0.983, 0.554) street_lives::white_ghost_bike;
    /// A small cross with flowers and candles.
    RoadsideMemorial "roadside-memorial" (0.707, 0.8, 0.514) street_lives::roadside_memorial;
    /// A ladder with pots of paint left out.
    LadderAndPaintByWall "ladder-and-paint-by-wall" (1.32, 2.86, 0.74) street_lives::ladder_and_paint_by_wall;
    /// A lamp, boxes and a chair left at the kerb.
    PileOfMoveOutStuff "pile-of-move-out-stuff" (1.41, 1.63, 0.945) street_lives::pile_of_move_out_stuff;
    /// Towels rolled in a basket by the pool.
    RolledPoolTowels "rolled-pool-towels" (0.7, 0.307, 0.45) pool_side::rolled_pool_towels;
    /// A net and a brush for a pool on a wall rack.
    PoolNetOnHooks "pool-net-on-hooks" (3.06, 1.2, 0.5) pool_side::pool_net_on_hooks;
    /// A large blown up flamingo.
    InflatableFlamingo "inflatable-flamingo" (1.25, 1.09, 1.5) pool_side::inflatable_flamingo;
    /// Foam noodles and a swim ring.
    RingAndNoodles "ring-and-noodles" (0.887, 1.51, 0.757) pool_side::ring_and_noodles;
    /// A board with the rules of a pool.
    PoolRulesBoard "pool-rules-board" (0.9, 1.7, 0.072) pool_side::pool_rules_board;
    /// A round bed with a roof by a pool.
    OutdoorDaybed "outdoor-daybed" (1.9, 1.56, 1.9) pool_side::outdoor_daybed;
    /// A small table with cold drinks and a hat.
    SideTableWithDrinks "side-table-with-drinks" (0.56, 0.653, 0.56) pool_side::side_table_with_drinks;
    /// A box of crayons.
    BoxOfCrayons "box-of-crayons" (0.1, 0.095, 0.032) small_goods::box_of_crayons;
    /// Sunscreen and a balm for lips.
    SunscreenAndBalm "sunscreen-and-balm" (0.113, 0.16, 0.035) small_goods::sunscreen_and_balm;
    /// A set of small paints and brushes.
    PaintByNumbersSet "paint-by-numbers-set" (0.22, 0.11, 0.131) small_goods::paint_by_numbers_set;
    /// A pack of batteries.
    PackOfBatteries "pack-of-batteries" (0.1, 0.14, 0.021) small_goods::pack_of_batteries;
    /// Cases for phones in a row.
    PhoneCasesRow "phone-cases-row" (0.4, 0.15, 0.058) small_goods::phone_cases_row;
    /// Small animals of wood.
    WoodenToyAnimals "wooden-toy-animals" (0.422, 0.21, 0.045) small_goods::wooden_toy_animals;
    /// A stack of postcards from the coast.
    StackOfPostcards "stack-of-postcards" (0.16, 0.02, 0.119) small_goods::stack_of_postcards;
    /// Candles in glasses with lids.
    ScentedCandles "scented-candles" (0.276, 0.105, 0.107) small_goods::scented_candles;
    /// A mask and snorkel in a box.
    SnorkelSetInABox "snorkel-set-in-a-box" (0.26, 0.307, 0.08) small_goods::snorkel_set_in_a_box;
    /// Sandwiches in triangle boxes.
    WrappedSandwiches "wrapped-sandwiches" (0.28, 0.12, 0.12) shop_food::wrapped_sandwiches;
    /// Hot soup in a paper cup with bread.
    SoupInACup "soup-in-a-cup" (0.211, 0.142, 0.111) shop_food::soup_in_a_cup;
    /// Cut fruit in a clear cup.
    FruitCup "fruit-cup" (0.102, 0.171, 0.1) shop_food::fruit_cup;
    /// Fried fish and chips in paper.
    FishAndChips "fish-and-chips" (0.24, 0.068, 0.16) shop_food::fish_and_chips;
    /// Noodles in soup with an egg.
    BowlOfNoodleSoup "bowl-of-noodle-soup" (0.311, 0.103, 0.24) shop_food::bowl_of_noodle_soup;
    /// Boxes of doughnuts with one open.
    StackOfDoughnutBoxes "stack-of-doughnut-boxes" (0.3, 0.343, 0.222) shop_food::stack_of_doughnut_boxes;
    /// A roast chicken in its box.
    RotisserieBox "rotisserie-box" (0.247, 0.13, 0.173) shop_food::rotisserie_box;
    /// Two cups of ice cream with spoons.
    CupsOfGelato "cups-of-gelato" (0.214, 0.13, 0.084) shop_food::cups_of_gelato;
    /// A tray of small bites for a party.
    TrayOfCanapes "tray-of-canapes" (0.392, 0.07, 0.392) shop_food::tray_of_canapes;
    /// The stand of a diving board with the back half of the board.
    DivingStand "diving-stand" (0.64, 1.22, 1.9) outdoors::diving_stand;
    /// The front half of a diving board, which bends.
    DivingPlank "diving-plank" (0.46, 0.056, 1.7) outdoors::diving_plank;
    // The ninth library.
    /// A table with piles of jeans.
    TableOfJeans "table-of-jeans" (1.44, 1.0, 0.86) clothes_islands::table_of_jeans;
    /// A table with folded sweaters.
    TableOfSweaters "table-of-sweaters" (1.44, 1.17, 0.86) clothes_islands::table_of_sweaters;
    /// A round rail of dresses.
    RingOfDresses "ring-of-dresses" (1.44, 1.38, 0.86) clothes_islands::ring_of_dresses;
    /// Three dressed figures on a step.
    ThreeOnAStep "three-on-a-step" (1.45, 1.81, 0.86) clothes_islands::three_on_a_step;
    /// A stand with hats on every arm.
    HatsOnATree "hats-on-a-tree" (1.4, 1.72, 0.878) clothes_islands::hats_on_a_tree;
    /// Shoes set out on three steps.
    ShoesOnSteps "shoes-on-steps" (1.44, 1.04, 0.86) clothes_islands::shoes_on_steps;
    /// Handbags on blocks of different heights.
    BagsOnBlocks "bags-on-blocks" (1.4, 1.32, 0.8) clothes_islands::bags_on_blocks;
    /// A glass case of jewels to walk round.
    JewelleryIsland "jewellery-island" (1.44, 1.34, 0.84) clothes_islands::jewellery_island;
    /// Bins of socks and scarves.
    BinsOfSocks "bins-of-socks" (1.42, 1.35, 0.84) clothes_islands::bins_of_socks;
    /// Fruit piled on a slanting island.
    IslandOfFruit "island-of-fruit" (1.44, 0.82, 0.86) food_islands::island_of_fruit;
    /// Vegetables in crates round an island.
    IslandOfVegetables "island-of-vegetables" (1.39, 1.1, 0.78) food_islands::island_of_vegetables;
    /// Shelves of crisps with a way round.
    AisleOfCrisps "aisle-of-crisps" (1.44, 1.46, 0.84) food_islands::aisle_of_crisps;
    /// Shelves of tins with a way round.
    AisleOfTins "aisle-of-tins" (1.44, 1.46, 0.84) food_islands::aisle_of_tins;
    /// Shelves of cereal with a way round.
    AisleOfCereal "aisle-of-cereal" (1.44, 1.46, 0.84) food_islands::aisle_of_cereal;
    /// Packs of drinks stacked on a pallet.
    DrinksOnAPallet "drinks-on-a-pallet" (1.4, 1.33, 0.84) food_islands::drinks_on_a_pallet;
    /// Cheeses on a cool island.
    IslandOfCheese "island-of-cheese" (1.44, 1.2, 0.86) food_islands::island_of_cheese;
    /// A long freezer of frozen food.
    IslandFreezer "island-freezer" (1.47, 0.911, 0.872) food_islands::island_freezer;
    /// A cage full of balls.
    CageOfBalls "cage-of-balls" (1.4, 1.16, 0.84) sport_islands::cage_of_balls;
    /// Rackets that hang round a post.
    RacketIsland "racket-island" (1.4, 1.4, 0.8) sport_islands::racket_island;
    /// Dumbbells and plates on a stand.
    WeightsOnAStand "weights-on-a-stand" (1.32, 1.06, 0.84) sport_islands::weights_on_a_stand;
    /// A new bicycle on a step.
    BicycleOnAStep "bicycle-on-a-step" (1.46, 1.06, 0.845) sport_islands::bicycle_on_a_step;
    /// Surfboards that stand back to back.
    SurfIsland "surf-island" (1.42, 1.86, 0.84) sport_islands::surf_island;
    /// A small tent with a lamp beside it.
    TentOnShow "tent-on-show" (1.46, 0.847, 0.88) sport_islands::tent_on_show;
    /// Trainers on a lit island.
    TrainersOnAnIsland "trainers-on-an-island" (1.44, 1.09, 0.86) sport_islands::trainers_on_an_island;
    /// Mats and rollers in a bin.
    MatsAndRollers "mats-and-rollers" (1.4, 0.983, 0.8) sport_islands::mats_and_rollers;
    /// Tins of paint in a pyramid.
    PyramidOfPaint "pyramid-of-paint" (1.44, 1.02, 0.86) yard_islands::pyramid_of_paint;
    /// Small drawers of screws and nails.
    AisleOfScrews "aisle-of-screws" (1.44, 1.34, 0.84) yard_islands::aisle_of_screws;
    /// Drills and saws to try.
    PowerToolsOnShow "power-tools-on-show" (1.46, 1.2, 0.87) yard_islands::power_tools_on_show;
    /// Spades, rakes and gloves round a stand.
    ToolsForTheGarden "tools-for-the-garden" (1.4, 1.5, 0.8) yard_islands::tools_for_the_garden;
    /// Light bulbs, some of them lit.
    AisleOfLamps "aisle-of-lamps" (1.44, 1.48, 0.84) yard_islands::aisle_of_lamps;
    /// Pipes, taps and hoses.
    AisleOfPipes "aisle-of-pipes" (1.44, 1.35, 0.84) yard_islands::aisle_of_pipes;
    /// Reels of rope and chain.
    RopesAndChains "ropes-and-chains" (1.41, 1.3, 0.84) yard_islands::ropes_and_chains;
    /// A new grill with its tools.
    GrillOnShow "grill-on-show" (1.46, 1.02, 0.88) yard_islands::grill_on_show;
    /// Seeds, pots and young plants.
    SeedsAndPots "seeds-and-pots" (1.44, 1.15, 0.84) yard_islands::seeds_and_pots;
    /// Toys on a stepped island.
    IslandOfToys "island-of-toys" (1.46, 0.975, 0.88) other_islands::island_of_toys;
    /// New books in piles.
    TableOfNewBooks "table-of-new-books" (1.44, 1.16, 0.86) other_islands::table_of_new_books;
    /// A long table of phones to try.
    PhonesToTry "phones-to-try" (1.46, 1.1, 0.86) other_islands::phones_to_try;
    /// Candles and scents on a round table.
    CandlesAndScents "candles-and-scents" (1.42, 1.0, 0.851) other_islands::candles_and_scents;
    /// Pots, pans and plates on an island.
    PotsAndPansIsland "pots-and-pans-island" (1.44, 0.82, 0.84) other_islands::pots_and_pans_island;
    /// Pens, paper and notebooks.
    AisleOfPaper "aisle-of-paper" (1.44, 1.3, 0.84) other_islands::aisle_of_paper;
    /// Small souvenirs and shells.
    SouvenirsOnAnIsland "souvenirs-on-an-island" (1.46, 1.1, 0.86) other_islands::souvenirs_on_an_island;
    /// House plants on a tiled table.
    PlantsOnATable "plants-on-a-table" (1.44, 1.28, 0.86) other_islands::plants_on_a_table;
    /// Bins of records to look through.
    RecordsInBins "records-in-bins" (1.44, 0.84, 0.86) other_islands::records_in_bins;
    /// Bottles of wine in open crates.
    WineInOpenCrates "wine-in-open-crates" (1.36, 1.26, 0.804) finer_islands::wine_in_open_crates;
    /// A round table of warm bread.
    TableOfWarmBread "table-of-warm-bread" (1.4, 1.3, 0.86) finer_islands::table_of_warm_bread;
    /// Creams and soaps on glass shelves.
    HairAndSkinCare "hair-and-skin-care" (1.42, 1.46, 0.82) finer_islands::hair_and_skin_care;
    /// A workbench with tools on a board.
    BenchWithABoard "bench-with-a-board" (1.6, 1.9, 0.64) garage_walls::bench_with_a_board;
    /// Steel shelves full of boxes.
    SteelShelvesOfBoxes "steel-shelves-of-boxes" (1.48, 1.9, 0.52) garage_walls::steel_shelves_of_boxes;
    /// Two bicycles hung from a rack.
    BikesOnARack "bikes-on-a-rack" (1.62, 1.9, 0.5) garage_walls::bikes_on_a_rack;
    /// A freezer with baskets on its lid.
    DeepFreezerWithThingsOnTop "deep-freezer-with-things-on-top" (1.34, 1.39, 0.625) garage_walls::deep_freezer_with_things_on_top;
    /// Bins with wheels in a row.
    RowOfHouseBins "row-of-house-bins" (1.78, 1.02, 0.66) garage_walls::row_of_house_bins;
    /// Four tyres and a jack.
    TowerOfTyres "tower-of-tyres" (1.28, 0.954, 0.63) garage_walls::tower_of_tyres;
    /// Boxes of things for the holidays.
    BoxesForTheHolidays "boxes-for-the-holidays" (1.55, 1.33, 0.64) garage_walls::boxes_for_the_holidays;
    /// A lawnmower with a can of fuel.
    MowerAndItsCan "mower-and-its-can" (1.45, 0.964, 0.623) garage_walls::mower_and_its_can;
    /// A tall cabinet of tools on wheels.
    RedToolCabinet "red-tool-cabinet" (0.9, 1.51, 0.53) garage_walls::red_tool_cabinet;
    /// A washer and a dryer with baskets.
    WasherDryerAndBaskets "washer-dryer-and-baskets" (1.28, 1.14, 0.607) garage_walls::washer_dryer_and_baskets;
    /// A motorbike half taken apart.
    HalfMendedMotorbike "half-mended-motorbike" (1.54, 0.967, 0.605) garage_walls::half_mended_motorbike;
    /// Tents, bags and a lamp for camping.
    CampingThingsOnAShelf "camping-things-on-a-shelf" (1.29, 1.55, 0.46) garage_walls::camping_things_on_a_shelf;
    /// Drums, a guitar and an amplifier.
    BandInTheGarage "band-in-the-garage" (1.58, 1.03, 0.711) garage_walls::band_in_the_garage;
    /// A big vacuum with its hose, and a broom.
    WorkshopShopVacuum "workshop-shop-vacuum" (1.2, 1.4, 0.586) garage_walls::workshop_shop_vacuum;
    /// Old furniture under a sheet.
    OldThingsUnderASheet "old-things-under-a-sheet" (1.39, 1.02, 0.645) garage_walls::old_things_under_a_sheet;
    /// Two surfboards on a wall.
    SurfboardsOnAWall "surfboards-on-a-wall" (1.85, 0.99, 0.17) garage_hooks::surfboards_on_a_wall;
    /// Rakes and spades on hooks.
    ToolsForTheYardOnHooks "tools-for-the-yard-on-hooks" (1.4, 1.45, 0.115) garage_hooks::tools_for_the_yard_on_hooks;
    /// A ladder hung along a wall.
    LadderOnHooks "ladder-on-hooks" (2.0, 0.45, 0.125) garage_hooks::ladder_on_hooks;
    /// A garden hose on a wheel.
    HoseOnAWheel "hose-on-a-wheel" (0.555, 0.564, 0.215) garage_hooks::hose_on_a_wheel;
    /// Helmets and pads on a board.
    HelmetsAndPadsOnHooks "helmets-and-pads-on-hooks" (1.2, 0.42, 0.252) garage_hooks::helmets_and_pads_on_hooks;
    /// A wall shelf of paint and oil.
    ShelfOfPaintAndOil "shelf-of-paint-and-oil" (1.3, 0.36, 0.24) garage_hooks::shelf_of_paint_and_oil;
    /// Old number plates on a wall.
    NumberPlatesOnAWall "number-plates-on-a-wall" (1.03, 0.555, 0.007) garage_hooks::number_plates_on_a_wall;
    /// A kayak on two arms.
    KayakOnAWall "kayak-on-a-wall" (2.3, 0.54, 0.325) garage_hooks::kayak_on_a_wall;
    /// Letter boxes for a whole building.
    WallOfLetterBoxes "wall-of-letter-boxes" (0.86, 1.72, 0.25) flat_halls::wall_of_letter_boxes;
    /// A board with notes from neighbours.
    HallBoardWithNotes "hall-board-with-notes" (0.8, 1.5, 0.26) flat_halls::hall_board_with_notes;
    /// Parcels that wait for their owners.
    ParcelsByTheWall "parcels-by-the-wall" (0.77, 0.62, 0.327) flat_halls::parcels_by_the_wall;
    /// A folded pram and a small scooter.
    PramByTheWall "pram-by-the-wall" (0.723, 0.864, 0.42) flat_halls::pram_by_the_wall;
    /// A narrow table under a mirror.
    HallTableAndMirror "hall-table-and-mirror" (0.84, 1.81, 0.268) flat_halls::hall_table_and_mirror;
    /// Umbrellas in a tall pot.
    UmbrellasInAPot "umbrellas-in-a-pot" (0.327, 0.927, 0.324) flat_halls::umbrellas_in_a_pot;
    /// A tall plant in a square pot.
    TallPlantForAHall "tall-plant-for-a-hall" (0.471, 1.55, 0.32) flat_halls::tall_plant_for_a_hall;
    /// A mop, a bucket and a sign for wet floors.
    BucketAndFloorSign "bucket-and-floor-sign" (0.78, 1.3, 0.28) flat_halls::bucket_and_floor_sign;
    /// A fire hose and a bell in a red case.
    FireHoseInACase "fire-hose-in-a-case" (0.62, 1.68, 0.26) flat_halls::fire_hose_in_a_case;
    /// A round lamp close to the ceiling.
    RoundLampOnTheCeiling "round-lamp-on-the-ceiling" (0.408, 0.125, 0.408) ceiling_lamps::round_lamp_on_the_ceiling;
    /// Three globes on a brass arm.
    LampWithThreeGlobes "lamp-with-three-globes" (0.499, 0.43, 0.454) ceiling_lamps::lamp_with_three_globes;
    /// A fan with a lamp under it.
    CeilingFanWithALamp "ceiling-fan-with-a-lamp" (1.09, 0.37, 1.04) ceiling_lamps::ceiling_fan_with_a_lamp;
    /// A long tube in a white tray.
    LongTubeLamp "long-tube-lamp" (1.2, 0.09, 0.2) ceiling_lamps::long_tube_lamp;
    /// Two tubes behind a wire guard.
    TwoTubesInACage "two-tubes-in-a-cage" (1.2, 0.119, 0.3) ceiling_lamps::two_tubes_in_a_cage;
    /// A chandelier of crystal and candles.
    CrystalChandelier "crystal-chandelier" (0.579, 0.65, 0.582) ceiling_lamps::crystal_chandelier;
    /// An iron ring with candles on chains.
    IronRingOfCandles "iron-ring-of-candles" (0.738, 0.496, 0.739) ceiling_lamps::iron_ring_of_candles;
    /// A wide tin shade on a cord.
    BigTinShade "big-tin-shade" (0.44, 0.46, 0.44) ceiling_lamps::big_tin_shade;
    /// Three small shades on a bar.
    RowOfSmallShades "row-of-small-shades" (0.84, 0.44, 0.195) ceiling_lamps::row_of_small_shades;
    /// A lamp of woven cane.
    WickerLamp "wicker-lamp" (0.456, 0.488, 0.456) ceiling_lamps::wicker_lamp;
    /// A shade of coloured glass.
    ColouredGlassLamp "coloured-glass-lamp" (0.492, 0.445, 0.492) ceiling_lamps::coloured_glass_lamp;
    /// Small lamps on a rail.
    RowOfSpotlights "row-of-spotlights" (1.2, 0.192, 0.164) ceiling_lamps::row_of_spotlights;
    /// A flat square lamp for offices.
    SquareOfLight "square-of-light" (0.62, 0.042, 0.62) ceiling_lamps::square_of_light;
    /// Bulbs at the ends of many arms.
    StarOfBulbs "star-of-bulbs" (0.44, 0.44, 0.45) ceiling_lamps::star_of_bulbs;
    /// A lantern of glass and iron.
    LanternOnAChain "lantern-on-a-chain" (0.3, 0.52, 0.3) ceiling_lamps::lantern_on_a_chain;
    /// A wide drum of cloth with a lamp in it.
    DrumOfCloth "drum-of-cloth" (0.514, 0.462, 0.514) ceiling_lamps::drum_of_cloth;
    /// One bulb on a cord.
    BareBulbOnACord "bare-bulb-on-a-cord" (0.078, 0.432, 0.079) ceiling_lamps::bare_bulb_on_a_cord;
    /// A lamp of paper petals.
    PetalsOfPaper "petals-of-paper" (0.448, 0.468, 0.45) ceiling_lamps::petals_of_paper;
    /// A wide pipe of air with its grilles.
    RoundAirPipe "round-air-pipe" (2.4, 0.445, 0.34) ceiling_things::round_air_pipe;
    /// A square outlet for cool air.
    AirOutletInTheCeiling "air-outlet-in-the-ceiling" (0.8, 0.065, 0.8) ceiling_things::air_outlet_in_the_ceiling;
    /// A smoke alarm and a sprinkler.
    SmokeAlarmAndSprinkler "smoke-alarm-and-sprinkler" (0.388, 0.065, 0.15) ceiling_things::smoke_alarm_and_sprinkler;
    /// A sign that says SALE on two wires.
    SignOnTwoWires "sign-on-two-wires" (1.0, 0.42, 0.024) ceiling_things::sign_on_two_wires;
    /// Paper stars on threads.
    PaperStarsOnThreads "paper-stars-on-threads" (0.943, 0.49, 0.03) ceiling_things::paper_stars_on_threads;
    /// Balloons that float at the ceiling.
    BalloonsAtTheCeiling "balloons-at-the-ceiling" (0.733, 0.798, 0.502) ceiling_things::balloons_at_the_ceiling;
    /// Cans, leaves and bottles the rain washed in.
    WashedUpRubbish "washed-up-rubbish" (1.02, 0.247, 0.695) down_the_drain::washed_up_rubbish;
    /// A shopping cart that lies on its side.
    CartInTheDrain "cart-in-the-drain" (0.789, 0.584, 0.942) down_the_drain::cart_in_the_drain;
    /// Somebody's blanket, candles and a book.
    CandlesByABlanket "candles-by-a-blanket" (1.0, 0.152, 0.634) down_the_drain::candles_by_a_blanket;
    /// Roots that grew in through the wall.
    RootsFromAbove "roots-from-above" (0.998, 1.36, 0.196) down_the_drain::roots_from_above;
    /// A fish sprayed on the concrete.
    FishPaintedOnTheWall "fish-painted-on-the-wall" (0.861, 0.58, 0.015) down_the_drain::fish_painted_on_the_wall;
    /// A name sprayed in bright letters.
    NameOnTheWall "name-on-the-wall" (0.977, 0.635, 0.004) down_the_drain::name_on_the_wall;
    /// A rusty pipe with a wheel to shut it.
    PipeWithAWheel "pipe-with-a-wheel" (0.3, 1.5, 0.343) down_the_drain::pipe_with_a_wheel;
    /// Two rats by a heap of paper.
    RatsNestInAPipe "rats-nest-in-a-pipe" (0.662, 0.24, 0.623) down_the_drain::rats_nest_in_a_pipe;
    /// Pale mushrooms in a damp corner.
    MushroomsInTheDamp "mushrooms-in-the-damp" (0.453, 0.184, 0.325) down_the_drain::mushrooms_in_the_damp;
    /// A wet skateboard and one shoe.
    SkateboardSomebodyLost "skateboard-somebody-lost" (0.744, 0.199, 0.43) down_the_drain::skateboard_somebody_lost;
    /// Papers in a tray of three levels.
    FilesInATray "files-in-a-tray" (0.25, 0.185, 0.32) desk_tops::files_in_a_tray;
    /// A calendar that stands on a desk.
    CalendarOnADesk "calendar-on-a-desk" (0.2, 0.16, 0.08) desk_tops::calendar_on_a_desk;
    /// A machine for sums with a strip of paper.
    AddingMachine "adding-machine" (0.2, 0.17, 0.25) desk_tops::adding_machine;
    /// A stapler, tape and paper clips.
    StaplerAndClips "stapler-and-clips" (0.266, 0.082, 0.175) desk_tops::stapler_and_clips;
    /// A small fan that turns on a desk.
    SmallFanOnADesk "small-fan-on-a-desk" (0.208, 0.302, 0.16) desk_tops::small_fan_on_a_desk;
    /// Coffee in a paper cup and a bun.
    CoffeeToGoAndABun "coffee-to-go-and-a-bun" (0.243, 0.124, 0.16) desk_tops::coffee_to_go_and_a_bun;
    /// A bowl of sweets for whoever comes.
    BowlOfSweets "bowl-of-sweets" (0.2, 0.07, 0.197) desk_tops::bowl_of_sweets;
    /// A small plant in an old mug.
    SmallPlantInAMug "small-plant-in-a-mug" (0.139, 0.17, 0.115) desk_tops::small_plant_in_a_mug;
    /// A leaning tower of files.
    TowerOfFiles "tower-of-files" (0.295, 0.268, 0.354) desk_tops::tower_of_files;
    /// A book of stamps and a magnifying glass.
    MagnifierAndStamps "magnifier-and-stamps" (0.41, 0.035, 0.305) desk_tops::magnifier_and_stamps;
    /// An old telephone with a dial.
    TelephoneWithACord "telephone-with-a-cord" (0.264, 0.138, 0.2) desk_tops::telephone_with_a_cord;
    /// A cash box, coins and a spike of receipts.
    CashBoxAndReceipts "cash-box-and-receipts" (0.344, 0.13, 0.189) desk_tops::cash_box_and_receipts;
    /// Salt, pepper and napkins.
    SaltPepperAndNapkins "salt-pepper-and-napkins" (0.239, 0.14, 0.088) table_tops::salt_pepper_and_napkins;
    /// A cake on a stand with a slice out.
    CakeOnAStand "cake-on-a-stand" (0.3, 0.255, 0.3) table_tops::cake_on_a_stand;
    /// Warm rolls in a basket with a cloth.
    BasketOfRolls "basket-of-rolls" (0.33, 0.175, 0.33) table_tops::basket_of_rolls;
    /// A pot of melted cheese and bread on forks.
    PotOfMeltedCheese "pot-of-melted-cheese" (0.353, 0.297, 0.262) table_tops::pot_of_melted_cheese;
    /// Sushi on a board with sticks.
    SushiOnABoard "sushi-on-a-board" (0.375, 0.059, 0.225) table_tops::sushi_on_a_board;
    /// A lidded bowl of soup with a ladle.
    PotOfSoupWithALadle "pot-of-soup-with-a-ladle" (0.335, 0.255, 0.26) table_tops::pot_of_soup_with_a_ladle;
    /// Flowers that float in a low bowl.
    FlowersInALowBowl "flowers-in-a-low-bowl" (0.28, 0.057, 0.28) table_tops::flowers_in_a_low_bowl;
    /// A pizza in its box with slices gone.
    HalfEatenPizza "half-eaten-pizza" (0.36, 0.36, 0.415) table_tops::half_eaten_pizza;
    /// A house built of playing cards.
    HouseOfCards "house-of-cards" (0.306, 0.244, 0.134) table_tops::house_of_cards;
    /// Wool and needles in a basket.
    KnittingInABasket "knitting-in-a-basket" (0.29, 0.242, 0.296) table_tops::knitting_in_a_basket;
    /// Two remotes, glasses and a bowl of popcorn.
    RemoteAndGlasses "remote-and-glasses" (0.362, 0.1, 0.241) table_tops::remote_and_glasses;
    /// Three seats joined on one beam.
    RowOfJoinedSeats "row-of-joined-seats" (1.73, 0.918, 0.58) hall_seats::row_of_joined_seats;
    /// A long buttoned bench of leather.
    ButtonedBench "buttoned-bench" (1.7, 0.464, 0.56) hall_seats::buttoned_bench;
    /// A chair shaped like an egg.
    ChairLikeAnEgg "chair-like-an-egg" (0.903, 1.27, 0.735) hall_seats::chair_like_an_egg;
    /// An armchair with its own lamp.
    ChairWithAReadingLamp "chair-with-a-reading-lamp" (1.2, 1.53, 0.72) hall_seats::chair_with_a_reading_lamp;
    /// Two high-backed seats with a table.
    HighBackedPair "high-backed-pair" (1.96, 1.39, 0.875) hall_seats::high_backed_pair;
    /// Three beanbags round a low table.
    BeanbagsInARing "beanbags-in-a-ring" (1.72, 0.63, 1.3) hall_seats::beanbags_in_a_ring;
    /// A tall carved chair with a red seat.
    BishopsChair "bishops-chair" (0.73, 1.9, 0.625) hall_seats::bishops_chair;
    /// A bench with towels and bottles.
    GymBenchWithTowels "gym-bench-with-towels" (1.5, 0.66, 0.42) hall_seats::gym_bench_with_towels;
    /// A seat for two who face each other.
    LoveSeatInVelvet "love-seat-in-velvet" (1.46, 0.91, 0.7) hall_seats::love_seat_in_velvet;
    /// Two chairs under drying hoods.
    ChairsUnderHoods "chairs-under-hoods" (1.48, 1.74, 0.639) hall_seats::chairs_under_hoods;
    /// Two deep chairs for a crew at rest.
    CrewRecliners "crew-recliners" (1.74, 1.09, 1.13) hall_seats::crew_recliners;
    /// Two stools at a tall desk.
    StoolsAtATallDesk "stools-at-a-tall-desk" (1.5, 1.4, 0.87) hall_seats::stools_at_a_tall_desk;
    /// A model of a spine on a stand.
    ModelOfASpine "model-of-a-spine" (0.378, 1.59, 0.36) hall_more::model_of_a_spine;
    /// A stand with gel for clean hands.
    HandGelStand "hand-gel-stand" (0.36, 1.64, 0.36) hall_more::hand_gel_stand;
    /// A low table of toys for those who wait.
    ToysForThoseWhoWait "toys-for-those-who-wait" (1.37, 0.861, 0.6) hall_more::toys_for_those_who_wait;
    /// A volcano for the science fair.
    SmallVolcano "small-volcano" (1.1, 1.3, 0.6) hall_more::small_volcano;
    /// A box of things that somebody lost.
    LostAndFoundBox "lost-and-found-box" (0.8, 0.851, 0.512) hall_more::lost_and_found_box;
    /// Drums, bells and a xylophone.
    CornerForMusic "corner-for-music" (1.54, 0.96, 0.44) hall_more::corner_for_music;
    /// A great bunch of flowers on a pillar.
    FlowersOnAPillar "flowers-on-a-pillar" (0.685, 1.62, 0.533) hall_more::flowers_on_a_pillar;
    /// Two banners on brass poles.
    BannersByTheAltar "banners-by-the-altar" (1.24, 2.12, 0.32) hall_more::banners_by_the_altar;
    /// A box with a slot for coins.
    BoxForOfferings "box-for-offerings" (0.36, 1.14, 0.34) hall_more::box_for_offerings;
    /// A board full of coloured notes.
    BoardOfColouredNotes "board-of-coloured-notes" (1.45, 1.76, 0.5) hall_work::board_of_coloured_notes;
    /// A cupboard with coffee and cups.
    CornerWithCoffee "corner-with-coffee" (1.24, 1.46, 0.552) hall_work::corner_with_coffee;
    /// A desk before a wall of screens.
    WallOfScreensToWatch "wall-of-screens-to-watch" (1.5, 1.8, 0.635) hall_work::wall_of_screens_to_watch;
    /// A counter where parcels are weighed.
    ScalesAndParcels "scales-and-parcels" (1.36, 1.22, 0.62) hall_work::scales_and_parcels;
    /// A machine that gives ice.
    MakerOfIce "maker-of-ice" (0.7, 1.56, 0.71) hall_work::maker_of_ice;
    /// A hairdresser's trolley of colours.
    TrolleyOfColours "trolley-of-colours" (0.4, 0.983, 0.36) hall_work::trolley_of_colours;
    /// A mirror with bulbs round it and a shelf.
    MirrorWithBulbs "mirror-with-bulbs" (1.0, 1.82, 0.35) hall_work::mirror_with_bulbs;
    /// Wooden bars on a wall to climb.
    BarsToClimb "bars-to-climb" (1.06, 2.4, 0.64) hall_work::bars_to_climb;
    /// Breathing masks and hoses on hooks.
    MasksAndHosesOnAWall "masks-and-hoses-on-a-wall" (1.3, 1.7, 0.275) hall_work::masks_and_hoses_on_a_wall;
    /// An old bicycle with one great wheel.
    BicycleWithAGreatWheel "bicycle-with-a-great-wheel" (1.9, 1.65, 0.7) hall_shows::bicycle_with_a_great_wheel;
    /// A machine as large as a cupboard.
    FirstComputers "first-computers" (1.96, 1.8, 0.96) hall_shows::first_computers;
    /// A bronze cat from long ago.
    CatOfBronze "cat-of-bronze" (0.5, 1.6, 0.5) hall_shows::cat_of_bronze;
    /// Carved masks on a wall.
    WallOfMasks "wall-of-masks" (1.7, 1.8, 0.265) hall_shows::wall_of_masks;
    /// A picture of small stones from long ago.
    FloorOfSmallStones "floor-of-small-stones" (1.5, 1.7, 0.3) hall_shows::floor_of_small_stones;
    /// A wheel for spinning wool.
    WheelForSpinning "wheel-for-spinning" (1.44, 1.4, 0.401) hall_shows::wheel_for_spinning;
    /// An old record player with a great horn.
    PlayerWithAGreatHorn "player-with-a-great-horn" (0.584, 1.58, 0.635) hall_shows::player_with_a_great_horn;
    /// Crystals in a dark case.
    StonesThatGlow "stones-that-glow" (1.1, 1.58, 0.6) hall_shows::stones_that_glow;
    /// The eggs of a dinosaur in their nest.
    NestOfGreatEggs "nest-of-great-eggs" (1.3, 0.72, 1.0) hall_shows::nest_of_great_eggs;
    /// Keys and letters for every room of a hotel.
    WallOfKeysAndLetters "wall-of-keys-and-letters" (1.34, 1.83, 0.24) hall_shows::wall_of_keys_and_letters;
    /// A small tent with cushions to read in.
    TentForReading "tent-for-reading" (1.3, 1.97, 1.3) hall_shows::tent_for_reading;
    /// Newspapers that hang from sticks.
    NewspapersOnSticks "newspapers-on-sticks" (0.97, 1.32, 0.5) hall_shows::newspapers_on_sticks;
    /// A tall desk with forms and pens on chains.
    DeskForForms "desk-for-forms" (1.1, 1.34, 0.465) hall_shows::desk_for_forms;
    /// A map of the town with lamps that show a fire.
    MapWithSmallLamps "map-with-small-lamps" (1.5, 1.7, 0.28) hall_shows::map_with_small_lamps;
    /// A mirror with a bar to dance at.
    WallOfMirrorsWithABar "wall-of-mirrors-with-a-bar" (2.06, 2.15, 0.325) hall_shows::wall_of_mirrors_with_a_bar;
    /// A table of bells to ring by hand.
    BellsToRingByHand "bells-to-ring-by-hand" (1.56, 1.04, 0.52) hall_shows::bells_to_ring_by_hand;
    /// A heavy ball that swings in a ring of pins.
    BallOnALongWire "ball-on-a-long-wire" (1.2, 2.26, 1.2) hall_shows::ball_on_a_long_wire;
    /// A frame full of living plants.
    WallOfLivingPlants "wall-of-living-plants" (1.54, 2.01, 0.252) hall_shows::wall_of_living_plants;
    /// Combs, brushes and scissors in order.
    CombsAndScissorsOnAWall "combs-and-scissors-on-a-wall" (1.04, 1.5, 0.23) hall_shows::combs_and_scissors_on_a_wall;
    /// A trolley of towels and slippers.
    TowerOfHotelTowels "tower-of-hotel-towels" (0.84, 1.58, 0.5) hall_shows::tower_of_hotel_towels;
    /// Gherkins in a jar.
    GherkinsInAJar "gherkins-in-a-jar" (0.106, 0.168, 0.105) shelf_food::gherkins_in_a_jar;
    /// Small jars of baby food.
    BabyFoodJars "baby-food-jars" (0.215, 0.154, 0.066) shelf_food::baby_food_jars;
    /// A bag of frozen peas.
    BagOfFrozenPeas "bag-of-frozen-peas" (0.2, 0.24, 0.086) shelf_food::bag_of_frozen_peas;
    /// A round tin of biscuits with its lid off.
    TinOfBiscuits "tin-of-biscuits" (0.226, 0.23, 0.24) shelf_food::tin_of_biscuits;
    /// A jar of peanut butter.
    PeanutButter "peanut-butter" (0.089, 0.135, 0.092) shelf_food::peanut_butter;
    /// Flat bread in a bag.
    StackOfTortillas "stack-of-tortillas" (0.205, 0.07, 0.237) shelf_food::stack_of_tortillas;
    /// Cups of noodles to pour water on.
    CupsOfNoodles "cups-of-noodles" (0.206, 0.227, 0.097) shelf_food::cups_of_noodles;
    /// An open box of chocolates.
    BoxOfChocolates "box-of-chocolates" (0.26, 0.2, 0.22) shelf_food::box_of_chocolates;
    /// Mushrooms in a small box.
    MushroomsInABox "mushrooms-in-a-box" (0.25, 0.085, 0.25) shelf_food::mushrooms_in_a_box;
    /// Half a melon in film.
    HalfAMelon "half-a-melon" (0.18, 0.169, 0.138) shelf_food::half_a_melon;
    /// A tray of cinnamon rolls.
    CinnamonRolls "cinnamon-rolls" (0.28, 0.064, 0.2) shelf_food::cinnamon_rolls;
    /// A bag of food for a dog.
    BagOfPetFood "bag-of-pet-food" (0.24, 0.34, 0.125) shelf_food::bag_of_pet_food;
    /// A bunch of radishes with their leaves.
    BunchOfRadishes "bunch-of-radishes" (0.166, 0.111, 0.339) shelf_food::bunch_of_radishes;
    /// Tall tins of an energy drink.
    EnergyDrinks "energy-drinks" (0.178, 0.166, 0.118) shelf_food::energy_drinks;
    /// Soap for dishes with sponges.
    SoapAndSponges "soap-and-sponges" (0.21, 0.22, 0.07) shelf_goods::soap_and_sponges;
    /// A pack of nappies.
    PackOfNappies "pack-of-nappies" (0.3, 0.286, 0.189) shelf_goods::pack_of_nappies;
    /// Rolls of tape in several colours.
    RollsOfTape "rolls-of-tape" (0.289, 0.132, 0.089) shelf_goods::rolls_of_tape;
    /// Padlocks and their keys.
    PadlocksOnACard "padlocks-on-a-card" (0.22, 0.24, 0.036) shelf_goods::padlocks_on_a_card;
    /// Goggles and a cap for swimming.
    GogglesAndCap "goggles-and-cap" (0.21, 0.2, 0.219) shelf_goods::goggles_and_cap;
    /// Steel flasks for water.
    WaterFlasks "water-flasks" (0.253, 0.311, 0.073) shelf_goods::water_flasks;
    /// Balls of wool.
    BallsOfWool "balls-of-wool" (0.31, 0.185, 0.13) shelf_goods::balls_of_wool;
    /// A box of thread, buttons and scissors.
    BoxForSewing "box-for-sewing" (0.26, 0.23, 0.24) shelf_goods::box_for_sewing;
    /// Folded towels in a stack.
    StackOfTowels "stack-of-towels" (0.3, 0.3, 0.242) shelf_goods::stack_of_towels;
    /// Belts rolled up.
    BeltsInRolls "belts-in-rolls" (0.287, 0.04, 0.093) shelf_goods::belts_in_rolls;
    /// A backpack for school.
    SchoolBackpack "school-backpack" (0.28, 0.393, 0.261) shelf_goods::school_backpack;
    /// A box of bricks with a picture of a house.
    KitOfBricks "kit-of-bricks" (0.32, 0.24, 0.08) shelf_goods::kit_of_bricks;
    /// A jar of glass marbles.
    JarOfMarbles "jar-of-marbles" (0.108, 0.168, 0.108) shelf_goods::jar_of_marbles;
    /// A pair of two-way radios.
    TwoWayRadios "two-way-radios" (0.157, 0.22, 0.032) shelf_goods::two_way_radios;
    /// A round speaker that answers.
    TalkingSpeaker "talking-speaker" (0.114, 0.159, 0.11) shelf_goods::talking_speaker;
    /// A rope, a ball and a rubber bone.
    ToysForADog "toys-for-a-dog" (0.249, 0.07, 0.163) shelf_goods::toys_for_a_dog;
    /// A bottle that sprays leaves.
    CanToWaterWith "can-to-water-with" (0.098, 0.23, 0.13) shelf_goods::can_to_water_with;
    /// A new pillow in a bag.
    PillowInABag "pillow-in-a-bag" (0.42, 0.346, 0.166) shelf_goods::pillow_in_a_bag;
    /// A child's bed shaped like a car.
    BedLikeACar "bed-like-a-car" (1.07, 0.865, 1.96) child_rooms::bed_like_a_car;
    /// A den of blankets over two chairs.
    HouseOfBlankets "house-of-blankets" (1.76, 0.93, 1.0) child_rooms::house_of_blankets;
    /// A small table and two chairs to draw at.
    SmallDeskWithCrayons "small-desk-with-crayons" (1.49, 0.661, 0.54) child_rooms::small_desk_with_crayons;
    /// A shelf with a row of dolls.
    ShelfOfSmallDolls "shelf-of-small-dolls" (1.0, 0.9, 0.26) child_rooms::shelf_of_small_dolls;
    /// A giraffe on the wall to measure how tall one is.
    LadderOfGrowing "ladder-of-growing" (0.28, 1.73, 0.064) child_rooms::ladder_of_growing;
    /// A basket full of soft toys.
    BasketOfSoftToys "basket-of-soft-toys" (0.54, 0.695, 0.54) child_rooms::basket_of_soft_toys;
    /// A lamp shaped like the moon.
    LampLikeAMoon "lamp-like-a-moon" (0.257, 0.33, 0.267) child_rooms::lamp_like_a_moon;
    /// Drawings hung on a string.
    WallOfDrawings "wall-of-drawings" (1.43, 0.429, 0.03) child_rooms::wall_of_drawings;
    /// A small wall to climb with a mat.
    ClimbingWallForARoom "climbing-wall-for-a-room" (1.3, 2.0, 0.725) child_rooms::climbing_wall_for_a_room;
    /// A chest with a cushion on it.
    ChestAtTheFootOfABed "chest-at-the-foot-of-a-bed" (1.1, 0.62, 0.451) home_pieces::chest_at_the_foot_of_a_bed;
    /// A tall cupboard with a ladder.
    TallCupboardOfBooks "tall-cupboard-of-books" (1.5, 2.1, 0.606) home_pieces::tall_cupboard_of_books;
    /// A low cupboard with records and a player.
    CornerForARecordPlayer "corner-for-a-record-player" (1.2, 0.91, 0.38) home_pieces::corner_for_a_record_player;
    /// A small table with a puzzle half done.
    TableForAPuzzle "table-for-a-puzzle" (0.8, 0.571, 0.8) home_pieces::table_for_a_puzzle;
    /// A chair with a heap of clothes on it.
    ChairHeapedWithClothes "chair-heaped-with-clothes" (0.44, 0.97, 0.51) home_pieces::chair_heaped_with_clothes;
    /// A glass cabinet with small treasures.
    CabinetOfCuriosities "cabinet-of-curiosities" (0.86, 1.76, 0.4) home_pieces::cabinet_of_curiosities;
    /// A table to iron and sew at.
    FoldingTableWithAMachine "folding-table-with-a-machine" (1.2, 1.12, 0.57) home_pieces::folding_table_with_a_machine;
    /// A trough of plants for a room.
    BathOfPlants "bath-of-plants" (1.13, 1.03, 0.3) home_pieces::bath_of_plants;
    /// A cart with a board top and baskets.
    KitchenCart "kitchen-cart" (0.89, 0.989, 0.48) home_pieces::kitchen_cart;
    /// A small sofa for a dog, and a dog asleep.
    SofaForADog "sofa-for-a-dog" (0.88, 0.39, 0.58) home_pieces::sofa_for_a_dog;
    /// A ladder that holds towels.
    LadderWithTowels "ladder-with-towels" (0.478, 1.71, 0.378) home_pieces::ladder_with_towels;
    /// Painted plates on a wall.
    GalleryOfSmallPlates "gallery-of-small-plates" (0.94, 0.65, 0.027) home_pieces::gallery_of_small_plates;
    /// An easel, a stool and tubes of paint.
    PaintingByTheWindow "painting-by-the-window" (1.1, 1.61, 0.599) home_pieces::painting_by_the_window;
    /// Bottles and glasses held on a wall.
    WineAndGlassesOnAWall "wine-and-glasses-on-a-wall" (0.9, 0.7, 0.314) home_pieces::wine_and_glasses_on_a_wall;
    // The tenth library.
    /// A wall of wire cages full of rock.
    CagesOfRock "cages-of-rock" (3.08, 1.62, 0.798) slope_roads::cages_of_rock;
    /// A wall of crossed beams that holds a slope.
    TimberCribWall "timber-crib-wall" (3.0, 1.84, 1.15) slope_roads::timber_crib_wall;
    /// A net of steel that catches falling rocks.
    RockFallNet "rock-fall-net" (4.62, 2.61, 1.42) slope_roads::rock_fall_net;
    /// Three white posts at the edge of a road.
    WhiteRoadPosts "white-road-posts" (2.85, 0.95, 0.254) slope_roads::white_road_posts;
    /// A sign that warns of falling rocks.
    FallingRocksSign "falling-rocks-sign" (1.06, 2.88, 0.18) slope_roads::falling_rocks_sign;
    /// Sandbags that lead rain past a house.
    SandbagChannel "sandbag-channel" (1.84, 0.53, 3.62) slope_roads::sandbag_channel;
    /// A slope under a blue sheet and sandbags.
    CoveredSlope "covered-slope" (3.27, 1.41, 3.0) slope_roads::covered_slope;
    /// A ribbed pipe that brings water down.
    PipeDownASlope "pipe-down-a-slope" (1.21, 2.2, 3.94) slope_roads::pipe_down_a_slope;
    /// Steps cut into a slope, held by logs.
    UphillStepsOfLogs "uphill-steps-of-logs" (1.78, 2.14, 2.72) slope_roads::uphill_steps_of_logs;
    /// A large green tank of water on a hill.
    TankOnAHill "tank-on-a-hill" (6.2, 4.3, 6.31) hill_watch::tank_on_a_hill;
    /// A high hut to watch for fires from.
    FireLookout "fire-lookout" (4.6, 9.03, 4.6) hill_watch::fire_lookout;
    /// A siren that warns a whole canyon.
    SirenOnAPole "siren-on-a-pole" (1.37, 6.91, 1.29) hill_watch::siren_on_a_pole;
    /// A sign that shows the way out in a fire.
    WayOutInAFireSign "way-out-in-a-fire-sign" (0.96, 2.5, 0.092) hill_watch::way_out_in_a_fire_sign;
    /// A red box with spades and beaters.
    BoxOfFireTools "box-of-fire-tools" (1.54, 2.06, 0.586) hill_watch::box_of_fire_tools;
    /// An open tank that helicopters fill up from.
    TankForHelicopters "tank-for-helicopters" (6.99, 1.36, 5.31) hill_watch::tank_for_helicopters;
    /// Dry bushes cut and heaped up.
    HeapOfCutBrush "heap-of-cut-brush" (2.07, 0.961, 2.15) hill_watch::heap_of_cut_brush;
    /// A machine that turns branches into chips.
    WoodChipper "wood-chipper" (1.5, 2.61, 3.91) hill_watch::wood_chipper;
    /// A tall mast with aerials and a red lamp.
    RadioMast "radio-mast" (1.62, 11.6, 1.6) hilltops::radio_mast;
    /// A small hut with dishes and a fence.
    HutForAMast "hut-for-a-mast" (3.2, 3.56, 2.6) hilltops::hut_for_a_mast;
    /// Instruments that measure the weather.
    WeatherStation "weather-station" (1.35, 3.05, 1.34) hilltops::weather_station;
    /// A nodding pump over an oil well.
    OilPump "oil-pump" (1.98, 3.99, 6.17) hilltops::oil_pump;
    /// Valves on top of an oil well.
    WellHead "well-head" (1.48, 1.96, 1.3) hilltops::well_head;
    /// A large solar panel that turns to the sun.
    SunFollowingPanels "sun-following-panels" (3.96, 3.44, 1.98) hilltops::sun_following_panels;
    /// A wind turbine for one house.
    SmallWindTurbine "small-wind-turbine" (2.63, 7.28, 2.05) hilltops::small_wind_turbine;
    /// A heap of stones with a mark of the height.
    StoneOfTheSummit "stone-of-the-summit" (1.48, 1.57, 1.59) hilltops::stone_of_the_summit;
    /// A small round house to watch the stars from.
    DomeForStars "dome-for-stars" (4.0, 4.2, 4.2) hilltops::dome_for_stars;
    /// A flat rock with holes worn by grinding acorns.
    StoneWithGrindingHoles "stone-with-grinding-holes" (2.82, 0.729, 2.57) canyon_finds::stone_with_grinding_holes;
    /// A trickle of water that falls over rocks.
    WaterOverRocks "water-over-rocks" (3.62, 2.53, 3.61) canyon_finds::water_over_rocks;
    /// A sign that says to look out for snakes.
    SnakeWarningSign "snake-warning-sign" (0.56, 1.61, 0.122) canyon_finds::snake_warning_sign;
    /// A sign that says what to do about big cats.
    BigCatSign "big-cat-sign" (1.15, 1.93, 0.3) canyon_finds::big_cat_sign;
    /// A hole in a bank where coyotes live.
    CoyoteDen "coyote-den" (2.46, 1.02, 3.02) canyon_finds::coyote_den;
    /// A bleached skull with antlers on a stone.
    BleachedSkull "bleached-skull" (0.919, 1.21, 0.708) canyon_finds::bleached_skull;
    /// A black tree that a fire left.
    BurntTree "burnt-tree" (1.88, 3.9, 2.18) canyon_finds::burnt_tree;
    /// A bent tree with a swing on a rope.
    RopeSwingTree "rope-swing-tree" (4.29, 4.42, 1.81) canyon_finds::rope_swing_tree;
    /// A fallen oak that one can walk over a stream on.
    FallenOakOverAStream "fallen-oak-over-a-stream" (5.26, 1.61, 2.97) canyon_finds::fallen_oak_over_a_stream;
    /// Tall yellow mustard in flower.
    WildMustard "wild-mustard" (1.58, 1.49, 1.7) hill_plants::wild_mustard;
    /// Blue lupins in a patch.
    BlueLupins "blue-lupins" (1.39, 0.814, 1.38) hill_plants::blue_lupins;
    /// A bush of orange monkey flowers.
    StickyMonkeyFlowers "sticky-monkey-flowers" (1.12, 0.783, 1.07) hill_plants::sticky_monkey_flowers;
    /// A toyon bush heavy with red berries.
    ToyonWithBerries "toyon-with-berries" (1.77, 2.12, 1.7) hill_plants::toyon_with_berries;
    /// Buckwheat with round heads of dry flowers.
    WildBuckwheat "wild-buckwheat" (1.23, 0.743, 1.25) hill_plants::wild_buckwheat;
    /// A grey green bush of the dry hills.
    CoyoteBrush "coyote-brush" (1.8, 1.26, 1.61) hill_plants::coyote_brush;
    /// Tall golden grass of summer.
    TallDryGrass "tall-dry-grass" (1.59, 1.17, 1.63) hill_plants::tall_dry_grass;
    /// A vine with spiny fruit that climbs a dead bush.
    WildCucumberVine "wild-cucumber-vine" (1.54, 1.19, 1.7) hill_plants::wild_cucumber_vine;
    /// A young oak in a guard tube.
    OakSeedlingInATube "oak-seedling-in-a-tube" (0.8, 1.23, 0.8) hill_plants::oak_seedling_in_a_tube;
    /// A narrow bridge of logs with a rail.
    BridgeOfLogs "bridge-of-logs" (1.4, 1.5, 4.2) hill_walks::bridge_of_logs;
    /// A box on a post with a book to sign.
    BoxWithAVisitorsBook "box-with-a-visitors-book" (0.56, 1.63, 0.403) hill_walks::box_with_a_visitors_book;
    /// A large pair of glasses to look at the view with.
    LookerForACoin "looker-for-a-coin" (0.6, 1.61, 0.648) hill_walks::looker_for_a_coin;
    /// Steps of rough stone up a bank.
    StepsOfRoughStone "steps-of-rough-stone" (2.17, 1.27, 2.13) hill_walks::steps_of_rough_stone;
    /// A great boulder with chalk marks and a mat.
    BoulderWithChalkMarks "boulder-with-chalk-marks" (3.3, 2.42, 3.37) hill_walks::boulder_with_chalk_marks;
    /// A ramp of boards for mountain bikes.
    JumpForMountainBikes "jump-for-mountain-bikes" (1.71, 0.925, 4.51) hill_walks::jump_for_mountain_bikes;
    /// A steel gate across a fire road.
    CanyonGate "canyon-gate" (4.28, 1.35, 0.27) hill_walks::canyon_gate;
    /// Flat stones to rest on round a cold fire.
    RestingStones "resting-stones" (2.96, 0.489, 2.9) hill_walks::resting_stones;
    /// A bronze model of the hills on a stone.
    MapCastInBronze "map-cast-in-bronze" (1.21, 0.995, 0.917) hill_walks::map_cast_in_bronze;
    /// A low fountain of tiles in the form of a star.
    TiledStarFountain "tiled-star-fountain" (2.2, 1.35, 2.2) court_things::tiled_star_fountain;
    /// A bench of plaster and painted tiles.
    TiledBench "tiled-bench" (2.06, 1.45, 0.72) court_things::tiled_bench;
    /// A great clay jar with a plant that hangs over.
    GreatOilJar "great-oil-jar" (1.4, 1.43, 1.32) court_things::great_oil_jar;
    /// Pots of flowers on three steps.
    FlowerPotsOnStairs "flower-pots-on-stairs" (1.6, 1.2, 1.03) court_things::flower_pots_on_stairs;
    /// A tree of iron with candles in glasses.
    IronCandleTree "iron-candle-tree" (0.976, 1.58, 0.978) court_things::iron_candle_tree;
    /// An arch of plaster under bougainvillea.
    ArchOfPaperFlowers "arch-of-paper-flowers" (2.44, 3.27, 0.85) court_things::arch_of_paper_flowers;
    /// An old well with a wheel and a bucket.
    WellWithAWheel "well-with-a-wheel" (1.56, 2.53, 1.56) court_things::well_with_a_wheel;
    /// A long table laid under a roof of vines.
    LongTableUnderVines "long-table-under-vines" (3.57, 2.76, 2.87) court_things::long_table_under_vines;
    /// A lemon tree in a large blue pot.
    LemonInABluePot "lemon-in-a-blue-pot" (1.12, 2.17, 1.13) court_things::lemon_in_a_blue_pot;
    /// A large corner sofa with a low table.
    CornerSofaOutdoors "corner-sofa-outdoors" (2.52, 0.83, 2.1) yard_rest::corner_sofa_outdoors;
    /// A low table with a fire in its middle.
    TableWithAFlame "table-with-a-flame" (1.5, 0.82, 0.95) yard_rest::table_with_a_flame;
    /// A bench that goes right round a tree.
    BenchRoundATree "bench-round-a-tree" (2.88, 4.32, 2.8) yard_rest::bench_round_a_tree;
    /// Two rocking chairs and a small table.
    PairOfRockers "pair-of-rockers" (2.01, 1.24, 1.05) yard_rest::pair_of_rockers;
    /// A chair of cloth that hangs on a frame.
    HangingChairOnAFrame "hanging-chair-on-a-frame" (1.48, 2.12, 1.56) yard_rest::hanging_chair_on_a_frame;
    /// A wide bed that hangs from a wooden frame.
    BedThatSwings "bed-that-swings" (2.6, 2.36, 1.34) yard_rest::bed_that_swings;
    /// A small iron table with two folding chairs.
    CafePair "cafe-pair" (1.86, 0.988, 0.64) yard_rest::cafe_pair;
    /// A round seat of stone round a fire bowl.
    SunkenSeats "sunken-seats" (4.16, 0.8, 3.73) yard_rest::sunken_seats;
    /// A wide net to lie on over a wooden frame.
    LoungeNetInAFrame "lounge-net-in-a-frame" (2.36, 0.54, 2.26) yard_rest::lounge_net_in_a_frame;
    /// A wall of slate that water runs down.
    WallOfRunningWater "wall-of-running-water" (1.5, 2.09, 0.7) yard_water::wall_of_running_water;
    /// Water that wells out of stacked slate.
    FountainOfStackedSlate "fountain-of-stacked-slate" (1.5, 1.29, 1.47) yard_water::fountain_of_stacked_slate;
    /// A round tub of cold water with steps.
    SmallColdPool "small-cold-pool" (1.8, 1.47, 2.25) yard_water::small_cold_pool;
    /// A slide of air and water for a yard.
    WaterSlideOfAir "water-slide-of-air" (2.35, 3.13, 3.63) yard_water::water_slide_of_air;
    /// Rings that spray water on a soft floor.
    GroundThatSprays "ground-that-sprays" (3.0, 1.52, 3.0) yard_water::ground_that_sprays;
    /// A bamboo that fills with water and tips over.
    BambooThatTips "bamboo-that-tips" (1.36, 1.16, 1.7) yard_water::bamboo_that_tips;
    /// A small pond with lilies and a stone frog.
    PondWithFrogs "pond-with-frogs" (2.74, 1.02, 2.02) yard_water::pond_with_frogs;
    /// A roller with the cover of a pool.
    RollerForAPoolCover "roller-for-a-pool-cover" (3.17, 0.837, 0.86) yard_water::roller_for_a_pool_cover;
    /// The rails one climbs out of a pool by.
    LadderAndRailOfAPool "ladder-and-rail-of-a-pool" (1.84, 0.88, 0.911) yard_water::ladder_and_rail_of_a_pool;
    /// A barrow full of soil with a spade in it.
    BarrowOfSoil "barrow-of-soil" (0.72, 1.46, 1.97) yard_work::barrow_of_soil;
    /// A drum on a frame that turns compost.
    BarrelThatTurnsCompost "barrel-that-turns-compost" (1.1, 1.25, 0.797) yard_work::barrel_that_turns_compost;
    /// Clay pots stacked and tipped over.
    HeapOfClayPots "heap-of-clay-pots" (0.96, 0.64, 0.755) yard_work::heap_of_clay_pots;
    /// A small mower that mows by itself, in its dock.
    MowerThatMowsAlone "mower-that-mows-alone" (0.62, 0.38, 1.06) yard_work::mower_that_mows_alone;
    /// A heap of leaves with a rake in it.
    RakeInTheLeaves "rake-in-the-leaves" (1.9, 1.36, 1.81) yard_work::rake_in_the_leaves;
    /// A garden hose left in rings on the grass.
    HoseInAHeap "hose-in-a-heap" (1.36, 0.1, 1.22) yard_work::hose_in_a_heap;
    /// Berry bushes under a net on hoops.
    BerriesUnderANet "berries-under-a-net" (1.41, 1.16, 2.0) yard_work::berries_under_a_net;
    /// A sieve on legs over a heap of fine soil.
    SieveAndScreenedSoil "sieve-and-screened-soil" (1.2, 1.03, 1.37) yard_work::sieve_and_screened_soil;
    /// A block with an axe in it and split wood.
    BlockAndAxe "block-and-axe" (1.41, 0.992, 1.17) yard_work::block_and_axe;
    /// A small wooden castle for children.
    CastleOfBoards "castle-of-boards" (2.58, 2.8, 2.59) yard_play::castle_of_boards;
    /// A wire between two posts with a seat to ride on.
    WireToRideOn "wire-to-ride-on" (1.49, 2.72, 6.33) yard_play::wire_to_ride_on;
    /// A strap between two posts to balance on.
    StrapToWalkOn "strap-to-walk-on" (1.0, 1.5, 4.72) yard_play::strap_to_walk_on;
    /// A small kitchen for mud pies.
    KitchenForMud "kitchen-for-mud" (1.25, 1.2, 0.531) yard_play::kitchen_for_mud;
    /// A small green with a hole and a flag.
    GreenToPuttOn "green-to-putt-on" (2.46, 1.32, 3.35) yard_play::green_to_putt_on;
    /// A table with water, wheels and cups.
    TableForWaterPlay "table-for-water-play" (1.1, 1.25, 0.72) yard_play::table_for_water_play;
    /// Two small goals with a ball between them.
    RowOfLittleGoals "row-of-little-goals" (1.25, 0.829, 4.05) yard_play::row_of_little_goals;
    /// Poles under climbing beans with a way in.
    TentOfBeans "tent-of-beans" (2.06, 2.16, 1.85) yard_play::tent_of_beans;
    /// A playhouse with a porch and window boxes.
    PlayhouseWithAPorch "playhouse-with-a-porch" (2.02, 1.96, 2.15) yard_play::playhouse_with_a_porch;
    /// Chimes that hang from a tall iron hook.
    ChimesOnAHook "chimes-on-a-hook" (0.508, 1.96, 0.16) yard_pretty::chimes_on_a_hook;
    /// A ball of blue glass on a pillar.
    BallOfBlueGlass "ball-of-blue-glass" (0.735, 1.14, 0.468) yard_pretty::ball_of_blue_glass;
    /// Bright pinwheels that turn in the wind.
    RowOfPinwheels "row-of-pinwheels" (1.5, 0.973, 0.231) yard_pretty::row_of_pinwheels;
    /// A bear cut out of a trunk with a saw.
    BearCutWithASaw "bear-cut-with-a-saw" (0.678, 1.3, 0.675) yard_pretty::bear_cut_with_a_saw;
    /// A tall rooster made of scrap metal.
    RoosterOfScrap "rooster-of-scrap" (0.4, 1.32, 1.24) yard_pretty::rooster_of_scrap;
    /// An old wagon wheel among flowers.
    WheelOfAnOldWagon "wheel-of-an-old-wagon" (1.52, 1.19, 0.431) yard_pretty::wheel_of_an_old_wagon;
    /// An old rowing boat planted with flowers.
    BoatFullOfFlowers "boat-full-of-flowers" (1.53, 0.859, 2.62) yard_pretty::boat_full_of_flowers;
    /// An old bath on feet planted with flowers.
    BathFullOfFlowers "bath-full-of-flowers" (0.78, 0.961, 1.5) yard_pretty::bath_full_of_flowers;
    /// An old painted bicycle with baskets of flowers.
    BicycleWithFlowers "bicycle-with-flowers" (0.533, 1.16, 1.79) yard_pretty::bicycle_with_flowers;
    /// A tall red gate of two posts and two beams.
    RedWoodenGate "red-wooden-gate" (4.03, 3.35, 0.48) still_garden::red_wooden_gate;
    /// A red bridge bent like a bow.
    BridgeLikeABow "bridge-like-a-bow" (1.34, 1.51, 3.46) still_garden::bridge_like_a_bow;
    /// Gravel raked in lines round three stones.
    GardenOfRakedGravel "garden-of-raked-gravel" (3.3, 0.673, 2.4) still_garden::garden_of_raked_gravel;
    /// A small stone tower with five roofs.
    TowerOfStoneRoofs "tower-of-stone-roofs" (1.07, 2.4, 0.938) still_garden::tower_of_stone_roofs;
    /// A large calm face cut in stone.
    CalmStoneFace "calm-stone-face" (0.993, 1.61, 0.78) still_garden::calm_stone_face;
    /// Three round cushions of moss and ferns.
    BallsOfMoss "balls-of-moss" (1.42, 0.468, 0.86) still_garden::balls_of_moss;
    /// A small open house for tea.
    TeaHouse "tea-house" (4.64, 3.05, 4.64) still_garden::tea_house;
    /// A round stone table with drum stools.
    SeatByAStoneTable "seat-by-a-stone-table" (2.24, 0.763, 2.24) still_garden::seat_by_a_stone_table;
    /// A young willow with boughs to the ground.
    CurtainOfWillow "curtain-of-willow" (3.28, 3.36, 3.02) still_garden::curtain_of_willow;
    /// A bed of gravel with cactus of three kinds.
    BedOfCactusAndGravel "bed-of-cactus-and-gravel" (2.4, 1.47, 1.6) before_house::bed_of_cactus_and_gravel;
    /// A boulder with soft grasses round it.
    BoulderAndGrasses "boulder-and-grasses" (2.23, 0.91, 1.68) before_house::boulder_and_grasses;
    /// A sign on the grass that says to vote.
    SignThatSaysVote "sign-that-says-vote" (0.62, 0.9, 0.021) before_house::sign_that_says_vote;
    /// A sign that is proud of a graduate.
    SignForAGraduate "sign-for-a-graduate" (0.997, 1.69, 0.213) before_house::sign_for_a_graduate;
    /// A small sign that says the house has an alarm.
    SignOfAnAlarmFirm "sign-of-an-alarm-firm" (0.448, 0.78, 0.244) before_house::sign_of_an_alarm_firm;
    /// Roses inside a low white fence.
    RosesInALittleFence "roses-in-a-little-fence" (1.25, 0.799, 1.26) before_house::roses_in_a_little_fence;
    /// Stones that children painted, in a row.
    PaintedStonesInARow "painted-stones-in-a-row" (1.38, 0.14, 0.198) before_house::painted_stones_in_a_row;
    /// A plaster goose in a coat and bonnet.
    GooseInABonnet "goose-in-a-bonnet" (0.46, 0.779, 0.6) before_house::goose_in_a_bonnet;
    /// Three round planters, one on another.
    PlanterInThreeRounds "planter-in-three-rounds" (1.48, 1.08, 1.47) before_house::planter_in_three_rounds;
    /// A small pen with a shed and two goats.
    PenWithGoats "pen-with-goats" (3.29, 1.15, 2.49) yard_animals::pen_with_goats;
    /// A low run with a hut and a tortoise.
    RunForATortoise "run-for-a-tortoise" (1.96, 0.55, 1.46) yard_animals::run_for_a_tortoise;
    /// A tall cage in a garden full of small birds.
    HouseOfBirds "house-of-birds" (1.9, 2.72, 1.9) yard_animals::house_of_birds;
    /// A small open stable with a pony.
    StallForAPony "stall-for-a-pony" (2.6, 2.2, 2.3) yard_animals::stall_for_a_pony;
    /// A run of wire with shelves for cats.
    CatsInARun "cats-in-a-run" (1.67, 1.86, 1.07) yard_animals::cats_in_a_run;
    /// A pond with a duck house on a raft.
    HutOnADuckPond "hut-on-a-duck-pond" (3.55, 0.972, 2.87) yard_animals::hut_on_a_duck_pond;
    /// Trays one on another where worms make soil.
    BoxOfWorms "box-of-worms" (0.765, 0.885, 0.68) yard_animals::box_of_worms;
    /// A small cart that a large dog pulls.
    HitchedDogCart "hitched-dog-cart" (0.82, 0.825, 2.12) yard_animals::hitched_dog_cart;
    /// A doughnut as large as a car on a pole.
    GiantDoughnut "giant-doughnut" (3.3, 5.33, 1.09) great_signs::giant_doughnut;
    /// A hot dog as long as a car on two legs.
    GiantHotDog "giant-hot-dog" (4.96, 3.44, 1.21) great_signs::giant_hot_dog;
    /// An ice cream taller than a door.
    GiantIceCream "giant-ice-cream" (1.56, 3.75, 1.56) great_signs::giant_ice_cream;
    /// A sign of a bowling alley with a great pin.
    ArrowAndBowlingPin "arrow-and-bowling-pin" (2.9, 5.63, 0.68) great_signs::arrow_and_bowling_pin;
    /// A tall sign of an old motel.
    MotelSign "motel-sign" (2.5, 7.0, 0.6) great_signs::motel_sign;
    /// A diner's sign with a boomerang and a star.
    SpaceAgeDinerSign "space-age-diner-sign" (3.6, 6.63, 1.21) great_signs::space_age_diner_sign;
    /// A cowboy boot as tall as a room.
    GiantBoot "giant-boot" (1.5, 3.0, 2.8) great_signs::giant_boot;
    /// A sign with a star for a car wash.
    CarWashStarSign "car-wash-star-sign" (3.05, 6.8, 0.44) great_signs::car_wash_star_sign;
    /// A painted surfer as tall as a house.
    GiantSurfer "giant-surfer" (2.69, 4.51, 3.3) great_signs::giant_surfer;
    /// A pink star set in dark stone in the pavement.
    StarInThePavement "star-in-the-pavement" (1.0, 0.045, 1.0) film_town::star_in_the_pavement;
    /// A slab with the hands and shoes of a star.
    HandsInCement "hands-in-cement" (1.1, 0.062, 1.1) film_town::hands_in_cement;
    /// A great reel of film in bronze.
    ReelOfFilmInBronze "reel-of-film-in-bronze" (2.97, 2.47, 0.9) film_town::reel_of_film_in_bronze;
    /// A gilded figure on a black stone.
    GoldenWinner "golden-winner" (1.11, 3.92, 1.0) film_town::golden_winner;
    /// A small round box where film tickets are sold.
    BoxForTickets "box-for-tickets" (2.08, 2.8, 2.09) film_town::box_for_tickets;
    /// Three lit frames with bills of films.
    BillsOfComingFilms "bills-of-coming-films" (3.2, 2.3, 0.177) film_town::bills_of_coming_films;
    /// A great lamp on a cart that sweeps the sky.
    LampThatSweepsTheSky "lamp-that-sweeps-the-sky" (1.87, 2.56, 3.11) film_work::lamp_that_sweeps_the_sky;
    /// A yellow sign that shows a film crew the way.
    SignForAFilmCrew "sign-for-a-film-crew" (0.62, 1.51, 0.45) film_work::sign_for_a_film_crew;
    /// A water tower over a film studio.
    TowerOfWaterForAStudio "tower-of-water-for-a-studio" (3.2, 8.82, 3.17) film_work::tower_of_water_for_a_studio;
    /// Three canvas chairs for a crew.
    RowOfCanvasChairs "row-of-canvas-chairs" (2.35, 1.25, 0.715) film_work::row_of_canvas_chairs;
    /// A painted gate with curved roofs and dragons.
    GateOfDragons "gate-of-dragons" (6.4, 5.09, 1.8) city_gates::gate_of_dragons;
    /// Red lanterns on lines from a pole.
    PoleOfRedLanterns "pole-of-red-lanterns" (2.53, 4.12, 2.53) city_gates::pole_of_red_lanterns;
    /// A noodle stand with a cloth over its counter.
    ShopFrontWithCurtains "shop-front-with-curtains" (2.8, 2.5, 2.01) city_gates::shop_front_with_curtains;
    /// An old mission bell on a bent iron post.
    BellOnABentPost "bell-on-a-bent-post" (1.16, 3.55, 0.6) city_gates::bell_on_a_bent_post;
    /// A piece of wall painted with birds and suns.
    WallOfPaintedBirds "wall-of-painted-birds" (3.6, 2.4, 0.246) city_gates::wall_of_painted_birds;
    /// A stall hung with paper stars and animals.
    StallOfPaperStars "stall-of-paper-stars" (2.7, 2.45, 1.69) city_gates::stall_of_paper_stars;
    /// A stone lion that guards a door, on a drum.
    LionOnADrum "lion-on-a-drum" (0.8, 1.68, 1.14) city_gates::lion_on_a_drum;
    /// A green stand with papers in many tongues.
    NewsstandOfTheWorld "newsstand-of-the-world" (3.2, 2.65, 1.51) city_gates::newsstand_of_the_world;
    /// A round picture of a sun in small stones.
    PavingWithASun "paving-with-a-sun" (3.0, 0.078, 2.98) city_gates::paving_with_a_sun;
    /// A buffer where the track ends.
    EndOfTheLine "end-of-the-line" (2.3, 1.32, 3.49) rail_yard::end_of_the_line;
    /// A signal with a red and a green lamp over a track.
    SignalOfARailway "signal-of-a-railway" (1.12, 5.02, 1.07) rail_yard::signal_of_a_railway;
    /// A lever that moves the rails of a switch.
    LeverOfASwitch "lever-of-a-switch" (1.75, 1.64, 0.26) rail_yard::lever_of_a_switch;
    /// A small cart on rails that two people pump.
    CartWithAPumpHandle "cart-with-a-pump-handle" (2.3, 1.76, 3.0) rail_yard::cart_with_a_pump_handle;
    /// Old sleepers stacked crosswise.
    SleepersInAStack "sleepers-in-a-stack" (2.45, 0.95, 2.3) rail_yard::sleepers_in_a_stack;
    /// Rusty rails stacked on beams.
    RailsInAStack "rails-in-a-stack" (1.7, 0.66, 4.6) rail_yard::rails_in_a_stack;
    /// Spare wheels of wagons on a piece of track.
    WheelsOfAWagon "wheels-of-a-wagon" (2.3, 1.22, 3.4) rail_yard::wheels_of_a_wagon;
    /// A railway wagon for goods, left on a siding.
    WagonForGoods "wagon-for-goods" (2.89, 3.87, 9.1) rail_yard::wagon_for_goods;
    /// A small hut by the track with a stove pipe.
    HutOfASignalman "hut-of-a-signalman" (3.0, 3.28, 3.0) rail_yard::hut_of_a_signalman;
    /// A great round tank with stairs round it.
    RoundTankWithStairs "round-tank-with-stairs" (6.67, 4.45, 7.44) works_yard::round_tank_with_stairs;
    /// Two tall silos with a ladder and a bridge.
    TwoTallSilos "two-tall-silos" (4.74, 8.12, 2.44) works_yard::two_tall_silos;
    /// Pipes of many colours on a tall rack.
    RackOfPipes "rack-of-pipes" (2.04, 3.74, 5.4) works_yard::rack_of_pipes;
    /// A tall round chimney of brick.
    ChimneyOfBrick "chimney-of-brick" (1.9, 8.6, 1.92) works_yard::chimney_of_brick;
    /// A belt that pours gravel on a heap.
    BeltAndHeap "belt-and-heap" (3.8, 2.67, 7.05) works_yard::belt_and_heap;
    /// Rusty scrap in a great heap.
    HeapOfScrap "heap-of-scrap" (4.41, 1.87, 4.25) works_yard::heap_of_scrap;
    /// Old cars pressed flat and stacked.
    CarsPressedFlat "cars-pressed-flat" (2.3, 1.73, 4.48) works_yard::cars_pressed_flat;
    /// Heavy rolls of sheet steel on beams.
    RollsOfSteel "rolls-of-steel" (1.21, 2.25, 3.48) works_yard::rolls_of_steel;
    /// Two white tanks in cages on pallets.
    CubesOfLiquid "cubes-of-liquid" (2.3, 1.2, 1.13) works_yard::cubes_of_liquid;
    /// Three sea containers, one on another.
    TowerOfContainers "tower-of-containers" (2.51, 7.76, 6.11) port_yard::tower_of_containers;
    /// A sea container on a trailer without its truck.
    ContainerOnWheels "container-on-wheels" (2.45, 3.74, 6.7) port_yard::container_on_wheels;
    /// A heavy truck with an arm for containers.
    TruckThatLiftsContainers "truck-that-lifts-containers" (5.6, 4.91, 6.95) port_yard::truck_that_lifts_containers;
    /// A tall funnel that fills trucks with grain.
    HopperForGrain "hopper-for-grain" (3.1, 5.55, 3.12) port_yard::hopper_for_grain;
    /// Planks in bundles with straps.
    BundlesOfPlanks "bundles-of-planks" (2.37, 1.61, 3.6) port_yard::bundles_of_planks;
    /// The steel frame that cranes lift containers with.
    SpreaderInItsStand "spreader-in-its-stand" (2.5, 2.19, 5.9) port_yard::spreader_in_its_stand;
    /// Ropes of ships as thick as arms, in coils.
    RopesAsThickAsArms "ropes-as-thick-as-arms" (2.24, 0.493, 1.68) port_yard::ropes_as_thick_as_arms;
    /// A tall mast with a ring of lamps.
    LampMastOfAPort "lamp-mast-of-a-port" (2.09, 9.66, 2.09) port_yard::lamp_mast_of_a_port;
    /// A hut of a container with a window and a stair.
    MooringHandsHut "mooring-hands-hut" (4.2, 3.05, 2.98) port_yard::mooring_hands_hut;
    /// A pump on a trailer that pushes concrete up.
    PumpForConcrete "pump-for-concrete" (2.51, 1.44, 4.41) builders_yard::pump_for_concrete;
    /// Yellow boards held up to pour a wall.
    ShuttersForConcrete "shutters-for-concrete" (3.1, 2.7, 1.95) builders_yard::shutters_for_concrete;
    /// A tall cage of steel bars for a pillar.
    CageOfSteelBars "cage-of-steel-bars" (1.0, 3.43, 1.0) builders_yard::cage_of_steel_bars;
    /// A wall of bricks that is half built, with a line.
    WallHalfBuilt "wall-half-built" (2.96, 1.1, 1.0) builders_yard::wall_half_built;
    /// Steel walls that keep a trench open.
    BoxThatHoldsATrench "box-that-holds-a-trench" (2.8, 2.6, 3.0) builders_yard::box_that_holds_a_trench;
    /// An instrument on three legs that measures land.
    GlassThatMeasures "glass-that-measures" (1.17, 1.71, 0.795) builders_yard::glass_that_measures;
    /// A welding set with two bottles on a cart.
    WelderAndBottles "welder-and-bottles" (1.25, 1.41, 1.08) builders_yard::welder_and_bottles;
    /// New doors and windows that lean on a frame.
    DoorsAndWindowsWaiting "doors-and-windows-waiting" (2.3, 2.07, 1.2) builders_yard::doors_and_windows_waiting;
    /// Planks over a ditch with rails on both sides.
    BridgeOfPlanks "bridge-of-planks" (1.9, 1.2, 2.8) builders_yard::bridge_of_planks;
    /// Young trees in pots, in two rows.
    PottedTreesInRows "potted-trees-in-rows" (1.75, 1.76, 3.1) grown_rows::potted_trees_in_rows;
    /// A long tunnel of clear film over young plants.
    TunnelOfFilm "tunnel-of-film" (3.06, 2.13, 5.57) grown_rows::tunnel_of_film;
    /// A roof of dark cloth over rows of plants.
    HouseOfShadeCloth "house-of-shade-cloth" (3.89, 2.44, 4.0) grown_rows::house_of_shade_cloth;
    /// Long tables of trays with seedlings.
    TablesOfSeedlings "tables-of-seedlings" (2.6, 0.93, 2.9) grown_rows::tables_of_seedlings;
    /// Wooden crates full of oranges under a ladder.
    CratesOfOranges "crates-of-oranges" (1.53, 2.01, 1.56) grown_rows::crates_of_oranges;
    /// A great reel of hose that waters fields.
    ReelOfWaterHose "reel-of-water-hose" (1.85, 2.59, 5.13) grown_rows::reel_of_water_hose;
    /// Three bays of blocks with bark, sand and stone.
    BaysOfMulch "bays-of-mulch" (5.47, 1.3, 2.71) grown_rows::bays_of_mulch;
    /// A tall cart with shelves of flowers.
    CartWithPlants "cart-with-plants" (1.26, 1.93, 0.792) grown_rows::cart_with_plants;
    /// A wide round swing of net for lying in.
    BasketSwing "basket-swing" (3.6, 2.48, 1.99) play_pieces::basket_swing;
    /// A wooden ship to climb, with a mast and a slide.
    ShipToClimb "ship-to-climb" (5.23, 3.7, 1.69) play_pieces::ship_to_climb;
    /// Coloured pipes that sound when they are struck.
    PipesThatSing "pipes-that-sing" (2.26, 1.9, 0.196) play_pieces::pipes_that_sing;
    /// Two horns that carry a whisper across a lawn.
    TubeToTalkThrough "tube-to-talk-through" (2.76, 1.31, 0.568) play_pieces::tube_to_talk_through;
    /// A hand pump with a run of water to play in.
    PumpAndWaterRun "pump-and-water-run" (4.17, 1.12, 1.36) play_pieces::pump_and_water_run;
    /// A stone tortoise as large as a table.
    TortoiseToClimb "tortoise-to-climb" (1.44, 0.72, 1.79) play_pieces::tortoise_to_climb;
    /// Spring mushrooms to hop across.
    MushroomsToHopOn "mushrooms-to-hop-on" (2.76, 0.73, 0.946) play_pieces::mushrooms_to_hop_on;
    /// A rocket of bars to climb up inside.
    RocketToClimb "rocket-to-climb" (2.8, 4.51, 2.8) play_pieces::rocket_to_climb;
    /// Three bright sails that shade a play yard.
    SailsOverTheSand "sails-over-the-sand" (3.94, 3.3, 3.54) play_pieces::sails_over_the_sand;
    /// A tower with a bell to ring with a mallet.
    RingTheBellTower "ring-the-bell-tower" (1.57, 5.35, 1.05) fair_rides::ring_the_bell_tower;
    /// Great cups that spin on a round floor.
    CupsThatSpin "cups-that-spin" (4.8, 1.1, 4.8) fair_rides::cups_that_spin;
    /// A small carousel with horses on bars.
    SmallCarousel "small-carousel" (4.89, 4.5, 4.9) fair_rides::small_carousel;
    /// A swing boat with seats at both ends.
    BoatThatSwingsHigh "boat-that-swings-high" (4.96, 4.12, 2.7) fair_rides::boat_that_swings_high;
    /// A crooked mirror in a bright frame.
    MirrorThatBendsYou "mirror-that-bends-you" (1.7, 2.53, 1.0) fair_rides::mirror_that_bends_you;
    /// A small hut that sells tickets for the fair.
    HutWithStripedRoof "hut-with-striped-roof" (2.35, 3.6, 2.16) fair_rides::hut_with_striped_roof;
    /// A round trough of yellow ducks to hook.
    DucksToHook "ducks-to-hook" (2.6, 3.0, 2.6) fair_rides::ducks_to_hook;
    /// A tower with a slide that winds round it.
    SlideRoundATower "slide-round-a-tower" (3.06, 6.7, 2.95) fair_rides::slide_round_a_tower;
    /// A round tent with stars and a glass ball.
    TentOfAFortuneTeller "tent-of-a-fortune-teller" (2.84, 3.38, 2.92) fair_rides::tent_of_a_fortune_teller;
    /// A mermaid built of sand with shells.
    MermaidOfSand "mermaid-of-sand" (2.2, 0.45, 3.07) beach_more::mermaid_of_sand;
    /// A red beach quad with a board on a rack.
    QuadOfTheLifeguards "quad-of-the-lifeguards" (1.39, 2.1, 1.99) beach_more::quad_of_the_lifeguards;
    /// The boards and the sign of a surf school.
    BoardsAndAChalkSign "boards-and-a-chalk-sign" (2.7, 2.32, 1.34) beach_more::boards_and_a_chalk_sign;
    /// A metal detector, a small spade and a find.
    FinderOfLostCoins "finder-of-lost-coins" (0.98, 0.864, 1.27) beach_more::finder_of_lost_coins;
    /// A hut that someone built of driftwood.
    HutOfDriftwood "hut-of-driftwood" (2.37, 2.22, 2.42) beach_more::hut_of_driftwood;
    /// A water bike on a trailer for the sand.
    WaterBikeOnItsTrailer "water-bike-on-its-trailer" (1.37, 1.2, 2.96) beach_more::water_bike_on_its_trailer;
    /// A curved kite on the sand with its board.
    KiteAndItsBoard "kite-and-its-board" (3.37, 1.43, 2.02) beach_more::kite_and_its_board;
    /// Washed up kelp with bulbs and a crate.
    HeapOfSeaweed "heap-of-seaweed" (1.8, 0.418, 1.8) beach_more::heap_of_seaweed;
    /// A tee with a map of the hole and a ball washer.
    FirstTee "first-tee" (2.75, 1.45, 2.0) golf_things::first_tee;
    /// A sand bunker with its rake.
    SandAndARake "sand-and-a-rake" (3.8, 0.315, 3.74) golf_things::sand_and_a_rake;
    /// Two mats with baskets of balls to practise on.
    MatsToPractiseOn "mats-to-practise-on" (3.4, 1.05, 1.65) golf_things::mats_to_practise_on;
    /// A net to drive golf balls into.
    NetToDriveInto "net-to-drive-into" (2.87, 2.57, 3.03) golf_things::net_to_drive_into;
    /// A golf bag that stands on two legs.
    BagOnItsLegs "bag-on-its-legs" (0.558, 1.35, 0.866) golf_things::bag_on_its_legs;
    /// A hole of small golf with a windmill.
    SmallWindmillHole "small-windmill-hole" (1.5, 2.04, 4.0) golf_things::small_windmill_hole;
    // The eleventh library: what cars and trucks carry.
    /// Two surfboards on a roof rack.
    SurfboardsOnARack "surfboards-on-a-rack" (1.17, 0.31, 2.05) roof_trips::surfboards_on_a_rack;
    /// A longboard on soft pads.
    LongboardOnARoof "longboard-on-a-roof" (1.05, 0.36, 2.75) roof_trips::longboard_on_a_roof;
    /// A long box on a roof.
    RoofBox "roof-box" (1.17, 0.395, 1.95) roof_trips::roof_box;
    /// A kayak with its paddle.
    KayakOnARoof "kayak-on-a-roof" (1.17, 0.481, 3.3) roof_trips::kayak_on_a_roof;
    /// A canoe upside down on a roof.
    CanoeOnARoof "canoe-on-a-roof" (1.17, 0.619, 4.31) roof_trips::canoe_on_a_roof;
    /// Two bicycles on a roof.
    BicyclesOnARoof "bicycles-on-a-roof" (1.17, 1.11, 1.8) roof_trips::bicycles_on_a_roof;
    /// A roof basket full of luggage.
    BasketOfLuggage "basket-of-luggage" (1.17, 0.54, 1.63) roof_trips::basket_of_luggage;
    /// A tent that opens on a roof.
    TentOnARoof "tent-on-a-roof" (1.23, 1.13, 2.56) roof_trips::tent_on_a_roof;
    /// Lamps, a spare wheel and cans for rough ground.
    LampsAndASpareWheel "lamps-and-a-spare-wheel" (1.17, 0.51, 1.51) roof_trips::lamps_and_a_spare_wheel;
    /// A mattress tied to a roof.
    MattressOnARoof "mattress-on-a-roof" (1.4, 0.268, 1.95) roof_work::mattress_on_a_roof;
    /// Rolled carpets on a roof.
    CarpetsOnARoof "carpets-on-a-roof" (1.11, 0.508, 2.41) roof_work::carpets_on_a_roof;
    /// The lit sign of a pizza driver.
    PizzaSignOnARoof "pizza-sign-on-a-roof" (0.8, 0.425, 0.26) roof_work::pizza_sign_on_a_roof;
    /// The sign of a driving school.
    DrivingSchoolSign "driving-school-sign" (0.94, 0.325, 0.16) roof_work::driving_school_sign;
    /// Ladders on the rack of a van.
    LaddersOnARack "ladders-on-a-rack" (1.5, 0.268, 3.0) roof_work::ladders_on_a_rack;
    /// Pipes and rods on the rack of a van.
    PipesOnARack "pipes-on-a-rack" (1.5, 0.4, 3.06) roof_work::pipes_on_a_rack;
    /// The cooling machine of a truck.
    CoolerOverACab "cooler-over-a-cab" (1.75, 0.835, 0.495) roof_work::cooler_over_a_cab;
    /// Two bicycles on a rack behind a car.
    BicyclesBehindACar "bicycles-behind-a-car" (1.78, 1.15, 0.95) load_behind::bicycles_behind_a_car;
    /// A spare wheel under a cover.
    SpareWheelWithACover "spare-wheel-with-a-cover" (0.68, 0.68, 0.24) load_behind::spare_wheel_with_a_cover;
    /// A tray with a cool box and a crate behind a car.
    TrayBehindACar "tray-behind-a-car" (1.27, 0.48, 0.8) load_behind::tray_behind_a_car;
    /// A gardener's mower, rakes and sacks.
    MowerAndGardenTools "mower-and-garden-tools" (1.52, 0.864, 1.74) bed_loads::mower_and_garden_tools;
    /// Bales of hay in a pickup.
    HayInABed "hay-in-a-bed" (1.3, 0.784, 1.78) bed_loads::hay_in_a_bed;
    /// Lumber and boards in a pickup.
    LumberInABed "lumber-in-a-bed" (1.23, 0.308, 2.38) bed_loads::lumber_in_a_bed;
    /// A sofa, boxes and a lamp on the move.
    MovingHouseInABed "moving-house-in-a-bed" (1.32, 1.36, 1.81) bed_loads::moving_house_in_a_bed;
    /// A tool chest, cones and barriers.
    ToolChestAndCones "tool-chest-and-cones" (1.41, 0.8, 1.84) bed_loads::tool_chest_and_cones;
    /// A dirt bike tied down in a pickup.
    DirtBikeInABed "dirt-bike-in-a-bed" (1.26, 1.09, 2.07) bed_loads::dirt_bike_in_a_bed;
    /// A heap of soil with a shovel.
    SoilInABed "soil-in-a-bed" (1.33, 1.06, 1.73) bed_loads::soil_in_a_bed;
    /// A tank of water with its pump.
    WaterTankInABed "water-tank-in-a-bed" (1.02, 1.03, 1.77) bed_loads::water_tank_in_a_bed;
    /// Crates of fruit from a farm.
    FruitInABed "fruit-in-a-bed" (1.24, 0.55, 1.68) bed_loads::fruit_in_a_bed;
    /// A hole that something fast has made in a board or a door, with its rim torn up.
    ShotHole "shot-hole" (0.05, 0.007, 0.05) tools::shot_hole;
}

impl Prop {
    /// The kind of thing with this word.
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|prop| prop.word() == word)
    }

    /// Whether it hangs from the hand by a handle at its top.
    pub fn hangs(self) -> bool {
        matches!(
            self,
            Self::ShoppingBag
                | Self::Satchel
                | Self::Handbag
                | Self::FirstAidKit
                | Self::JerryCan
                | Self::Toolbox
                | Self::PaintTin
        )
    }

    /// Its number, which goes over the wire.
    pub fn number(self) -> u16 {
        self as u16
    }

    /// The kind of thing with this number.
    pub fn from_number(number: u16) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }

    /// Whether it is a ball, which rolls away from whoever walks into it.
    pub fn is_ball(self) -> bool {
        matches!(
            self,
            Self::TennisBall
                | Self::Basketball
                | Self::Volleyball
                | Self::BeachBall
                | Self::GridironBall
                | Self::SoccerBall
        )
    }

    /// Whether it lies so flat on the floor that people walk over it.
    pub fn is_flat(self) -> bool {
        matches!(self, Self::Rug | Self::RoundRug)
    }

    /// Whether it holds up whoever walks into it as a box of its size does.
    pub fn is_like_a_box(self) -> bool {
        !self.is_ball() && !self.is_flat() && self != Self::RunningWater
    }
}

/// The colour of the lamp of a burglar alarm and of that of a fire alarm, as linear red, green,
/// blue and alpha. It tells which of the two an [`Prop::AlarmBox`] is.
pub const BURGLAR_ALARM: [f32; 4] = [0.12, 0.3, 1.0, 1.0];
/// See [`BURGLAR_ALARM`].
pub const FIRE_ALARM: [f32; 4] = [1.0, 0.04, 0.02, 1.0];

/// Whether an [`Prop::AlarmBox`] with a lamp of this colour is a fire alarm.
pub fn is_fire_alarm(color: [f32; 4]) -> bool {
    color[0] > color[2]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    const BLUE: Color = [0.1, 0.2, 0.6, 1.0];
    /// The most triangles one of these may have: they are seen in many hands at once, and in
    /// browsers.
    const TRIANGLES_AT_MOST: usize = 3_000;

    #[test]
    fn every_model_is_whole_and_as_large_as_it_says() {
        let mut wrong = Vec::new();
        for prop in Prop::ALL {
            let solid = prop.solid(BLUE);
            let what = prop.word();
            let count = solid.triangle_count();
            assert!((20..=TRIANGLES_AT_MOST).contains(&count), "{what}: {count}");
            assert_eq!(solid.positions.len(), solid.normals.len());
            assert_eq!(solid.positions.len(), solid.colors.len());
            crate::solid::tests::assert_faces_out(&solid, what);
            let (low, high) = solid.bounds();
            let (is, says) = (high - low, prop.size_m());
            for (is, says) in is.to_array().into_iter().zip(says.to_array()) {
                if (is - says).abs() > 0.012_f32.max(says * 0.05) {
                    wrong.push(format!("{what} is {is} for {says} m"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn words_and_numbers_name_one_model_each() {
        let words: BTreeSet<&str> = Prop::ALL.iter().map(|prop| prop.word()).collect();
        assert_eq!(words.len(), Prop::ALL.len());
        for prop in Prop::ALL {
            assert_eq!(Prop::from_word(prop.word()), Some(*prop));
            assert_eq!(Prop::from_number(prop.number()), Some(*prop));
        }
        assert_eq!(Prop::from_word("nothing"), None);
        assert_eq!(Prop::from_number(u16::MAX), None);
    }

    #[test]
    fn the_main_colour_shows_on_every_model() {
        for prop in Prop::ALL {
            let one = prop.solid([0.6, 0.1, 0.1, 1.0]);
            let other = prop.solid(BLUE);
            assert_ne!(one.colors, other.colors, "{}", prop.word());
        }
    }
}
