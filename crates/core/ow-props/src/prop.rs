//! The names of the models.

use crate::models::{
    balls, food, gear, home, house, rooms, sand, street, tools, trade, wear, workshop,
};
use crate::solid::{Color, Solid};
use ow_math::Vec3;

macro_rules! props {
    ($($(#[$doc:meta])* $name:ident $word:literal ($wide:literal, $high:literal, $long:literal) $make:path;)*) => {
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
                match self { $(Self::$name => $make(&mut solid, color),)* }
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
    pub fn number(self) -> u8 {
        self as u8
    }

    /// The kind of thing with this number.
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }

    /// Whether it is a ball, which rolls away from whoever walks into it.
    pub fn is_ball(self) -> bool {
        matches!(
            self,
            Self::TennisBall | Self::Basketball | Self::Volleyball | Self::BeachBall
        )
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
        assert_eq!(Prop::from_word("piano"), None);
        assert_eq!(Prop::from_number(u8::MAX), None);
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
