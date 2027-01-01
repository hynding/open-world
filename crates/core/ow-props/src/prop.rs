//! The names of the models.

use crate::models::{
    attire, backyard, balls, beach_service, building_site, burrows, children, civic, decor,
    dockside, dress, dwelling, exercise, feast, fixtures, food, food_carts, fountains, gadgets,
    gates, gear, harbor, home, house, kerb, larder, leisure, living, lounging, machines, monuments,
    music, outdoors, pantry, parkland, pastimes, patio, pavement, pier, play, porch, public,
    quayside, roadworks, rooms, rooms_bath, rooms_play, rooms_show, rooms_work, sand, sand_play,
    sculptures, serving, shed, shelf, shiphouse, shore_finds, sidewalk, site_kit, smallcraft,
    statues_beasts, statues_people, strand, street, street_posts, street_pots, street_seats,
    sweets_and_drinks, tools, trade, trade_carts, wear, wilds, workshop, workshop_kit, worktop,
    world_food, yard,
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
