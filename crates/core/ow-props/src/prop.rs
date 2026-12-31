//! The names of the models.

use crate::models::{
    balls, dress, fixtures, food, gear, home, house, living, outdoors, pantry, pavement, pier,
    play, public, rooms, sand, shelf, street, tools, trade, wear, workshop, yard,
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
