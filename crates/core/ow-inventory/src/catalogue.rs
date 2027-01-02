//! Item definitions, read from text.

use ow_props::Prop;
use std::collections::BTreeMap;
use std::fmt;

/// Gear that unlocks a way of moving.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GearKind {
    /// A parachute.
    Parachute,
    /// A wingsuit.
    Wingsuit,
    /// A jetpack.
    Jetpack,
    /// A grappling line.
    Grapple,
    /// A fishing rod.
    Rod,
    /// A surfboard.
    Board,
    /// A metal detector.
    Detector,
}

impl GearKind {
    /// Every kind of gear.
    pub const ALL: [Self; 7] = [
        Self::Parachute,
        Self::Wingsuit,
        Self::Jetpack,
        Self::Grapple,
        Self::Rod,
        Self::Board,
        Self::Detector,
    ];

    /// The word for this gear in an item definition.
    pub fn word(self) -> &'static str {
        match self {
            Self::Parachute => "parachute",
            Self::Wingsuit => "wingsuit",
            Self::Jetpack => "jetpack",
            Self::Grapple => "grapple",
            Self::Rod => "rod",
            Self::Board => "board",
            Self::Detector => "detector",
        }
    }

    fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.word() == word)
    }
}

/// What using an item does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effect {
    /// Nothing: it is only carried, worn or sold.
    None,
    /// Eaten or drunk, and used up.
    Eat {
        /// Health restored, as a share of full health, 0 to 1.
        health: f64,
        /// Stamina restored, in seconds of sprinting.
        stamina_s: f64,
    },
    /// Breathing gear: while carried, breath under water lasts longer.
    Air {
        /// The extra time under water, in seconds.
        seconds: f64,
    },
    /// Fuel for the jetpack, used up when poured in.
    Fuel {
        /// The share of a full tank it adds, 0 to 1.
        share: f64,
    },
    /// Gear that unlocks a way of moving while it is carried.
    Gear(GearKind),
    /// Lights the way ahead while it is in the hand.
    Light {
        /// How far it lights, in metres.
        reach_m: f64,
    },
    /// Cuts through a fence, and is kept.
    Cut,
    /// Unbolts what stands along a street and bolts it on again, and is kept.
    Unbolt,
    /// Knocks a hole in the wall of a building, and is kept.
    Demolish,
    /// Lets down the tyres of whatever car drives over it, once it is laid
    /// across the road.
    Spikes,
    /// Digs in sand and earth while it is in the hand.
    Dig,
    /// Has castles made of sand with it while it is in the hand.
    Mould,
    /// Goes up as a floor, a wall or a ramp while it is in the hand.
    Build,
    /// Fells trees, blow by blow, while it is in the hand.
    Fell,
    /// Is looked through at what is far off while it is in the hand.
    Look,
    /// Shoots lines that hold two things together while it is in the hand.
    Line,
    /// Is pitched on open ground and slept in, and is kept.
    Tent,
    /// Is stood on and ridden, and is kept.
    Skateboard,
    /// Are worn on the feet to roll along on, and are kept.
    Skates,
    /// Mends a vehicle by hand, and is used up.
    Mend {
        /// The share of a vehicle's strength it gives back, 0 to 1.
        share: f64,
    },
    /// Paints a car, and is used up.
    Paint {
        /// The colour: red, green and blue, each 0 to 1.
        rgb: [f32; 3],
    },
    /// Petrol for a car, used up when poured in.
    Petrol {
        /// How much there is, in litres.
        litres: f64,
    },
    /// Lifts one side of a car, so that a wheel can be changed, and is kept.
    Jack,
    /// A wheel for a car that has lost one or has a flat tyre, used up when it is put on.
    Wheel,
    /// A better part for a car, used up when it is fitted.
    Tune(CarPart),
    /// An animal in a carrier, which belongs to whoever lets it out.
    Pet(Companion),
    /// Food for a pet, used up when one eats it.
    Treat,
    /// Calls one's pets from far off, and is kept.
    Whistle,
    /// Seeds or seedlings for a bed, used up when they are sown.
    Sow(Crop),
    /// A young tree, used up when it is planted.
    Plant(YoungTree),
    /// Waters what somebody grows while it is in the hand, and is kept.
    Water,
}

macro_rules! worded {
    ($(#[$doc:meta])* $name:ident { $($(#[$each:meta])* $variant:ident = $word:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name { $($(#[$each])* $variant),+ }

        impl $name {
            /// Every one of them.
            pub const ALL: &[Self] = &[$(Self::$variant),+];

            /// The word for it in item definitions and in saves.
            pub fn word(self) -> &'static str {
                match self { $(Self::$variant => $word),+ }
            }

            /// The one with a word.
            pub fn from_word(word: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|it| it.word() == word)
            }
        }
    };
}

worded! {
    /// What somebody grows in a bed.
    Crop {
        /// Tomatoes, picked several times.
        Tomatoes = "tomatoes",
        /// Lettuce, soon ready.
        Lettuce = "lettuce",
        /// Beans on poles, picked several times.
        Beans = "beans",
        /// Corn.
        Corn = "corn",
        /// Pumpkins.
        Pumpkins = "pumpkins",
        /// Sunflowers, for their flowers.
        Sunflowers = "sunflowers",
    }
}

worded! {
    /// A tree that is sold or found young, or as a seed.
    YoungTree {
        /// Bears oranges.
        Orange = "orange",
        /// Bears lemons.
        Lemon = "lemon",
        /// Bears avocados.
        Avocado = "avocado",
        /// Bears figs.
        Fig = "fig",
        /// Bears peaches.
        Peach = "peach",
        /// Bears pomegranates.
        Pomegranate = "pomegranate",
        /// Bears olives.
        Olive = "olive",
        /// Comes out of an acorn.
        Oak = "oak",
    }
}

/// An animal somebody can take home.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Companion {
    /// A dog.
    Dog,
    /// A cat.
    Cat,
    /// A rabbit.
    Rabbit,
    /// A parrot.
    Parrot,
}

impl Companion {
    /// Every one of them.
    pub const ALL: [Self; 4] = [Self::Dog, Self::Cat, Self::Rabbit, Self::Parrot];

    /// The word for it in item definitions.
    pub fn word(self) -> &'static str {
        match self {
            Self::Dog => "dog",
            Self::Cat => "cat",
            Self::Rabbit => "rabbit",
            Self::Parrot => "parrot",
        }
    }
}

/// A part of a car that can be swapped for a better one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarPart {
    /// The engine: it pulls harder.
    Engine,
    /// The brakes: they bite harder.
    Brakes,
    /// The tyres: they hold better.
    Tyres,
}

impl CarPart {
    /// Every part, in the order their stages are kept in.
    pub const ALL: [Self; 3] = [Self::Engine, Self::Brakes, Self::Tyres];

    /// The word for the part in item definitions and in what is said.
    pub fn word(self) -> &'static str {
        match self {
            Self::Engine => "engine",
            Self::Brakes => "brakes",
            Self::Tyres => "tyres",
        }
    }
}

impl Effect {
    /// True when using the item uses it up.
    pub fn is_used_up(&self) -> bool {
        matches!(
            self,
            Self::Eat { .. }
                | Self::Fuel { .. }
                | Self::Mend { .. }
                | Self::Paint { .. }
                | Self::Petrol { .. }
                | Self::Tune(_)
                | Self::Pet(_)
                | Self::Treat
                | Self::Sow(_)
                | Self::Plant(_)
        )
    }
}

/// How an item looks when it is held, worn or lying about.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// What shape it is.
    pub shape: LookShape,
    /// Its width, its height and its length away from the hand, in metres.
    pub size_m: [f32; 3],
    /// Its colour as linear red, green and blue, each 0 to 1.
    pub color: [f32; 3],
}

/// The shape something that is held or lies about is drawn as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LookShape {
    /// A box.
    Box,
    /// A ball, or a ball pressed flat.
    Round,
    /// A blade on the end of a shaft with a grip across it.
    Spade,
    /// A coil on the end of a shaft with a box and an arm rest, held down to the ground.
    Detector,
    /// A model of the library.
    Model(Prop),
}

/// Where on the body something is worn. One thing is worn in each place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WornAt {
    /// On the head.
    Head,
    /// On the chest and the arms.
    Body,
    /// On the legs.
    Legs,
}

impl WornAt {
    /// Every place something is worn.
    pub const ALL: [Self; 3] = [Self::Head, Self::Body, Self::Legs];

    /// The word for this place in an item definition.
    pub fn word(self) -> &'static str {
        match self {
            Self::Head => "head",
            Self::Body => "body",
            Self::Legs => "legs",
        }
    }
}

/// Something worn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Worn {
    /// Where it is worn.
    pub at: WornAt,
    /// The share of a blow there that it takes, 0 for plain clothes to 1.
    pub guards: f64,
}

/// What a blow is like with something in the hand, against a blow with the
/// bare hand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    /// How many times the harm it does.
    pub harm_times: f64,
    /// How much farther it reaches, in metres.
    pub reach_m: f64,
    /// How many times longer the wait to the next blow is.
    pub wait_times: f64,
}

impl Swing {
    /// A blow with the bare hand.
    pub const BARE: Self = Self {
        harm_times: 1.0,
        reach_m: 0.0,
        wait_times: 1.0,
    };
}

/// What something that has been thrown or fired does to whoever it hits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Strike {
    /// It smarts, as a light blow does.
    Smart {
        /// The harm, as a share of that of a blow with the bare hand.
        harm_times: f64,
    },
    /// It leaves its colour on them.
    Paint,
    /// It wraps round them and holds them where they are.
    Hold {
        /// How long it holds, in seconds.
        seconds: f64,
    },
    /// It stings in their eyes: they stand there and rub them, and come to no harm.
    Sting {
        /// How long it does, in seconds.
        seconds: f64,
    },
}

/// How something flies when it is thrown or fired.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    /// Its radius in the air, in metres.
    pub radius_m: f64,
    /// Its drag coefficient: about 0.5 for a ball.
    pub drag: f64,
    /// The share of its speed it keeps when it bounces, 0 to 1.
    pub bounce: f64,
    /// What it does to whoever it hits.
    pub strike: Strike,
}

worded! {
    /// What something that breaks is made of.
    Brittle {
        /// Glass, or something with a screen or a mirror in it: it shatters.
        Glass = "glass",
        /// Plates, pots and mugs: they shatter too.
        Pottery = "pottery",
        /// A casing with works in it.
        Plastic = "plastic",
        /// Thin wood.
        Wood = "wood",
        /// Something to eat with no wrapping: it is a mess afterwards.
        Food = "food",
    }
}

impl Brittle {
    /// How fast something made of this must come down on something hard to break, in metres per
    /// second. What falls off a shelf comes down at 3 to 6.
    pub fn breaks_at_m_s(self) -> f64 {
        match self {
            Self::Glass => 3.0,
            Self::Pottery => 3.5,
            Self::Food => 5.0,
            Self::Plastic => 7.0,
            Self::Wood => 8.0,
        }
    }
}

/// Something that fires other things.
#[derive(Debug, Clone, PartialEq)]
pub struct Launcher {
    /// The identifier of the item it fires. One is used up by each shot.
    pub shot: String,
    /// How fast it sends it off, in metres per second.
    pub speed_m_s: f64,
    /// The least time from one shot to the next, in seconds.
    pub every_s: f64,
}

/// One kind of item.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// The identifier: lower-case letters, digits and hyphens.
    pub id: String,
    /// The name shown to the player.
    pub name: String,
    /// The mass of one, in kilograms.
    pub mass_kg: f64,
    /// The usual price of one, in cents.
    pub price_cents: i64,
    /// What using it does.
    pub effect: Effect,
    /// How many are sold together, for the price of that many.
    pub pack: u32,
    /// The kinds of shop that sell it, by their words.
    pub sold_by: Vec<String>,
    /// How it looks, when it is more than something in a bag.
    pub look: Option<Look>,
    /// Whether it can be taken in the hand.
    pub held: bool,
    /// Where it is worn, if it is.
    pub worn: Option<Worn>,
    /// What a blow with it in the hand is like.
    pub swing: Swing,
    /// How it flies, if it is something to throw or to fire.
    pub flight: Option<Flight>,
    /// What it fires, if it fires anything.
    pub launcher: Option<Launcher>,
    /// What it breaks as when it comes down hard, if it does.
    pub breaks: Option<Brittle>,
}

/// Why a catalogue could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueError {
    /// The line the problem is on, counted from 1; 0 for the whole text.
    pub line: usize,
    /// What is wrong.
    pub reason: String,
}

impl fmt::Display for CatalogueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "items line {}: {}", self.line, self.reason)
    }
}

impl std::error::Error for CatalogueError {}

/// The things that stand on the shelves of shops and are taken from there. The identifier of each
/// is the word of its model. No list of a shop has them, so they say no kind of shop.
pub const SHELF_ITEMS: &str = include_str!("goods.items");

/// The items that come with the framework, without [`SHELF_ITEMS`].
pub const BUILT_IN_ITEMS: &str = "\
item water
name Bottle of water
mass 0.5
price 2.00
effect eat 0 20
look bottle 0.066 0.23 0.066 0.05 0.22 0.6
sold-by food cafe grocery fuel general bar

item ginger-beer
name Ginger beer
mass 0.4
price 6.00
effect eat 0 30
look bottle 0.066 0.23 0.066 0.55 0.3 0.05
sold-by bar

item fruit-punch
name Fruit punch
mass 0.35
price 9.00
effect eat 0.05 40
look cup 0.09 0.14 0.09 0.8 0.15 0.12
sold-by bar

item peanuts
name Bag of peanuts
mass 0.1
price 4.00
effect eat 0.1 10
look fruit-bag 0.1 0.14 0.07 0.7 0.45 0.16
sold-by bar grocery fuel

item coffee
name Cup of coffee
mass 0.3
price 4.50
effect eat 0 45
look cup 0.09 0.14 0.09 0.45 0.28 0.14
sold-by cafe food

item sandwich
name Sandwich
mass 0.25
price 9.00
effect eat 0.25 15
look sandwich 0.13 0.06 0.13 0.75 0.55 0.3
sold-by cafe food grocery bar

item fruit
name Bag of fruit
mass 0.6
price 5.00
effect eat 0.15 10
look fruit-bag 0.2 0.28 0.14 0.5 0.36 0.2
sold-by grocery food

item orange
name Orange
mass 0.2
price 0.75
effect eat 0.04 6
look round 0.075 0.075 0.075 0.9 0.32 0.03

item lemon
name Lemon
mass 0.12
price 0.60
effect eat 0.02 4
look round 0.06 0.06 0.08 0.9 0.67 0.03

item avocado
name Avocado
mass 0.2
price 1.50
effect eat 0.06 8
look round 0.07 0.07 0.1 0.03 0.05 0.015

item fig
name Fig
mass 0.05
price 0.80
effect eat 0.03 5
look round 0.045 0.05 0.045 0.06 0.02 0.065

item peach
name Peach
mass 0.15
price 1.00
effect eat 0.04 6
look round 0.07 0.07 0.07 0.84 0.25 0.08

item pomegranate
name Pomegranate
mass 0.3
price 2.00
effect eat 0.06 8
look round 0.09 0.09 0.09 0.45 0.025 0.027

item olives
name Handful of olives
mass 0.05
price 0.90
effect eat 0.02 4
look round 0.05 0.03 0.05 0.03 0.02 0.04

item acorn
name Acorn
mass 0.01
price 0.10
effect plant oak
look round 0.02 0.02 0.03 0.23 0.12 0.035
held

item tomatoes
name Tomatoes
mass 0.4
price 2.50
effect eat 0.06 8
look tomatoes 0.191 0.07 0.116 0.7 0.05 0.03

item lettuce
name Head of lettuce
mass 0.3
price 2.20
effect eat 0.04 6
look lettuce 0.158 0.122 0.158 0.2 0.45 0.08

item green-beans
name Green beans
mass 0.3
price 2.40
effect eat 0.05 7
look box 0.06 0.04 0.14 0.09 0.28 0.05

item ear-of-corn
name Ear of corn
mass 0.3
price 1.20
effect eat 0.05 8
look corn 0.1 0.047 0.2 0.85 0.55 0.08

item pumpkin
name Pumpkin
mass 4
price 7.00
effect eat 0.12 12
look pumpkin 0.265 0.242 0.269 0.78 0.22 0.02
held

item sunflower
name Sunflower
mass 0.1
price 2.00
effect none
look cut-flower 0.16 0.5 0.16 0.9 0.5 0.02
held

item tomato-seedlings
name Tomato seedlings
mass 0.5
price 4.50
effect sow tomatoes
look seedlings 0.4 0.26 0.14 0.1 0.3 0.06
held
sold-by hardware general

item lettuce-seedlings
name Lettuce seedlings
mass 0.5
price 4.50
effect sow lettuce
look seedlings 0.4 0.26 0.14 0.1 0.3 0.06
held
sold-by hardware general

item bean-seeds
name Bean seeds
mass 0.05
price 2.50
effect sow beans
look box 0.09 0.13 0.01 0.8 0.75 0.55
held
sold-by hardware general

item corn-seeds
name Corn seeds
mass 0.05
price 2.50
effect sow corn
look box 0.09 0.13 0.01 0.8 0.75 0.55
held
sold-by hardware general

item pumpkin-seeds
name Pumpkin seeds
mass 0.05
price 2.50
effect sow pumpkins
look box 0.09 0.13 0.01 0.8 0.75 0.55
held
sold-by hardware general

item sunflower-seeds
name Sunflower seeds
mass 0.05
price 2.50
effect sow sunflowers
look box 0.09 0.13 0.01 0.8 0.75 0.55
held
sold-by hardware general

item young-orange-tree
name Young orange tree
mass 6
price 38.00
effect plant orange
look staked-sapling 0.42 1.15 0.42 0.1 0.25 0.05
held
sold-by hardware

item young-lemon-tree
name Young lemon tree
mass 6
price 36.00
effect plant lemon
look staked-sapling 0.42 1.15 0.42 0.1 0.25 0.05
held
sold-by hardware

item young-avocado-tree
name Young avocado tree
mass 6
price 48.00
effect plant avocado
look staked-sapling 0.42 1.15 0.42 0.1 0.25 0.05
held
sold-by hardware

item young-fig-tree
name Young fig tree
mass 6
price 32.00
effect plant fig
look staked-sapling 0.42 1.15 0.42 0.1 0.25 0.05
held
sold-by hardware

item young-peach-tree
name Young peach tree
mass 6
price 34.00
effect plant peach
look staked-sapling 0.42 1.15 0.42 0.1 0.25 0.05
held
sold-by hardware

item young-pomegranate-tree
name Young pomegranate tree
mass 6
price 36.00
effect plant pomegranate
look staked-sapling 0.42 1.15 0.42 0.1 0.25 0.05
held
sold-by hardware

item young-olive-tree
name Young olive tree
mass 6
price 55.00
effect plant olive
look staked-sapling 0.42 1.15 0.42 0.1 0.25 0.05
held
sold-by hardware

item watering-can
name Watering can
mass 1
price 18.00
effect water
look watering-can 0.21 0.328 0.507 0.12 0.32 0.2
held
sold-by hardware general yard-sale

item sesame-balls
name Sesame balls
mass 0.15
price 6.00
effect eat 0.12 18
look round 0.085 0.085 0.085 0.62 0.32 0.08
sold-by lanterns

item steamed-buns
name Steamed buns
mass 0.25
price 8.00
effect eat 0.2 15
look egg-box 0.16 0.124 0.141 0.82 0.76 0.66
sold-by lanterns

item lucky-tangerine
name Lucky tangerine
mass 0.12
price 2.00
effect eat 0.05 8
look round 0.065 0.058 0.065 0.9 0.28 0.02
sold-by lanterns

item rice-dumplings
name Sweet rice dumplings
mass 0.15
price 7.00
effect eat 0.1 20
look round 0.07 0.06 0.07 0.85 0.45 0.55
sold-by blossom

item cherry-tart
name Cherry tart
mass 0.2
price 8.00
effect eat 0.15 15
look pie 0.13 0.04 0.13 0.5 0.03 0.06
sold-by blossom

item flower-lemonade
name Flower lemonade
mass 0.35
price 5.00
effect eat 0 40
look cup 0.09 0.14 0.09 0.85 0.5 0.62
sold-by blossom

item fish-taco
name Fish taco
mass 0.25
price 9.00
effect eat 0.25 12
look sandwich 0.15 0.06 0.1 0.8 0.58 0.2
sold-by seaside

item grilled-corn
name Grilled corn
mass 0.3
price 6.00
effect eat 0.15 15
look corn 0.186 0.047 0.221 0.85 0.6 0.08
sold-by seaside

item shaved-ice
name Shaved ice
mass 0.25
price 5.00
effect eat 0.03 35
look ice-cream-cone 0.09 0.271 0.09 0.1 0.45 0.85
sold-by seaside

item caramel-apple
name Caramel apple
mass 0.2
price 6.00
effect eat 0.1 20
look round 0.085 0.08 0.085 0.45 0.16 0.03
sold-by harvest

item pumpkin-pie-slice
name Slice of pumpkin pie
mass 0.2
price 7.00
effect eat 0.2 12
look sandwich 0.14 0.05 0.14 0.75 0.3 0.05
sold-by harvest

item hot-cider
name Hot cider
mass 0.35
price 5.00
effect eat 0.02 40
look cup 0.09 0.14 0.09 0.5 0.22 0.05
sold-by harvest

item rose
name Rose
mass 0.02
price 0.50
effect none
look cut-flower 0.09 0.31 0.09 0.56 0.02 0.03
held

item daisy
name Daisy
mass 0.02
price 0.50
effect none
look cut-flower 0.09 0.27 0.09 0.86 0.82 0.7
held

item geranium
name Geranium
mass 0.02
price 0.50
effect none
look cut-flower 0.1 0.24 0.1 0.62 0.04 0.08
held

item lavender
name Sprig of lavender
mass 0.02
price 0.50
effect none
look cut-flower 0.06 0.32 0.06 0.26 0.16 0.5
held

item lily-of-the-nile
name Lily of the Nile
mass 0.02
price 0.50
effect none
look cut-flower 0.12 0.42 0.12 0.13 0.18 0.58
held

item bird-of-paradise
name Bird of paradise
mass 0.02
price 0.50
effect none
look cut-flower 0.13 0.45 0.13 0.85 0.24 0.02
held

item poppy
name California poppy
mass 0.02
price 0.50
effect none
look cut-flower 0.08 0.25 0.08 0.9 0.27 0.01
held

item mustard-flower
name Sprig of mustard
mass 0.02
price 0.50
effect none
look cut-flower 0.08 0.36 0.08 0.8 0.6 0.03
held

item sand-verbena
name Sand verbena
mass 0.02
price 0.50
effect none
look cut-flower 0.07 0.2 0.07 0.55 0.06 0.3
held

item brittlebush-daisy
name Brittlebush daisy
mass 0.02
price 0.50
effect none
look cut-flower 0.08 0.28 0.08 0.85 0.55 0.02
held

item ice-cream
name Ice cream cone
mass 0.15
price 4.00
effect eat 0.05 25

item first-aid-kit
name First aid kit
mass 0.8
price 24.00
effect eat 1 0
look first-aid-kit 0.26 0.2 0.09 0.03 0.35 0.13
sold-by grocery hardware general sport

item beach-towel
name Beach towel
mass 0.5
price 22.00
effect none
look towel 0.4 0.13 0.13 0.05 0.35 0.5
sold-by clothing general sport yard-sale

item sweets
name Bag of sweets
mass 0.1
price 3.00
effect eat 0.05 15

item parcel
name Parcel
mass 3
price 0
effect none
look carton 0.34 0.24 0.26 0.5 0.36 0.2

item goods-box
name Box of goods
mass 8
price 0
effect none
look carton 0.5 0.36 0.4 0.45 0.31 0.17

item order
name Bag with an order
mass 1.5
price 0
effect none
look fruit-bag 0.24 0.3 0.18 0.62 0.46 0.28

item rope
name Coil of rope
mass 2.5
price 35.00
effect none
look rope-coil 0.36 0.11 0.36 0.6 0.45 0.22
sold-by hardware sport yard-sale

item snorkel-set
name Mask and snorkel
mass 0.7
price 45.00
effect air 30
look snorkel 0.24 0.4 0.13 0.05 0.3 0.6
sold-by sport yard-sale

item scuba-set
name Scuba set
mass 16
price 780.00
effect air 2400
look scuba-tank 0.3 0.68 0.28 0.75 0.6 0.05
sold-by sport

item fuel-can
name Can of jet fuel
mass 5
price 30.00
effect fuel 0.5
look jerry-can 0.17 0.4 0.32 0.12 0.2 0.1
sold-by fuel hardware

item parachute
name Parachute
mass 9
price 1900.00
effect gear parachute
look pack 0.36 0.5 0.24 0.05 0.12 0.35
sold-by sport

item wingsuit
name Wingsuit
mass 2
price 1400.00
effect gear wingsuit
look pack 0.34 0.42 0.2 0.6 0.08 0.05
sold-by sport

item jetpack
name Jetpack
mass 38
price 48000.00
effect gear jetpack
look jetpack 0.5 0.72 0.3 0.7 0.7 0.68
sold-by sport

item grappling-line
name Grappling line
mass 3.5
price 260.00
effect gear grapple
look grapnel 0.3 0.2 0.34 0.4 0.4 0.42
sold-by sport hardware

item fishing-rod
name Fishing rod
mass 0.9
price 45.00
effect gear rod
look fishing-rod 0.07 0.12 1.8 0.05 0.12 0.2
sold-by sport general hardware yard-sale

item metal-detector
name Metal detector
mass 1.4
price 85.00
effect gear detector
look detector 0.24 0.2 1.35 0.62 0.4 0.03
held
sold-by sport hardware yard-sale

item surfboard
name Surfboard
mass 3.2
price 320.00
effect gear board
look surfboard 0.54 0.2 1.95 0.8 0.75 0.6
sold-by sport yard-sale

item sun-hat
name Sun hat
mass 0.1
price 18.00
look sun-hat 0.4 0.13 0.42 0.75 0.6 0.3
worn head 0
sold-by clothing general yard-sale

item torch
name Torch
mass 0.3
price 15.00
effect light 40
look torch 0.056 0.056 0.22 0.08 0.08 0.09
held
swing 1.1 0.05 1
sold-by hardware general yard-sale

item bat
name Wooden bat
mass 0.95
price 38.00
look bat 0.066 0.066 0.84 0.6 0.4 0.2
held
swing 1.8 0.6 1.7
sold-by sport general yard-sale

item crowbar
name Crowbar
mass 2.3
price 24.00
look crowbar 0.03 0.11 0.65 0.06 0.09 0.3
held
swing 2 0.45 2.1
sold-by hardware

item broom
name Broom
mass 0.8
price 14.00
look broom 0.32 0.055 1.3 0.55 0.42 0.12
held
swing 0.8 0.9 1.5
sold-by hardware grocery general yard-sale

item lumber
name Lumber
mass 4
price 14.00
effect build
look panel 0.4 0.05 1.1 0.62 0.43 0.24
held
sold-by hardware

item sand-bucket
name Bucket and spade
mass 0.5
price 12.00
effect mould
look beach-bucket 0.2 0.26 0.2 0.1 0.35 0.75
held
sold-by general sport yard-sale

item spade
name Spade
mass 1.9
price 28.00
effect dig
look spade 0.18 0.06 1 0.42 0.43 0.45
held
swing 1.7 0.7 2.2
sold-by hardware general yard-sale

item cycle-helmet
name Cycle helmet
mass 0.35
price 55.00
look cycle-helmet 0.26 0.18 0.31 0.8 0.8 0.82
worn head 0.6
sold-by sport yard-sale

item padded-jacket
name Padded jacket
mass 1.6
price 140.00
look jacket 0.62 0.62 0.12 0.09 0.1 0.12
worn body 0.45
sold-by clothing sport yard-sale

item red-shirt
name Red shirt
mass 0.2
price 24.00
look shirt 0.66 0.62 0.05 0.6 0.05 0.05
worn body 0
sold-by clothing yard-sale

item yellow-raincoat
name Yellow raincoat
mass 0.7
price 65.00
look jacket 0.62 0.68 0.1 0.85 0.6 0.04
worn body 0.1
sold-by clothing yard-sale

item knee-pads
name Knee pads
mass 0.5
price 32.00
look knee-pads 0.36 0.2 0.22 0.05 0.05 0.06
worn legs 0.5
sold-by sport hardware yard-sale

item tennis-ball
name Tennis ball
mass 0.058
price 2.50
look tennis-ball 0.067 0.067 0.067 0.6 0.8 0.08
held
flies 0.0335 0.55 0.6
strikes smart 0.15
sold-by sport general yard-sale

item rubber-balls
name Rubber balls
mass 0.006
price 0.25
pack 20
look round 0.03 0.03 0.03 0.5 0.12 0.1
flies 0.01 0.47 0.5
strikes smart 0.35
sold-by sport

item slingshot
name Slingshot
mass 0.2
price 19.00
look slingshot 0.13 0.2 0.05 0.35 0.2 0.08
held
fires rubber-balls 38 0.9
sold-by sport

item arrows
name Arrows
mass 0.025
price 6.00
pack 6
look arrow 0.038 0.034 0.74 0.5 0.35 0.16
flies 0.004 1.4 0.1
strikes smart 1.4
sold-by sport

item bow
name Bow
mass 1.1
price 165.00
look bow 0.05 1.3 0.24 0.32 0.14 0.05
held
fires arrows 76 1.4
sold-by sport

item pepper-charges
name Pepper charges
mass 0.004
price 1.50
pack 10
look round 0.07 0.07 0.07 0.85 0.4 0.12
flies 0.045 1.1 0
strikes sting 6
sold-by sport hardware

item pepper-spray
name Pepper spray
mass 0.09
price 16.00
look pepper-spray 0.05 0.16 0.05 0.1 0.1 0.11
held
fires pepper-charges 15 0.7
sold-by sport hardware

item handcuffs
name Handcuffs
mass 0.25
price 28.00
look handcuffs 0.2 0.02 0.09 0.55 0.56 0.58
sold-by sport hardware

item paint-balls
name Paint balls
mass 0.003
price 0.10
pack 100
look round 0.03 0.03 0.03 0.85 0.1 0.45
flies 0.0086 0.47 0
strikes paint
sold-by sport

item paint-marker
name Paint marker
mass 1.4
price 120.00
look paint-marker 0.08 0.26 0.52 0.1 0.3 0.45
held
fires paint-balls 80 0.25
sold-by sport

item folded-net
name Folded net
mass 0.45
price 12.00
look net-bundle 0.22 0.1 0.2 0.3 0.4 0.3
flies 0.35 1 0
strikes hold 8
sold-by sport hardware

item net-launcher
name Net launcher
mass 1.9
price 310.00
look net-launcher 0.13 0.22 0.56 0.75 0.4 0.05
held
fires folded-net 19 2.5
sold-by sport

item tent
name Tent
mass 1.9
price 89.00
look box 0.17 0.17 0.46 0.62 0.24 0.08
effect tent
sold-by sport yard-sale

item skateboard
name Skateboard
mass 2.6
price 78.00
look skateboard 0.21 0.12 0.8 0.75 0.2 0.12
effect skateboard
sold-by sport yard-sale

item roller-skates
name Roller skates
mass 2.9
price 64.00
look roller-skates 0.27 0.28 0.3 0.82 0.8 0.76
effect skates
sold-by sport yard-sale

item cutters
name Bolt cutters
mass 2.4
price 38.00
look cutters 0.17 0.045 0.64 0.7 0.12 0.1
effect cut
sold-by hardware

item wrench
name Wrench
mass 1.4
price 26.00
look wrench 0.075 0.018 0.42 0.42 0.43 0.46
effect unbolt
sold-by hardware

item sledgehammer
name Sledgehammer
mass 4.5
price 46.00
look sledgehammer 0.17 0.07 0.88 0.1 0.11 0.13
effect demolish
sold-by hardware

item axe
name Axe
mass 2.1
price 36.00
effect fell
look axe 0.17 0.03 0.78 0.5 0.33 0.14
held
swing 1.6 0.5 2
sold-by hardware

item binoculars
name Binoculars
mass 0.7
price 85.00
effect look
look binoculars 0.17 0.07 0.16 0.05 0.06 0.05
held
sold-by sport general yard-sale

item line-launcher
name Line launcher
mass 3.2
price 240.00
effect line
look line-launcher 0.12 0.17 0.6 0.7 0.12 0.08
held
sold-by hardware sport

item spike-strip
name Spike strip
mass 4
price 60.00
look spike-strip 3 0.06 0.3 0.1 0.1 0.1
effect spikes
sold-by hardware

item repair-kit
name Repair kit
mass 3
price 85.00
effect mend 0.35
look toolbox 0.44 0.24 0.2 0.6 0.06 0.04
sold-by hardware fuel

item car-paint-blue
name Car paint, blue
mass 1.5
price 24.00
effect paint 0.08 0.2 0.55
look paint-tin 0.19 0.24 0.18 0.08 0.2 0.55
sold-by hardware fuel

item car-paint-green
name Car paint, green
mass 1.5
price 24.00
effect paint 0.07 0.32 0.16
look paint-tin 0.19 0.24 0.18 0.07 0.32 0.16
sold-by hardware fuel

item car-paint-orange
name Car paint, orange
mass 1.5
price 24.00
effect paint 0.85 0.32 0.05
look paint-tin 0.19 0.24 0.18 0.85 0.32 0.05
sold-by hardware fuel

item car-paint-white
name Car paint, white
mass 1.5
price 24.00
effect paint 0.88 0.88 0.86
look paint-tin 0.19 0.24 0.18 0.88 0.88 0.86
sold-by hardware fuel

item car-paint-black
name Car paint, black
mass 1.5
price 24.00
effect paint 0.03 0.03 0.035
look paint-tin 0.19 0.24 0.18 0.03 0.03 0.035
sold-by hardware fuel

item car-paint-yellow
name Car paint, yellow
mass 1.5
price 24.00
effect paint 0.9 0.68 0.08
look paint-tin 0.19 0.24 0.18 0.9 0.68 0.08
sold-by hardware fuel

item car-jack
name Car jack
mass 7
price 48.00
effect jack
look car-jack 0.3 0.43 0.9 0.55 0.04 0.03
sold-by hardware fuel

item spare-wheel
name Spare wheel
mass 15
price 70.00
effect wheel
look spare-wheel 0.65 0.21 0.65 0.5 0.51 0.53
sold-by hardware fuel

item petrol-can
name Can of petrol
mass 8
price 24.00
effect petrol 10
look jerry-can 0.17 0.4 0.32 0.6 0.05 0.04
sold-by fuel hardware

item engine-kit
name Engine tuning kit
mass 6
price 420.00
effect tune engine
look engine-kit 0.42 0.18 0.3 0.1 0.14 0.3
sold-by hardware fuel

item brake-kit
name Sport brakes
mass 9
price 260.00
effect tune brakes
look brake-kit 0.34 0.16 0.36 0.65 0.06 0.05
sold-by hardware fuel

item sport-tyres
name Sport tyres
mass 14
price 340.00
effect tune tyres
look tyre 0.64 0.21 0.64 0.03 0.03 0.035
sold-by hardware fuel

item pet-treats
name Pet treats
mass 0.03
price 0.60
pack 10
effect treat
look round 0.05 0.03 0.05 0.35 0.18 0.07
sold-by grocery general

item pet-whistle
name Pet whistle
mass 0.02
price 6.00
effect whistle
look box 0.02 0.02 0.06 0.6 0.6 0.62
sold-by general

item shelter-dog
name Shelter dog in a carrier
mass 6
price 120.00
effect pet dog
look carton 0.4 0.42 0.6 0.35 0.4 0.45
sold-by general

item shelter-cat
name Shelter cat in a carrier
mass 5
price 75.00
effect pet cat
look carton 0.3 0.32 0.46 0.5 0.35 0.45
sold-by general

item shelter-rabbit
name Shelter rabbit in a carrier
mass 3
price 40.00
effect pet rabbit
look carton 0.28 0.3 0.4 0.35 0.5 0.35
sold-by general

item shelter-parrot
name Shelter parrot in a cage
mass 2.5
price 160.00
effect pet parrot
look carton 0.32 0.44 0.32 0.55 0.5 0.3
sold-by general

item prize-tickets
name Prize ticket
mass 0.002
price 0.00
effect none

item plush-dolphin
name Plush dolphin
mass 0.2
price 6.00
effect none
look plush-dolphin 0.18 0.18 0.4 0.12 0.32 0.6
held

item plush-octopus
name Plush octopus
mass 0.2
price 6.00
effect none
look plush-octopus 0.29 0.24 0.29 0.55 0.16 0.5
held

item toy-bear
name Teddy bear
mass 0.25
price 6.00
effect none
look teddy-bear 0.28 0.38 0.25 0.55 0.28 0.1
held

item toy-robot
name Toy robot
mass 0.3
price 8.00
effect none
look toy-robot 0.2 0.31 0.1 0.6 0.08 0.05
held

item small-beach-ball
name Beach ball
mass 0.1
price 5.00
effect none
look beach-ball 0.3 0.3 0.3 0.8 0.1 0.08
held

item large-bear
name Large bear
mass 1.2
price 20.00
effect none
look teddy-bear 0.5 0.68 0.44 0.8 0.5 0.12
held

item large-octopus
name Large octopus
mass 1.0
price 20.00
effect none
look plush-octopus 0.62 0.5 0.62 0.1 0.45 0.55
held

item giant-bear
name Giant bear
mass 3.5
price 60.00
effect none
look teddy-bear 0.81 1.1 0.71 0.75 0.18 0.3
held

item giant-dolphin
name Giant dolphin
mass 3.0
price 60.00
effect none
look plush-dolphin 0.52 0.52 1.15 0.1 0.4 0.7
held
";

/// A set of item definitions, by identifier.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Catalogue {
    items: BTreeMap<String, Item>,
}

fn number(word: Option<&str>, what: &str) -> Result<f64, String> {
    let word = word.ok_or_else(|| format!("{what} is missing"))?;
    match word.parse::<f64>() {
        Ok(value) if value.is_finite() && value >= 0.0 => Ok(value),
        _ => Err(format!("{what} is not a number from zero up: {word:?}")),
    }
}

fn share(word: Option<&str>, what: &str) -> Result<f64, String> {
    let share = number(word, what)?;
    if share > 1.0 {
        return Err(format!("{what} is 0 to 1"));
    }
    Ok(share)
}

/// Fails when a line has more words than it takes.
fn ends<'a>(mut words: impl Iterator<Item = &'a str>) -> Result<(), String> {
    match words.next() {
        Some(word) => Err(format!("too many words, from {word:?}")),
        None => Ok(()),
    }
}

fn look(words: &str) -> Result<Look, String> {
    let mut words = words.split_whitespace();
    let shape = match words.next() {
        Some("box") => LookShape::Box,
        Some("round") => LookShape::Round,
        Some("spade") => LookShape::Spade,
        Some("detector") => LookShape::Detector,
        other => match other.and_then(Prop::from_word) {
            Some(prop) => LookShape::Model(prop),
            None => {
                return Err(format!(
                    "a look is box, round, spade, detector or the name of a model, not {other:?}"
                ));
            }
        },
    };
    let mut three = |what: &str| -> Result<[f32; 3], String> {
        let mut values = [0.0; 3];
        for value in &mut values {
            *value = number(words.next(), what)? as f32;
        }
        Ok(values)
    };
    let look = Look {
        shape,
        size_m: three("a size in metres")?,
        color: three("a share of a colour")?,
    };
    ends(words)?;
    Ok(look)
}

fn worn(words: &str) -> Result<Worn, String> {
    let mut words = words.split_whitespace();
    let word = words.next().ok_or("where it is worn is missing")?;
    let at = WornAt::ALL
        .into_iter()
        .find(|at| at.word() == word)
        .ok_or_else(|| format!("nothing is worn at {word:?}"))?;
    let guards = share(words.next(), "the share of a blow it takes")?;
    ends(words)?;
    Ok(Worn { at, guards })
}

fn swing(words: &str) -> Result<Swing, String> {
    let mut words = words.split_whitespace();
    let swing = Swing {
        harm_times: number(words.next(), "the times the harm")?,
        reach_m: number(words.next(), "the added reach in metres")?,
        wait_times: number(words.next(), "the times the wait")?,
    };
    ends(words)?;
    Ok(swing)
}

/// How something flies, with what it does to whoever it hits still to be
/// said: until then it does nothing.
fn flight(words: &str) -> Result<Flight, String> {
    let mut words = words.split_whitespace();
    let radius_m = number(words.next(), "the radius in metres")?;
    if radius_m <= 0.0 {
        return Err("the radius is more than zero".to_owned());
    }
    let flight = Flight {
        radius_m,
        drag: number(words.next(), "the drag coefficient")?,
        bounce: share(words.next(), "the share of speed a bounce keeps")?,
        strike: Strike::Smart { harm_times: 0.0 },
    };
    ends(words)?;
    Ok(flight)
}

fn strike(words: &str) -> Result<Strike, String> {
    let mut words = words.split_whitespace();
    let strike = match words.next() {
        Some("smart") => Strike::Smart {
            harm_times: number(words.next(), "the times the harm")?,
        },
        Some("paint") => Strike::Paint,
        Some("hold") => Strike::Hold {
            seconds: number(words.next(), "the time in seconds")?,
        },
        Some("sting") => Strike::Sting {
            seconds: number(words.next(), "the time in seconds")?,
        },
        other => {
            let known = "smart, paint, hold or sting";
            return Err(format!("it strikes {known}, not {other:?}"));
        }
    };
    ends(words)?;
    Ok(strike)
}

fn launcher(words: &str) -> Result<Launcher, String> {
    let mut words = words.split_whitespace();
    let shot = words
        .next()
        .filter(|word| is_id(word))
        .ok_or("the item it fires is missing")?
        .to_owned();
    let launcher = Launcher {
        shot,
        speed_m_s: number(words.next(), "the speed in metres per second")?,
        every_s: number(words.next(), "the wait in seconds")?,
    };
    ends(words)?;
    Ok(launcher)
}

fn effect(words: &str) -> Result<Effect, String> {
    let mut words = words.split_whitespace();
    let kind = words.next().ok_or("the effect is missing")?;
    let effect = match kind {
        "none" => Effect::None,
        "eat" => {
            let health = number(words.next(), "the share of health")?;
            if health > 1.0 {
                return Err("the share of health is 0 to 1".to_owned());
            }
            Effect::Eat {
                health,
                stamina_s: number(words.next(), "the stamina in seconds")?,
            }
        }
        "air" => Effect::Air {
            seconds: number(words.next(), "the time in seconds")?,
        },
        "fuel" => {
            let share = number(words.next(), "the share of a tank")?;
            if share > 1.0 {
                return Err("the share of a tank is 0 to 1".to_owned());
            }
            Effect::Fuel { share }
        }
        "gear" => {
            let word = words.next().ok_or("the gear is missing")?;
            Effect::Gear(GearKind::from_word(word).ok_or_else(|| format!("unknown gear {word:?}"))?)
        }
        "light" => Effect::Light {
            reach_m: number(words.next(), "the reach in metres")?,
        },
        "cut" => Effect::Cut,
        "unbolt" => Effect::Unbolt,
        "demolish" => Effect::Demolish,
        "spikes" => Effect::Spikes,
        "dig" => Effect::Dig,
        "build" => Effect::Build,
        "mould" => Effect::Mould,
        "fell" => Effect::Fell,
        "look" => Effect::Look,
        "line" => Effect::Line,
        "tent" => Effect::Tent,
        "skateboard" => Effect::Skateboard,
        "skates" => Effect::Skates,
        "mend" => Effect::Mend {
            share: share(words.next(), "the share of its strength")?,
        },
        "paint" => {
            let mut rgb = [0.0; 3];
            for (part, what) in rgb.iter_mut().zip(["red", "green", "blue"]) {
                *part = share(words.next(), &format!("the share of {what}"))? as f32;
            }
            Effect::Paint { rgb }
        }
        "petrol" => Effect::Petrol {
            litres: number(words.next(), "the litres")?,
        },
        "jack" => Effect::Jack,
        "wheel" => Effect::Wheel,
        "tune" => {
            let word = words.next().ok_or("the part is missing")?;
            Effect::Tune(
                CarPart::ALL
                    .into_iter()
                    .find(|part| part.word() == word)
                    .ok_or_else(|| format!("unknown part {word:?}"))?,
            )
        }
        "pet" => {
            let word = words.next().ok_or("the animal is missing")?;
            Effect::Pet(
                Companion::ALL
                    .into_iter()
                    .find(|animal| animal.word() == word)
                    .ok_or_else(|| format!("unknown pet {word:?}"))?,
            )
        }
        "treat" => Effect::Treat,
        "whistle" => Effect::Whistle,
        "water" => Effect::Water,
        "sow" => {
            let word = words.next().ok_or("what is sown is missing")?;
            Effect::Sow(Crop::from_word(word).ok_or_else(|| format!("unknown crop {word:?}"))?)
        }
        "plant" => {
            let word = words.next().ok_or("the tree is missing")?;
            let tree = YoungTree::from_word(word);
            Effect::Plant(tree.ok_or_else(|| format!("unknown young tree {word:?}"))?)
        }
        other => return Err(format!("unknown effect {other:?}")),
    };
    if words.next().is_some() {
        return Err(format!("too many words for effect {kind:?}"));
    }
    Ok(effect)
}

fn is_id(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

impl Catalogue {
    /// Reads item definitions from text.
    ///
    /// Each item starts with `item ID` and is followed by `name TEXT`,
    /// `mass KILOGRAMS`, `price DOLLARS`, `effect ...` and `sold-by KIND
    /// ...`. Effects are `none`, `eat HEALTH STAMINA_SECONDS`, `air
    /// SECONDS`, `fuel SHARE`, `gear parachute|wingsuit|jetpack|grapple|rod`,
    /// `light METRES`, `cut`, `spikes`, `dig`, `tent`, `skateboard`, `skates`, `mend SHARE`, `paint RED
    /// GREEN BLUE`, `petrol LITRES`, `tune engine|brakes|tyres`, `pet dog|cat|rabbit|parrot`, `treat`,
    /// `whistle`, `water`, `sow tomatoes|lettuce|beans|corn|pumpkins|sunflowers` and `plant
    /// orange|lemon|avocado|fig|peach|pomegranate|olive|oak`.
    ///
    /// `pack COUNT` says how many are sold together. What can be held, worn, thrown or fired says so with more lines:
    /// `look box|round|spade|detector WIDTH HEIGHT LENGTH RED GREEN BLUE`, `held`, `worn
    /// head|body|legs SHARE_GUARDED`, `swing HARM_TIMES REACH_METRES
    /// WAIT_TIMES`, `flies RADIUS_METRES DRAG BOUNCE` followed by `strikes
    /// smart HARM_TIMES|paint|hold SECONDS`, and `fires ITEM SPEED_M_S
    /// EVERY_SECONDS`. `breaks glass|pottery|plastic|wood|food` says what it breaks as when it
    /// comes down hard.
    ///
    /// Blank lines and lines starting with `#` are ignored. An item
    /// without a name, a mass or a price is an error, as is an identifier
    /// used twice.
    pub fn parse(text: &str) -> Result<Self, CatalogueError> {
        let mut items = BTreeMap::new();
        let mut open: Option<(usize, Item, [bool; 3])> = None;
        let close = |open: Option<(usize, Item, [bool; 3])>,
                     items: &mut BTreeMap<String, Item>|
         -> Result<(), CatalogueError> {
            let Some((line, item, seen)) = open else {
                return Ok(());
            };
            for (given, what) in seen.into_iter().zip(["name", "mass", "price"]) {
                if !given {
                    return Err(CatalogueError {
                        line,
                        reason: format!("item {:?} has no {what}", item.id),
                    });
                }
            }
            if items.contains_key(&item.id) {
                return Err(CatalogueError {
                    line,
                    reason: format!("item {:?} is defined twice", item.id),
                });
            }
            items.insert(item.id.clone(), item);
            Ok(())
        };
        for (index, raw) in text.lines().enumerate() {
            let line = index + 1;
            let raw = raw.trim();
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            let (word, rest) = raw.split_once(char::is_whitespace).unwrap_or((raw, ""));
            let rest = rest.trim();
            let problem = |reason: String| CatalogueError { line, reason };
            if word == "item" {
                close(open.take(), &mut items)?;
                if !is_id(rest) {
                    return Err(problem(format!(
                        "an item's identifier is lower-case letters, digits and hyphens, not {rest:?}"
                    )));
                }
                open = Some((
                    line,
                    Item {
                        id: rest.to_owned(),
                        name: String::new(),
                        mass_kg: 0.0,
                        price_cents: 0,
                        effect: Effect::None,
                        pack: 1,
                        sold_by: Vec::new(),
                        look: None,
                        held: false,
                        worn: None,
                        swing: Swing::BARE,
                        flight: None,
                        launcher: None,
                        breaks: None,
                    },
                    [false; 3],
                ));
                continue;
            }
            let Some((_, item, seen)) = open.as_mut() else {
                return Err(problem(format!("{word:?} comes before any item")));
            };
            match word {
                "name" => {
                    if rest.is_empty() {
                        return Err(problem("the name is empty".to_owned()));
                    }
                    item.name = rest.to_owned();
                    seen[0] = true;
                }
                "mass" => {
                    item.mass_kg = number(Some(rest), "the mass in kilograms").map_err(problem)?;
                    seen[1] = true;
                }
                "price" => {
                    let dollars = number(Some(rest), "the price in dollars").map_err(problem)?;
                    item.price_cents = (dollars * 100.0).round() as i64;
                    seen[2] = true;
                }
                "effect" => item.effect = effect(rest).map_err(problem)?,
                "pack" => {
                    item.pack = rest.parse().ok().filter(|pack| *pack > 0).ok_or_else(|| {
                        problem(format!("a pack is a number from 1, not {rest:?}"))
                    })?;
                }
                "look" => item.look = Some(look(rest).map_err(problem)?),
                "held" => {
                    ends(rest.split_whitespace()).map_err(problem)?;
                    item.held = true;
                }
                "worn" => item.worn = Some(worn(rest).map_err(problem)?),
                "swing" => item.swing = swing(rest).map_err(problem)?,
                "flies" => item.flight = Some(flight(rest).map_err(problem)?),
                "strikes" => {
                    let strike = strike(rest).map_err(problem)?;
                    match &mut item.flight {
                        Some(flight) => flight.strike = strike,
                        None => {
                            return Err(problem("only something that flies strikes".to_owned()));
                        }
                    }
                }
                "fires" => item.launcher = Some(launcher(rest).map_err(problem)?),
                "breaks" => {
                    item.breaks = Some(Brittle::from_word(rest).ok_or_else(|| {
                        let words = Brittle::ALL.iter().map(|it| it.word());
                        let words = words.collect::<Vec<_>>().join(", ");
                        problem(format!("something breaks as one of {words}, not {rest:?}"))
                    })?);
                }
                "sold-by" => {
                    item.sold_by = rest.split_whitespace().map(str::to_owned).collect();
                }
                other => return Err(problem(format!("unknown word {other:?}"))),
            }
        }
        close(open.take(), &mut items)?;
        Ok(Self { items })
    }

    /// The items that come with the framework.
    pub fn built_in() -> Self {
        // The texts are constants checked by a test, so they always read.
        let mut items = Self::parse(BUILT_IN_ITEMS).unwrap_or_default();
        items.extend(Self::parse(SHELF_ITEMS).unwrap_or_default());
        items
    }

    /// Lays another catalogue over this one: its items are added, and
    /// replace any here with the same identifier.
    pub fn extend(&mut self, other: Catalogue) {
        self.items.extend(other.items);
    }

    /// Takes an item out. Gives false if there was none with this identifier.
    pub fn remove(&mut self, id: &str) -> bool {
        self.items.remove(id).is_some()
    }

    /// The item with this identifier.
    pub fn get(&self, id: &str) -> Option<&Item> {
        self.items.get(id)
    }

    /// The item that a model on a shelf is.
    pub fn good(&self, prop: Prop) -> Option<&Item> {
        self.get(prop.word())
    }

    /// The model on a shelf that an item is, if it is one.
    pub fn good_of(&self, item: &Item) -> Option<Prop> {
        match item.look?.shape {
            LookShape::Model(prop) if prop.word() == item.id => Some(prop),
            _ => None,
        }
    }

    /// Every item, in order of identifier.
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.items.values()
    }

    /// How many items are defined.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// True when no item is defined.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The items a kind of shop sells, in order of identifier.
    pub fn sold_by<'a>(&'a self, shop_kind: &'a str) -> impl Iterator<Item = &'a Item> {
        self.items
            .values()
            .filter(move |item| item.sold_by.iter().any(|kind| kind == shop_kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_items_read_and_cover_every_gear() {
        let catalogue = Catalogue::parse(BUILT_IN_ITEMS).unwrap();
        let written = BUILT_IN_ITEMS.lines();
        let written = written.filter(|line| line.starts_with("item ")).count();
        assert_eq!(catalogue.len(), written);
        for gear in GearKind::ALL {
            assert!(
                catalogue
                    .items()
                    .any(|item| item.effect == Effect::Gear(gear)),
                "nothing gives {gear:?}"
            );
        }
        let water = catalogue.get("water").unwrap();
        assert_eq!(water.price_cents, 200);
        assert_eq!(
            water.effect,
            Effect::Eat {
                health: 0.0,
                stamina_s: 20.0
            }
        );
        assert!(catalogue.sold_by("cafe").any(|item| item.id == "coffee"));
        assert!(!catalogue.sold_by("cafe").any(|item| item.id == "jetpack"));
        let goods = Catalogue::parse(SHELF_ITEMS).unwrap();
        assert_eq!(Catalogue::built_in().len(), catalogue.len() + goods.len());
        for item in goods.items() {
            let thrown = item.held && item.look.is_some() && item.flight.is_some();
            assert!(thrown && item.sold_by.is_empty(), "{}", item.id);
            let prop = Prop::from_word(&item.id).unwrap();
            assert_eq!(goods.good(prop), Some(item));
        }
    }

    #[test]
    fn whatever_is_fired_is_sold_and_flies_and_what_is_held_or_worn_has_a_look() {
        let catalogue = Catalogue::built_in();
        for item in catalogue.items() {
            if item.held || item.worn.is_some() || item.flight.is_some() {
                assert!(item.look.is_some(), "{} has no look", item.id);
            }
            if let Some(launcher) = &item.launcher {
                let shot = catalogue.get(&launcher.shot).unwrap();
                assert!(item.held && shot.flight.is_some(), "{}", item.id);
                // Whoever sells it sells what it fires.
                assert!(
                    item.sold_by.iter().all(|shop| shot.sold_by.contains(shop)),
                    "{}",
                    item.id
                );
            }
        }
        let bat = catalogue.get("bat").unwrap();
        assert!(bat.swing.harm_times > 1.0 && bat.swing.reach_m > 0.0);
        assert_eq!(catalogue.get("water").unwrap().swing, Swing::BARE);
        assert_eq!(
            catalogue.get("folded-net").unwrap().flight.unwrap().strike,
            Strike::Hold { seconds: 8.0 }
        );
    }

    #[test]
    fn mistakes_are_reported_with_their_line() {
        for (text, line, word) in [
            ("name Thing", 1, "before any item"),
            ("item Bad Id", 1, "identifier"),
            ("item a\nname A\nmass 1", 1, "no price"),
            ("item a\nname A\nmass heavy\nprice 1", 3, "mass"),
            (
                "item a\nname A\nmass 1\nprice 1\neffect gear wings",
                5,
                "gear",
            ),
            (
                "item a\nname A\nmass 1\nprice 1\neffect eat 2 0",
                5,
                "0 to 1",
            ),
            ("item a\nworn tail 0", 2, "tail"),
            ("item a\nworn head 2", 2, "0 to 1"),
            ("item a\nlook box 1 1 1 0 0", 2, "colour"),
            ("item a\nstrikes paint", 2, "flies"),
            ("item a\nflies 0 1 1", 2, "radius"),
            ("item a\nfires b", 2, "speed"),
            ("item a\nheld tight", 2, "too many"),
            ("item a\npack 0", 2, "from 1"),
            ("item a\nbreaks air", 2, "glass"),
            (
                "item a\nname A\nmass 1\nprice 1\ncolour red",
                5,
                "unknown word",
            ),
            (
                "item a\nname A\nmass 1\nprice 1\nitem a\nname B\nmass 1\nprice 1",
                5,
                "twice",
            ),
        ] {
            let error = Catalogue::parse(text).unwrap_err();
            assert_eq!(error.line, line, "{text:?}: {error}");
            assert!(error.reason.contains(word), "{text:?}: {error}");
        }
    }

    #[test]
    fn a_later_catalogue_adds_and_replaces() {
        let mut catalogue = Catalogue::built_in();
        let before = catalogue.len();
        let more =
            Catalogue::parse("item water\nname Spring water\nmass 0.5\nprice 3\n\nitem box-kite\nname Kite\nmass 0.4\nprice 25\nsold-by sport")
                .unwrap();
        catalogue.extend(more);
        assert_eq!(catalogue.len(), before + 1);
        assert_eq!(catalogue.get("water").unwrap().name, "Spring water");
        assert!(catalogue.get("box-kite").is_some());
    }
}
