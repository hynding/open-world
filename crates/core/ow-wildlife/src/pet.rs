//! Pets: dogs, cats, rabbits and parrots that belong to somebody.
//!
//! A pet is a mood and a few habits. A stray sits and waits to be
//! befriended. Once it has an owner it follows them: at heel, running to
//! catch up, sitting when they stand about. Told to stay, it stays. What
//! goes on foot will not go into deep water, and waits at the edge; it
//! waits too when its owner goes where it cannot follow, comes running
//! when they are back, and finds them again when they come back somewhere
//! else. When the ground shakes it cowers.
//!
//! The kinds differ in their [`Habits`]. A cat takes its time before it
//! gets up to follow, and strolls about while its owner stands; the better
//! it knows them the sooner it comes. A parrot flies round its owner and
//! sits on their shoulder when they stand.
//!
//! The model moves the pet over flat ground in metres east and north
//! of wherever its owner stands. The caller keeps it on the ground and
//! out of the water.

use crate::species::CATS;
use ow_rules::rule_struct;
use std::f64::consts::TAU;

rule_struct! {
    /// How a pet dog behaves. The defaults are a middle-sized dog.
    pub struct DogRules under "dog" {
        /// 1 puts a stray dog near where a session starts; 0 leaves it out.
        present: 1.0,
        /// How fast it trots at heel, in metres per second.
        trot_m_s: 2.2,
        /// How fast it runs to catch up, in metres per second.
        run_m_s: 8.0,
        /// How near its owner it likes to be, in metres.
        heel_m: 1.8,
        /// Farther from its owner than this it runs, in metres.
        run_beyond_m: 5.0,
        /// How long its owner must stand about before it sits, in seconds.
        sits_after_s: 3.0,
        /// How far it lets its owner go before it gives up and waits,
        /// in metres. It comes when they are back within this.
        gives_up_m: 120.0,
        /// The deepest water it will walk into, in metres.
        wades_m: 0.35,
        /// Ground moving faster than this makes it cower, in metres per
        /// second.
        cowers_m_s: 0.2,
        /// How near a player must be to befriend it or speak to it, in
        /// metres.
        reach_m: 3.0,
        /// How far it runs after a ball its owner throws, in metres; 0 leaves the ball to them.
        fetches_m: 60.0,
        /// How long it stays cowering after the ground is still, in seconds.
        cowers_for_s: 4.0,
    }
}

rule_struct! {
    /// Pets of every kind, and how those behave that are no dogs.
    pub struct PetRules under "pets" {
        /// The most pets one player can have.
        most: 6.0,
        /// How long a cat lets its owner walk off before it gets up and follows, in
        /// seconds, when it hardly knows them.
        cat_dawdles_s: 4.0,
        /// How far a cat strolls from its owner while they stand about, in metres.
        cat_roams_m: 3.5,
        /// How fast a rabbit hops to catch up, in metres per second.
        rabbit_run_m_s: 6.0,
        /// How high over its owner's feet a parrot flies, in metres.
        parrot_flies_m: 2.5,
        /// How long its owner must be back on their feet somewhere far off before a pet
        /// that was left behind has found them, in seconds.
        finds_after_s: 25.0,
        /// How much better a pet knows its owner for each treat, as a share of all there is
        /// to know.
        trust_a_treat: 0.25,
        /// The same for each time they stroke it.
        trust_a_stroke: 0.1,
        /// How long it takes before another stroke makes it trust them more, in seconds.
        strokes_every_s: 20.0,
    }
}

/// Which kind of animal a pet is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum PetKind {
    /// A dog.
    #[default]
    Dog,
    /// A cat.
    Cat,
    /// A rabbit.
    Rabbit,
    /// A parrot.
    Parrot,
}

/// How one pet of a kind looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PetCoat {
    /// Its width (from the tip of one wing to the other for a parrot), its height and its
    /// length, in metres.
    pub size_m: (f64, f64, f64),
    /// Its colour, linear.
    pub color: [f32; 4],
    /// What it weighs, in kilograms.
    pub mass_kg: f64,
}

const fn coat(size_m: (f64, f64, f64), [r, g, b]: [f32; 3], mass_kg: f64) -> PetCoat {
    PetCoat {
        size_m,
        color: [r, g, b, 1.0],
        mass_kg,
    }
}

const fn cat(color: [f32; 4]) -> PetCoat {
    PetCoat {
        size_m: (0.12, 0.3, 0.55),
        color,
        mass_kg: 4.3,
    }
}

/// The dogs there are: the brown one that sits by the start comes first.
const DOGS: [PetCoat; 6] = [
    coat((0.32, 0.62, 0.95), [0.62, 0.42, 0.2], 22.0),
    coat((0.34, 0.66, 1.0), [0.025, 0.022, 0.022], 30.0),
    coat((0.33, 0.64, 0.98), [0.75, 0.55, 0.3], 28.0),
    coat((0.2, 0.36, 0.55), [0.75, 0.72, 0.66], 7.0),
    coat((0.36, 0.7, 1.07), [0.28, 0.28, 0.3], 34.0),
    coat((0.19, 0.31, 0.56), [0.35, 0.16, 0.06], 8.0),
];
/// The cats, of the same colours as those about the town.
const HOUSE_CATS: [PetCoat; 6] = [
    cat(CATS[0]),
    cat(CATS[1]),
    cat(CATS[2]),
    cat(CATS[3]),
    cat(CATS[4]),
    cat(CATS[5]),
];
const RABBITS: [PetCoat; 4] = [
    coat((0.16, 0.29, 0.41), [0.78, 0.76, 0.72], 2.1),
    coat((0.16, 0.29, 0.41), [0.26, 0.26, 0.27], 2.1),
    coat((0.15, 0.27, 0.38), [0.5, 0.26, 0.1], 1.8),
    coat((0.15, 0.27, 0.38), [0.04, 0.035, 0.035], 1.8),
];
const PARROTS: [PetCoat; 2] = [
    coat((0.58, 0.16, 0.5), [0.7, 0.03, 0.02], 0.45),
    coat((0.58, 0.16, 0.5), [0.02, 0.2, 0.62], 0.45),
];

impl PetKind {
    /// Every kind, in the order of their numbers in a save.
    pub const ALL: [Self; 4] = [Self::Dog, Self::Cat, Self::Rabbit, Self::Parrot];

    /// The kind with a number.
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }

    /// Its number in a save.
    pub fn number(self) -> u8 {
        Self::ALL.iter().position(|kind| *kind == self).unwrap_or(0) as u8
    }

    /// The word for it, such as "cat".
    pub fn word(self) -> &'static str {
        match self {
            Self::Dog => "dog",
            Self::Cat => "cat",
            Self::Rabbit => "rabbit",
            Self::Parrot => "parrot",
        }
    }

    /// What pets of the kind are called.
    pub fn names(self) -> &'static [&'static str] {
        match self {
            Self::Dog => &[
                "Biscuit", "Scout", "Hazel", "Otis", "Waffles", "Maple", "Ziggy", "Bruno",
            ],
            Self::Cat => &[
                "Pepper",
                "Miso",
                "Ollie",
                "Pixel",
                "Clementine",
                "Mochi",
                "Juniper",
                "Socks",
            ],
            Self::Rabbit => &[
                "Button",
                "Nibbles",
                "Radish",
                "Dandelion",
                "Truffle",
                "Bramble",
            ],
            Self::Parrot => &["Kiwi", "Echo", "Paprika", "Skipper", "Tango", "Coco"],
        }
    }

    /// The name with a number, going round.
    pub fn name(self, number: u8) -> &'static str {
        let names = self.names();
        names
            .get(usize::from(number) % names.len().max(1))
            .copied()
            .unwrap_or_default()
    }

    /// How pets of the kind look.
    pub fn coats(self) -> &'static [PetCoat] {
        match self {
            Self::Dog => &DOGS,
            Self::Cat => &HOUSE_CATS,
            Self::Rabbit => &RABBITS,
            Self::Parrot => &PARROTS,
        }
    }

    /// The look with a number, going round.
    pub fn coat(self, number: u8) -> PetCoat {
        let coats = self.coats();
        coats
            .get(usize::from(number) % coats.len().max(1))
            .copied()
            .unwrap_or(DOGS[0])
    }

    /// The number of the look most like a colour.
    pub fn coat_like(self, color: [f32; 4]) -> u8 {
        let unlike = |coat: &PetCoat| -> f32 {
            let apart = coat.color.iter().zip(color).map(|(a, b)| (a - b).abs());
            apart.sum()
        };
        self.coats()
            .iter()
            .enumerate()
            .min_by(|a, b| unlike(a.1).total_cmp(&unlike(b.1)))
            .map_or(0, |(number, _)| number as u8)
    }

    /// Whether it goes on the wing.
    pub fn flies(self) -> bool {
        self == Self::Parrot
    }

    /// How pets of the kind behave.
    pub fn habits(self, dog: &DogRules, pets: &PetRules) -> Habits {
        let of_a_dog = Habits {
            trot_m_s: dog.trot_m_s,
            run_m_s: dog.run_m_s,
            heel_m: dog.heel_m,
            run_beyond_m: dog.run_beyond_m,
            sits_after_s: dog.sits_after_s,
            gives_up_m: dog.gives_up_m,
            cowers_m_s: dog.cowers_m_s,
            cowers_for_s: dog.cowers_for_s,
            fetches_m: dog.fetches_m,
            dawdles_s: 0.0,
            roams_m: 0.0,
            flies_m: 0.0,
            finds_after_s: pets.finds_after_s,
        };
        match self {
            Self::Dog => of_a_dog,
            Self::Cat => Habits {
                trot_m_s: 1.6,
                run_m_s: 8.0,
                heel_m: 1.4,
                sits_after_s: 1.5,
                fetches_m: 0.0,
                dawdles_s: pets.cat_dawdles_s,
                roams_m: pets.cat_roams_m,
                ..of_a_dog
            },
            Self::Rabbit => Habits {
                trot_m_s: 1.5,
                run_m_s: pets.rabbit_run_m_s,
                heel_m: 1.2,
                run_beyond_m: 4.0,
                sits_after_s: 1.5,
                fetches_m: 0.0,
                dawdles_s: 0.8,
                roams_m: 2.0,
                ..of_a_dog
            },
            Self::Parrot => Habits {
                trot_m_s: 3.0,
                run_m_s: 13.0,
                heel_m: 1.2,
                sits_after_s: 1.0,
                fetches_m: 0.0,
                flies_m: pets.parrot_flies_m.max(0.5),
                ..of_a_dog
            },
        }
    }
}

/// How a pet of a kind behaves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Habits {
    /// How fast it goes at heel, in metres per second.
    pub trot_m_s: f64,
    /// How fast it goes to catch up, in metres per second.
    pub run_m_s: f64,
    /// How near its owner it likes to be, in metres.
    pub heel_m: f64,
    /// Farther from its owner than this it runs, in metres.
    pub run_beyond_m: f64,
    /// How long its owner must stand about before it sits, in seconds.
    pub sits_after_s: f64,
    /// How far it lets its owner go before it gives up and waits, in metres.
    pub gives_up_m: f64,
    /// Ground moving faster than this makes it cower, in metres per second.
    pub cowers_m_s: f64,
    /// How long it stays cowering after the ground is still, in seconds.
    pub cowers_for_s: f64,
    /// How far it runs after a ball, in metres; 0 for what does not.
    pub fetches_m: f64,
    /// How long it takes to get up and follow when it hardly knows its owner, in seconds.
    pub dawdles_s: f64,
    /// How far from its owner it strolls while they stand about, in metres.
    pub roams_m: f64,
    /// How high it flies, in metres; 0 for what goes on foot.
    pub flies_m: f64,
    /// How long its owner is back on their feet far off before it has found them, in seconds.
    pub finds_after_s: f64,
}

/// How long a pet that strolls sits before it goes somewhere else, in seconds, and how much of
/// its trot it strolls at.
const STROLLS_EVERY_S: f64 = 13.0;
const STROLLS_AT: f64 = 0.55;
/// How much of its dawdling a pet leaves off that knows its owner well.
const TRUST_HURRIES: f64 = 0.85;
/// The turn from one place it strolls to to the next, and from one bearing round its owner to
/// the next, in radians: never twice the same.
const GOLDEN_RAD: f64 = 2.399_963;
/// How far from its owner one on the wing circles, in metres, and how long once round takes,
/// in seconds.
const CIRCLES_M: f64 = 1.7;
const CIRCLES_S: f64 = 5.0;
/// How fast one on the wing goes up and down, in metres per second.
const CLIMBS_M_S: f64 = 1.8;
/// An owner slower than this stands about, in metres per second.
const STANDS_M_S: f64 = 0.3;
/// How near one on the wing must come to where it sits down to be there, in metres.
const LANDS_M: f64 = 0.06;

/// How soon one that is called from far off has found its owner, in seconds.
const CALLED_FINDS_S: f64 = 3.0;

/// What a pet is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PetMood {
    /// Nobody's, sitting and waiting.
    #[default]
    Stray,
    /// Coming along with its owner.
    Following,
    /// Sitting by its owner, who is standing about.
    Sitting,
    /// Told to stay, and staying.
    Staying,
    /// Its owner has gone where it cannot follow; it waits.
    Waiting,
    /// Riding in its owner's car.
    Riding,
    /// Frightened, and flat on the ground.
    Cowering,
    /// Running after what its owner threw.
    Fetching,
    /// Bringing it back.
    Bringing,
}

impl PetMood {
    /// A few plain words for the mood, such as "following".
    pub fn words(self) -> &'static str {
        match self {
            Self::Stray => "a stray",
            Self::Following => "following",
            Self::Sitting => "sitting",
            Self::Staying => "staying",
            Self::Waiting => "waiting",
            Self::Riding => "riding along",
            Self::Cowering => "cowering",
            Self::Fetching => "fetching",
            Self::Bringing => "bringing something back",
        }
    }

    /// True when the pet is off its feet: sitting, or flat.
    pub fn is_resting(self) -> bool {
        !matches!(
            self,
            Self::Following | Self::Riding | Self::Fetching | Self::Bringing
        )
    }
}

/// A game of fetch, as a dog has it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fetch {
    /// What was thrown is so many metres east and north of it.
    After(f64, f64),
    /// It has it in its mouth.
    HasIt,
}

/// What a pet can tell about the world in one step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PetSees {
    /// Where its owner is from where it is: metres east and north.
    /// `None` when it has no owner or they are not in the world.
    pub owner: Option<(f64, f64)>,
    /// How fast its owner is moving, in metres per second.
    pub owner_m_s: f64,
    /// Whether its owner is somewhere it can go.
    pub can_follow: bool,
    /// Whether its owner is at the wheel of a car.
    pub in_car: bool,
    /// How fast the ground is moving, in metres per second.
    pub shaking_m_s: f64,
    /// What its owner has thrown for it, if they have.
    pub fetch: Option<Fetch>,
    /// How high over its owner's feet it can sit on their shoulder, in metres, if it can.
    pub shoulder_m: Option<f64>,
}

/// One pet.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pet {
    /// What it is doing.
    pub mood: PetMood,
    /// The compass direction it faces, in radians.
    pub heading_rad: f64,
    /// How fast it is moving, in metres per second.
    pub speed_m_s: f64,
    /// How long its owner has stood about, in seconds.
    owner_still_s: f64,
    /// How long it has left to cower once the ground is still, in seconds.
    cower_left_s: f64,
    /// What it was doing before it took fright.
    before_fright: Option<PetMood>,
    /// How well it knows its owner, 0 to 1.
    pub trust: f64,
    /// How high it is over the ground, in metres: what goes on foot is on it.
    pub aloft_m: f64,
    /// How long its owner has been walking off while it takes its time, in seconds.
    dawdled_s: f64,
    /// Where it strolls to: metres east and north of its owner.
    strolls_to: Option<(f64, f64)>,
    /// How many times it has set out on a stroll.
    strolls: u32,
    /// How long it has been left behind by an owner who could be found, in seconds.
    lost_s: f64,
    /// How far round its owner it has circled, in radians.
    circled_rad: f64,
}

impl Pet {
    /// A stray facing a compass direction, in radians.
    pub fn stray(heading_rad: f64) -> Self {
        Self {
            heading_rad,
            ..Self::default()
        }
    }

    /// Somebody's pet that has been told to stay, facing a compass direction, in radians.
    pub fn staying(heading_rad: f64) -> Self {
        Self {
            mood: PetMood::Staying,
            ..Self::stray(heading_rad)
        }
    }

    /// True once it has an owner.
    pub fn is_owned(&self) -> bool {
        self.mood != PetMood::Stray
            && !(self.mood == PetMood::Cowering && self.before_fright == Some(PetMood::Stray))
    }

    /// Makes a stray somebody's pet. Returns false if it has an owner.
    pub fn befriend(&mut self) -> bool {
        if self.is_owned() || self.mood == PetMood::Cowering {
            return false;
        }
        self.mood = PetMood::Following;
        self.owner_still_s = 0.0;
        true
    }

    /// Its owner does something kind, and it knows them so much better, as a share of all
    /// there is to know. It turns to them and sits.
    pub fn is_petted(&mut self, by: f64) {
        self.trust = (self.trust + by.max(0.0)).clamp(0.0, 1.0);
        self.strolls_to = None;
        self.dawdled_s = 0.0;
        if self.mood == PetMood::Following {
            self.mood = PetMood::Sitting;
        }
        // It sits a while before it strolls off.
        self.owner_still_s = 0.0;
    }

    /// Its owner calls it from wherever they are: it comes whatever it was told, and has
    /// found them soon if they are far off. Returns whether it heeds them.
    pub fn is_called(&mut self, habits: &Habits) -> bool {
        match self.mood {
            PetMood::Stray | PetMood::Riding | PetMood::Cowering => return false,
            PetMood::Staying | PetMood::Sitting => self.mood = PetMood::Following,
            PetMood::Following | PetMood::Waiting | PetMood::Fetching | PetMood::Bringing => {}
        }
        self.strolls_to = None;
        self.dawdled_s = habits.dawdles_s;
        self.lost_s = self.lost_s.max(habits.finds_after_s - CALLED_FINDS_S);
        true
    }

    /// Whether it was left behind and has found its owner again: the caller puts it near them,
    /// and says so with [`Pet::has_found`].
    pub fn finds_owner(&self, habits: &Habits) -> bool {
        habits.finds_after_s > 0.0 && self.lost_s >= habits.finds_after_s
    }

    /// It is near its owner again.
    pub fn has_found(&mut self) {
        self.mood = PetMood::Following;
        self.lost_s = 0.0;
        self.owner_still_s = 0.0;
        self.dawdled_s = 0.0;
        self.strolls_to = None;
    }

    /// Its owner speaks to it: told to stay, it stays; told again, it
    /// comes. Returns what it will now do, or `None` when it is in no
    /// state to listen.
    pub fn speak_to(&mut self) -> Option<PetMood> {
        self.mood = match self.mood {
            PetMood::Following
            | PetMood::Sitting
            | PetMood::Waiting
            | PetMood::Fetching
            | PetMood::Bringing => PetMood::Staying,
            PetMood::Staying => PetMood::Following,
            PetMood::Stray | PetMood::Riding | PetMood::Cowering => return None,
        };
        self.owner_still_s = 0.0;
        Some(self.mood)
    }

    /// Lets `dt` seconds pass and returns how far it wants to move:
    /// metres east and north. The caller moves it, or calls
    /// [`Pet::blocked`] if it cannot go there.
    pub fn step(&mut self, dt: f64, sees: &PetSees, habits: &Habits) -> (f64, f64) {
        let dt = dt.max(0.0);
        self.speed_m_s = 0.0;

        // Fright comes before everything, and passes.
        let feels_it = self.mood != PetMood::Riding && self.aloft_m <= 0.0;
        if sees.shaking_m_s >= habits.cowers_m_s && feels_it {
            if self.mood != PetMood::Cowering {
                self.before_fright = Some(self.mood);
                self.mood = PetMood::Cowering;
            }
            self.cower_left_s = habits.cowers_for_s.max(0.0);
            return (0.0, 0.0);
        }
        if self.mood == PetMood::Cowering {
            self.cower_left_s -= dt;
            if self.cower_left_s > 0.0 {
                return (0.0, 0.0);
            }
            self.mood = match self.before_fright.take() {
                Some(PetMood::Stray) | None => PetMood::Stray,
                Some(PetMood::Staying) => PetMood::Staying,
                Some(_) => PetMood::Following,
            };
        }

        let Some((east, north)) = sees.owner else {
            if !matches!(self.mood, PetMood::Stray | PetMood::Staying) {
                self.mood = PetMood::Waiting;
            }
            return (0.0, 0.0);
        };
        let apart = east.hypot(north);
        // Left behind, it goes after an owner it could be with.
        if apart <= habits.gives_up_m {
            self.lost_s = 0.0;
        } else if self.mood == PetMood::Waiting && sees.can_follow {
            self.lost_s += dt;
        }
        match self.mood {
            PetMood::Stray | PetMood::Staying | PetMood::Cowering => {
                self.comes_down(dt, habits);
                return (0.0, 0.0);
            }
            PetMood::Riding => {
                if sees.in_car {
                    return (0.0, 0.0);
                }
                // Out of the car with its owner.
                self.mood = PetMood::Following;
            }
            PetMood::Waiting => {
                if !sees.can_follow || apart > habits.gives_up_m {
                    self.comes_down(dt, habits);
                    return (0.0, 0.0);
                }
                self.mood = PetMood::Following;
            }
            PetMood::Following | PetMood::Sitting | PetMood::Fetching | PetMood::Bringing => {}
        }
        if sees.in_car {
            // It jumps in if it is near enough, and waits if not.
            self.mood = if apart <= habits.run_beyond_m.max(habits.heel_m) {
                PetMood::Riding
            } else {
                PetMood::Waiting
            };
            return (0.0, 0.0);
        }
        if !sees.can_follow || apart > habits.gives_up_m {
            self.mood = PetMood::Waiting;
            return (0.0, 0.0);
        }

        match sees.fetch {
            Some(Fetch::After(east, north)) => {
                self.mood = PetMood::Fetching;
                self.owner_still_s = 0.0;
                return self.runs(dt, (east, north), 0.0, habits);
            }
            Some(Fetch::HasIt) => {
                self.mood = PetMood::Bringing;
                self.owner_still_s = 0.0;
                return self.runs(dt, (east, north), habits.heel_m * 0.5, habits);
            }
            None if matches!(self.mood, PetMood::Fetching | PetMood::Bringing) => {
                self.mood = PetMood::Following;
            }
            None => {}
        }

        if habits.flies_m > 0.0 {
            return self.flies(dt, (east, north), sees, habits);
        }

        let stands = sees.owner_m_s < STANDS_M_S;
        if let Some(to) = self.strolls_to {
            let (east, north) = (east + to.0, north + to.1);
            if stands && east.hypot(north) > 0.15 {
                self.mood = PetMood::Following;
                return self.goes(dt, (east, north), 0.0, habits.trot_m_s * STROLLS_AT);
            }
            self.strolls_to = None;
            self.owner_still_s = habits.sits_after_s;
            self.mood = PetMood::Sitting;
        }

        // At heel: sit when the owner stands about. One that strolls sits farther off.
        let is_near = apart <= habits.heel_m
            || (self.mood == PetMood::Sitting && stands && apart <= habits.roams_m * 1.2);
        if is_near {
            if stands {
                self.owner_still_s += dt;
            } else {
                self.owner_still_s = 0.0;
            }
            self.mood = if self.owner_still_s >= habits.sits_after_s {
                PetMood::Sitting
            } else {
                PetMood::Following
            };
            if apart > 1e-6 {
                self.heading_rad = east.atan2(north);
            }
            self.dawdled_s = 0.0;
            if habits.roams_m > 0.0 && self.owner_still_s > habits.sits_after_s + STROLLS_EVERY_S {
                self.strolls += 1;
                let bearing = f64::from(self.strolls) * GOLDEN_RAD;
                let far_m = habits.roams_m
                    * if self.strolls.is_multiple_of(2) {
                        0.6
                    } else {
                        1.0
                    };
                self.strolls_to = Some((bearing.sin() * far_m, bearing.cos() * far_m));
                self.owner_still_s = 0.0;
            }
            return (0.0, 0.0);
        }
        // A sitting dog lets its owner get a little way off first.
        if self.mood == PetMood::Sitting && apart < habits.heel_m * 1.5 {
            return (0.0, 0.0);
        }
        // Some take their time to get up, and less of it for whoever they know.
        let dawdles_s = habits.dawdles_s * (1.0 - TRUST_HURRIES * self.trust.clamp(0.0, 1.0));
        if self.mood == PetMood::Sitting && self.dawdled_s < dawdles_s {
            self.dawdled_s += dt;
            return (0.0, 0.0);
        }
        self.mood = PetMood::Following;
        self.owner_still_s = 0.0;
        let speed = if apart > habits.run_beyond_m {
            habits.run_m_s
        } else {
            // No faster than it needs to keep up, and never a crawl.
            habits.trot_m_s.max(sees.owner_m_s.min(habits.run_m_s))
        }
        .max(0.0);
        let step = (speed * dt).min(apart - habits.heel_m * 0.9);
        self.speed_m_s = if dt > 0.0 { step / dt } else { 0.0 };
        self.heading_rad = east.atan2(north);
        (east / apart * step, north / apart * step)
    }

    /// On the wing round its owner, and down on their shoulder, or beside them, when they
    /// stand about.
    fn flies(
        &mut self,
        dt: f64,
        (east, north): (f64, f64),
        sees: &PetSees,
        habits: &Habits,
    ) -> (f64, f64) {
        if sees.owner_m_s < STANDS_M_S {
            self.owner_still_s += dt;
        } else {
            self.owner_still_s = 0.0;
        }
        let apart = east.hypot(north);
        if self.owner_still_s >= habits.sits_after_s && apart < habits.run_beyond_m {
            let (sits_at_m, to) = match sees.shoulder_m {
                Some(shoulder_m) => (shoulder_m, (east, north)),
                // Down on the ground, a step short of them.
                None => {
                    let share = (1.0 - habits.heel_m / apart.max(1e-6)).max(0.0);
                    (0.0, (east * share, north * share))
                }
            };
            self.rises(dt, sits_at_m);
            let to_go = to.0.hypot(to.1);
            if to_go <= LANDS_M {
                if (self.aloft_m - sits_at_m).abs() < LANDS_M {
                    self.mood = PetMood::Sitting;
                }
                return to;
            }
            self.mood = PetMood::Following;
            return self.goes(dt, to, 0.0, habits.trot_m_s * 0.6);
        }
        self.mood = PetMood::Following;
        self.rises(dt, habits.flies_m);
        self.circled_rad = (self.circled_rad + TAU / CIRCLES_S * dt) % TAU;
        let ahead = (
            east + self.circled_rad.sin() * CIRCLES_M,
            north + self.circled_rad.cos() * CIRCLES_M,
        );
        let speed = if apart > habits.run_beyond_m {
            habits.run_m_s
        } else {
            habits.trot_m_s + sees.owner_m_s
        };
        self.goes(dt, ahead, 0.0, speed)
    }

    /// Goes up or down towards so many metres over the ground.
    fn rises(&mut self, dt: f64, to_m: f64) {
        let most = CLIMBS_M_S * dt;
        self.aloft_m += (to_m - self.aloft_m).clamp(-most, most);
    }

    /// Comes down to sit where it is.
    fn comes_down(&mut self, dt: f64, habits: &Habits) {
        if habits.flies_m > 0.0 {
            self.rises(dt, 0.0);
        }
    }

    /// Runs towards what is so many metres east and north, up to `short_m` metres from it.
    fn runs(&mut self, dt: f64, to: (f64, f64), short_m: f64, habits: &Habits) -> (f64, f64) {
        self.goes(dt, to, short_m, habits.run_m_s)
    }

    /// Goes towards what is so many metres east and north at a speed in metres per second.
    fn goes(
        &mut self,
        dt: f64,
        (east, north): (f64, f64),
        short_m: f64,
        speed_m_s: f64,
    ) -> (f64, f64) {
        let apart = east.hypot(north);
        let step = (speed_m_s.max(0.0) * dt).min(apart - short_m);
        if step <= 0.0 || apart < 1e-6 {
            return (0.0, 0.0);
        }
        self.speed_m_s = if dt > 0.0 { step / dt } else { 0.0 };
        self.heading_rad = east.atan2(north);
        (east / apart * step, north / apart * step)
    }

    /// It could not go where it wanted: deep water, or no ground. It
    /// waits where it is.
    pub fn blocked(&mut self) {
        if matches!(
            self.mood,
            PetMood::Following | PetMood::Fetching | PetMood::Bringing
        ) {
            self.mood = PetMood::Waiting;
        }
        self.speed_m_s = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    fn habits(kind: PetKind) -> Habits {
        kind.habits(&DogRules::default(), &PetRules::default())
    }

    /// Walks an owner north at `speed` for `seconds` with the dog
    /// following. Returns how far apart they end.
    fn walk(
        dog: &mut Pet,
        at: &mut (f64, f64),
        owner: &mut (f64, f64),
        speed: f64,
        seconds: f64,
    ) -> f64 {
        let rules = habits(PetKind::Dog);
        for _ in 0..(seconds / DT) as u32 {
            owner.1 += speed * DT;
            let sees = PetSees {
                owner: Some((owner.0 - at.0, owner.1 - at.1)),
                owner_m_s: speed,
                can_follow: true,
                ..PetSees::default()
            };
            let (east, north) = dog.step(DT, &sees, &rules);
            at.0 += east;
            at.1 += north;
        }
        (owner.0 - at.0).hypot(owner.1 - at.1)
    }

    #[test]
    fn a_stray_stays_put_until_befriended_then_follows_and_sits() {
        let mut dog = Pet::stray(0.0);
        let (mut at, mut owner) = ((0.0, 0.0), (2.0, 0.0));
        assert!(!dog.is_owned());
        walk(&mut dog, &mut at, &mut owner, 1.5, 5.0);
        assert_eq!(at, (0.0, 0.0), "a stray follows nobody");
        assert!(dog.befriend());
        assert!(!dog.befriend(), "it has an owner now");
        // It runs to catch up and then keeps at heel.
        let apart = walk(&mut dog, &mut at, &mut owner, 1.5, 10.0);
        assert!(apart < 2.5, "{apart}");
        assert_eq!(dog.mood, PetMood::Following);
        // Sprinting, the owner does not lose it.
        let apart = walk(&mut dog, &mut at, &mut owner, 6.0, 10.0);
        assert!(apart < 6.0, "{apart}");
        // Standing about, it comes to heel and sits.
        walk(&mut dog, &mut at, &mut owner, 0.0, 6.0);
        assert_eq!(dog.mood, PetMood::Sitting);
        assert!(dog.mood.is_resting());
    }

    #[test]
    fn told_to_stay_it_stays_and_told_again_it_comes() {
        let mut dog = Pet::stray(0.0);
        dog.befriend();
        let (mut at, mut owner) = ((0.0, 0.0), (1.0, 0.0));
        assert_eq!(dog.speak_to(), Some(PetMood::Staying));
        walk(&mut dog, &mut at, &mut owner, 2.0, 10.0);
        assert_eq!(at, (0.0, 0.0));
        assert_eq!(dog.speak_to(), Some(PetMood::Following));
        let apart = walk(&mut dog, &mut at, &mut owner, 0.0, 5.0);
        assert!(apart < 2.0, "{apart}");
        assert_eq!(Pet::stray(0.0).speak_to(), None, "a stray does not listen");
    }

    #[test]
    fn it_runs_after_a_ball_and_brings_it_back() {
        let rules = habits(PetKind::Dog);
        let mut dog = Pet::stray(0.0);
        let ball = (0.0, 20.0);
        let mut at = (0.0, 0.0);
        let sees = |at: (f64, f64), has_it: bool| PetSees {
            owner: Some((-at.0, -at.1)),
            can_follow: true,
            fetch: Some(if has_it {
                Fetch::HasIt
            } else {
                Fetch::After(ball.0 - at.0, ball.1 - at.1)
            }),
            ..PetSees::default()
        };
        assert_eq!(dog.step(DT, &sees(at, false), &rules), (0.0, 0.0));
        assert_eq!(dog.mood, PetMood::Stray, "a stray fetches for nobody");
        dog.befriend();
        for has_it in [false, true] {
            for _ in 0..(3.0 / DT) as u32 {
                let (east, north) = dog.step(DT, &sees(at, has_it), &rules);
                at = (at.0 + east, at.1 + north);
            }
            let to_go = if has_it { at.1 } else { ball.1 - at.1 };
            assert!(to_go < rules.heel_m, "{to_go} m to go");
            assert!(!dog.mood.is_resting());
        }
        assert_eq!(dog.mood, PetMood::Bringing);
        let given = PetSees {
            fetch: None,
            ..sees(at, true)
        };
        dog.step(DT, &given, &rules);
        assert_eq!(dog.mood, PetMood::Following);
    }

    #[test]
    fn it_waits_where_it_cannot_follow_and_comes_when_it_can() {
        let rules = habits(PetKind::Dog);
        let mut dog = Pet::stray(0.0);
        dog.befriend();
        // Its owner is out in the sea.
        let far = PetSees {
            owner: Some((0.0, 30.0)),
            can_follow: false,
            ..PetSees::default()
        };
        assert_eq!(dog.step(DT, &far, &rules), (0.0, 0.0));
        assert_eq!(dog.mood, PetMood::Waiting);
        // Back on the beach: it comes.
        let back = PetSees {
            can_follow: true,
            ..far
        };
        let (_, north) = dog.step(DT, &back, &rules);
        assert!(north > 0.0);
        assert_eq!(dog.mood, PetMood::Following);
        // Water in its way: it waits at the edge.
        dog.blocked();
        assert_eq!(dog.mood, PetMood::Waiting);
        // Gone altogether.
        let gone = PetSees::default();
        dog.step(DT, &gone, &rules);
        assert_eq!(dog.mood, PetMood::Waiting);
    }

    #[test]
    fn it_rides_in_the_car_and_gets_out_with_its_owner() {
        let rules = habits(PetKind::Dog);
        let mut dog = Pet::stray(0.0);
        dog.befriend();
        let driving = PetSees {
            owner: Some((2.0, 0.0)),
            in_car: true,
            ..PetSees::default()
        };
        dog.step(DT, &driving, &rules);
        assert_eq!(dog.mood, PetMood::Riding);
        assert_eq!(dog.speak_to(), None);
        let out = PetSees {
            owner: Some((1.0, 0.0)),
            can_follow: true,
            ..PetSees::default()
        };
        dog.step(DT, &out, &rules);
        assert_eq!(dog.mood, PetMood::Following);
        // Too far from the car when its owner drives off, it waits.
        let left = PetSees {
            owner: Some((40.0, 0.0)),
            in_car: true,
            ..PetSees::default()
        };
        dog.step(DT, &left, &rules);
        assert_eq!(dog.mood, PetMood::Waiting);
    }

    #[test]
    fn it_cowers_while_the_ground_shakes_and_a_little_after() {
        let rules = habits(PetKind::Dog);
        let mut dog = Pet::stray(0.0);
        dog.befriend();
        let shaking = PetSees {
            owner: Some((10.0, 0.0)),
            can_follow: true,
            shaking_m_s: 0.5,
            ..PetSees::default()
        };
        assert_eq!(dog.step(DT, &shaking, &rules), (0.0, 0.0));
        assert_eq!(dog.mood, PetMood::Cowering);
        assert!(dog.is_owned());
        let still = PetSees {
            shaking_m_s: 0.0,
            ..shaking
        };
        dog.step(1.0, &still, &rules);
        assert_eq!(dog.mood, PetMood::Cowering);
        dog.step(4.0, &still, &rules);
        assert_eq!(dog.mood, PetMood::Following);
        // A stray that cowers is a stray again afterwards.
        let mut stray = Pet::stray(0.0);
        stray.step(DT, &shaking, &rules);
        assert!(!stray.is_owned());
        stray.step(10.0, &still, &rules);
        assert_eq!(stray.mood, PetMood::Stray);
    }

    #[test]
    fn a_cat_strolls_about_and_comes_sooner_when_it_knows_its_owner() {
        let rules = habits(PetKind::Cat);
        let sees = |at: (f64, f64), owner: (f64, f64), speed: f64| PetSees {
            owner: Some((owner.0 - at.0, owner.1 - at.1)),
            owner_m_s: speed,
            can_follow: true,
            ..PetSees::default()
        };
        let mut cat = Pet::stray(0.0);
        cat.befriend();
        let mut at = (1.0, 0.0);
        let (mut went, mut farthest) = (0.0, 0.0_f64);
        for _ in 0..(90.0 / DT) as u32 {
            let (east, north) = cat.step(DT, &sees(at, (0.0, 0.0), 0.0), &rules);
            at = (at.0 + east, at.1 + north);
            went += east.hypot(north);
            farthest = farthest.max(at.0.hypot(at.1));
        }
        assert!(went > 5.0, "it strolled {went} m");
        assert!(farthest < rules.roams_m * 1.2 + 0.1, "{farthest} m off");
        // Its owner is off.
        let wait = |trust: f64| {
            let mut cat = Pet {
                mood: PetMood::Sitting,
                trust,
                ..Pet::default()
            };
            let mut waited = 0.0;
            while cat.step(DT, &sees((0.0, 0.0), (0.0, 6.0), 1.4), &rules) == (0.0, 0.0) {
                waited += DT;
                assert!(waited < 10.0);
            }
            waited
        };
        assert!(wait(0.0) > 3.0 && wait(1.0) < 1.0);
        cat.is_petted(2.0);
        assert_eq!(cat.trust, 1.0);
    }

    #[test]
    fn a_parrot_flies_along_and_sits_on_a_shoulder() {
        let rules = habits(PetKind::Parrot);
        let mut parrot = Pet::stray(0.0);
        parrot.befriend();
        let (mut at, mut owner) = ((6.0, 0.0), (0.0, 0.0));
        let mut go = |parrot: &mut Pet, speed: f64, shoulder_m, seconds: f64| {
            for _ in 0..(seconds / DT) as u32 {
                owner.1 += speed * DT;
                let sees = PetSees {
                    owner: Some((owner.0 - at.0, owner.1 - at.1)),
                    owner_m_s: speed,
                    can_follow: true,
                    shoulder_m,
                    ..PetSees::default()
                };
                let (east, north) = parrot.step(DT, &sees, &rules);
                at = (at.0 + east, at.1 + north);
            }
            (owner.0 - at.0).hypot(owner.1 - at.1)
        };
        let apart = go(&mut parrot, 5.0, Some(1.45), 10.0);
        assert!(apart < 4.0, "{apart}");
        assert!((parrot.aloft_m - rules.flies_m).abs() < 0.01);
        assert!(!parrot.mood.is_resting());
        let apart = go(&mut parrot, 0.0, Some(1.45), 8.0);
        assert!(apart < 0.01 && parrot.mood == PetMood::Sitting, "{apart}");
        assert!((parrot.aloft_m - 1.45).abs() < 0.07);
        assert_eq!(parrot.speak_to(), Some(PetMood::Staying));
        go(&mut parrot, 0.0, Some(1.45), 3.0);
        assert_eq!(parrot.aloft_m, 0.0, "it sits on the ground to stay");
    }

    #[test]
    fn one_left_behind_finds_its_owner_and_sooner_when_called() {
        let rules = habits(PetKind::Rabbit);
        let far = PetSees {
            owner: Some((900.0, 0.0)),
            can_follow: true,
            ..PetSees::default()
        };
        let finds_after = |called: bool| {
            let mut rabbit = Pet::staying(0.0);
            if called {
                assert!(rabbit.is_called(&rules));
            } else {
                rabbit.speak_to();
            }
            let mut seconds = 0.0;
            while !rabbit.finds_owner(&rules) {
                rabbit.step(0.1, &far, &rules);
                seconds += 0.1;
                assert!(seconds < 60.0);
            }
            rabbit.has_found();
            assert_eq!(rabbit.mood, PetMood::Following);
            seconds
        };
        assert!(finds_after(false) > 20.0);
        assert!(finds_after(true) < 5.0);
        let mut told = Pet::staying(0.0);
        for _ in 0..600 {
            told.step(0.1, &far, &rules);
        }
        assert!(!told.finds_owner(&rules), "told to stay, it stays");
    }

    #[test]
    fn every_kind_has_a_number_names_and_looks() {
        for kind in PetKind::ALL {
            assert_eq!(PetKind::from_number(kind.number()), Some(kind));
            assert!(!kind.name(200).is_empty());
            for (number, coat) in kind.coats().iter().enumerate() {
                assert_eq!(usize::from(kind.coat_like(coat.color)), number);
            }
        }
        assert_eq!(PetKind::from_number(9), None);
    }
}
