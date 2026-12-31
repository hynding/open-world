//! The names of the models.

use crate::models::{
    attire, balls, civic, decor, dress, dwelling, fixtures, food, gadgets, gear, home, house, kerb,
    larder, leisure, living, outdoors, pantry, pastimes, pavement, pier, play, public, rooms, sand,
    serving, shed, shelf, street, tools, trade, wear, workshop, worktop, yard,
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
