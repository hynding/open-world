//! A pet dog.
//!
//! A dog is a mood and a few habits. A stray sits and waits to be
//! befriended. Once it has an owner it follows them: trotting at heel,
//! running to catch up, sitting when they stand about. Told to stay, it
//! stays. It will not go into deep water, and waits at the edge; it
//! waits too when its owner goes where it cannot follow, and comes
//! running when they are back. When the ground shakes it cowers.
//!
//! The model moves the dog over flat ground in metres east and north
//! of wherever its owner stands. The caller keeps it on the ground and
//! out of the water.

use ow_rules::rule_struct;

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

/// What a dog is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DogMood {
    /// Nobody's dog, sitting and waiting.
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

impl DogMood {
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

    /// True when the dog is off its feet: sitting, or flat.
    pub fn is_resting(self) -> bool {
        !matches!(
            self,
            Self::Following | Self::Riding | Self::Fetching | Self::Bringing
        )
    }
}

/// A game of fetch, as the dog has it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fetch {
    /// What was thrown is so many metres east and north of it.
    After(f64, f64),
    /// It has it in its mouth.
    HasIt,
}

/// What a dog can tell about the world in one step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DogSees {
    /// Where its owner is from where it is: metres east and north.
    /// `None` when it has no owner or they are not in the world.
    pub owner: Option<(f64, f64)>,
    /// How fast its owner is moving, in metres per second.
    pub owner_m_s: f64,
    /// Whether its owner is somewhere a dog can go: on foot, on dry
    /// land or in the shallows.
    pub can_follow: bool,
    /// Whether its owner is at the wheel of a car.
    pub in_car: bool,
    /// How fast the ground is moving, in metres per second.
    pub shaking_m_s: f64,
    /// What its owner has thrown for it, if they have.
    pub fetch: Option<Fetch>,
}

/// One dog.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Dog {
    /// What it is doing.
    pub mood: DogMood,
    /// The compass direction it faces, in radians.
    pub heading_rad: f64,
    /// How fast it is moving, in metres per second.
    pub speed_m_s: f64,
    /// How long its owner has stood about, in seconds.
    owner_still_s: f64,
    /// How long it has left to cower once the ground is still, in seconds.
    cower_left_s: f64,
    /// What it was doing before it took fright.
    before_fright: Option<DogMood>,
}

impl Dog {
    /// A stray facing a compass direction, in radians.
    pub fn stray(heading_rad: f64) -> Self {
        Self {
            heading_rad,
            ..Self::default()
        }
    }

    /// Somebody's dog that has been told to stay, facing a compass direction, in radians.
    pub fn staying(heading_rad: f64) -> Self {
        Self {
            mood: DogMood::Staying,
            ..Self::stray(heading_rad)
        }
    }

    /// True once it has an owner.
    pub fn is_owned(&self) -> bool {
        self.mood != DogMood::Stray
            && !(self.mood == DogMood::Cowering && self.before_fright == Some(DogMood::Stray))
    }

    /// Makes a stray somebody's dog. Returns false if it has an owner.
    pub fn befriend(&mut self) -> bool {
        if self.is_owned() || self.mood == DogMood::Cowering {
            return false;
        }
        self.mood = DogMood::Following;
        self.owner_still_s = 0.0;
        true
    }

    /// Its owner speaks to it: told to stay, it stays; told again, it
    /// comes. Returns what it will now do, or `None` when it is in no
    /// state to listen.
    pub fn speak_to(&mut self) -> Option<DogMood> {
        self.mood = match self.mood {
            DogMood::Following
            | DogMood::Sitting
            | DogMood::Waiting
            | DogMood::Fetching
            | DogMood::Bringing => DogMood::Staying,
            DogMood::Staying => DogMood::Following,
            DogMood::Stray | DogMood::Riding | DogMood::Cowering => return None,
        };
        self.owner_still_s = 0.0;
        Some(self.mood)
    }

    /// Lets `dt` seconds pass and returns how far it wants to move:
    /// metres east and north. The caller moves it, or calls
    /// [`Dog::blocked`] if it cannot go there.
    pub fn step(&mut self, dt: f64, sees: &DogSees, rules: &DogRules) -> (f64, f64) {
        let dt = dt.max(0.0);
        self.speed_m_s = 0.0;

        // Fright comes before everything, and passes.
        if sees.shaking_m_s >= rules.cowers_m_s && self.mood != DogMood::Riding {
            if self.mood != DogMood::Cowering {
                self.before_fright = Some(self.mood);
                self.mood = DogMood::Cowering;
            }
            self.cower_left_s = rules.cowers_for_s.max(0.0);
            return (0.0, 0.0);
        }
        if self.mood == DogMood::Cowering {
            self.cower_left_s -= dt;
            if self.cower_left_s > 0.0 {
                return (0.0, 0.0);
            }
            self.mood = match self.before_fright.take() {
                Some(DogMood::Stray) | None => DogMood::Stray,
                Some(DogMood::Staying) => DogMood::Staying,
                Some(_) => DogMood::Following,
            };
        }

        let Some((east, north)) = sees.owner else {
            if !matches!(self.mood, DogMood::Stray | DogMood::Staying) {
                self.mood = DogMood::Waiting;
            }
            return (0.0, 0.0);
        };
        let apart = east.hypot(north);
        match self.mood {
            DogMood::Stray | DogMood::Staying | DogMood::Cowering => return (0.0, 0.0),
            DogMood::Riding => {
                if sees.in_car {
                    return (0.0, 0.0);
                }
                // Out of the car with its owner.
                self.mood = DogMood::Following;
            }
            DogMood::Waiting => {
                if !sees.can_follow || apart > rules.gives_up_m {
                    return (0.0, 0.0);
                }
                self.mood = DogMood::Following;
            }
            DogMood::Following | DogMood::Sitting | DogMood::Fetching | DogMood::Bringing => {}
        }
        if sees.in_car {
            // It jumps in if it is near enough, and waits if not.
            self.mood = if apart <= rules.run_beyond_m.max(rules.heel_m) {
                DogMood::Riding
            } else {
                DogMood::Waiting
            };
            return (0.0, 0.0);
        }
        if !sees.can_follow || apart > rules.gives_up_m {
            self.mood = DogMood::Waiting;
            return (0.0, 0.0);
        }

        match sees.fetch {
            Some(Fetch::After(east, north)) => {
                self.mood = DogMood::Fetching;
                self.owner_still_s = 0.0;
                return self.runs(dt, (east, north), 0.0, rules);
            }
            Some(Fetch::HasIt) => {
                self.mood = DogMood::Bringing;
                self.owner_still_s = 0.0;
                return self.runs(dt, (east, north), rules.heel_m * 0.5, rules);
            }
            None if matches!(self.mood, DogMood::Fetching | DogMood::Bringing) => {
                self.mood = DogMood::Following;
            }
            None => {}
        }

        // At heel: sit when the owner stands about.
        if apart <= rules.heel_m {
            if sees.owner_m_s < 0.3 {
                self.owner_still_s += dt;
            } else {
                self.owner_still_s = 0.0;
            }
            self.mood = if self.owner_still_s >= rules.sits_after_s {
                DogMood::Sitting
            } else {
                DogMood::Following
            };
            if apart > 1e-6 {
                self.heading_rad = east.atan2(north);
            }
            return (0.0, 0.0);
        }
        // A sitting dog lets its owner get a little way off first.
        if self.mood == DogMood::Sitting && apart < rules.heel_m * 1.5 {
            return (0.0, 0.0);
        }
        self.mood = DogMood::Following;
        self.owner_still_s = 0.0;
        let speed = if apart > rules.run_beyond_m {
            rules.run_m_s
        } else {
            // No faster than it needs to keep up, and never a crawl.
            rules.trot_m_s.max(sees.owner_m_s.min(rules.run_m_s))
        }
        .max(0.0);
        let step = (speed * dt).min(apart - rules.heel_m * 0.9);
        self.speed_m_s = if dt > 0.0 { step / dt } else { 0.0 };
        self.heading_rad = east.atan2(north);
        (east / apart * step, north / apart * step)
    }

    /// Runs towards what is so many metres east and north, up to `short_m` metres from it.
    fn runs(
        &mut self,
        dt: f64,
        (east, north): (f64, f64),
        short_m: f64,
        rules: &DogRules,
    ) -> (f64, f64) {
        let apart = east.hypot(north);
        let step = (rules.run_m_s.max(0.0) * dt).min(apart - short_m);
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
            DogMood::Following | DogMood::Fetching | DogMood::Bringing
        ) {
            self.mood = DogMood::Waiting;
        }
        self.speed_m_s = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    /// Walks an owner north at `speed` for `seconds` with the dog
    /// following. Returns how far apart they end.
    fn walk(
        dog: &mut Dog,
        at: &mut (f64, f64),
        owner: &mut (f64, f64),
        speed: f64,
        seconds: f64,
    ) -> f64 {
        let rules = DogRules::default();
        for _ in 0..(seconds / DT) as u32 {
            owner.1 += speed * DT;
            let sees = DogSees {
                owner: Some((owner.0 - at.0, owner.1 - at.1)),
                owner_m_s: speed,
                can_follow: true,
                ..DogSees::default()
            };
            let (east, north) = dog.step(DT, &sees, &rules);
            at.0 += east;
            at.1 += north;
        }
        (owner.0 - at.0).hypot(owner.1 - at.1)
    }

    #[test]
    fn a_stray_stays_put_until_befriended_then_follows_and_sits() {
        let mut dog = Dog::stray(0.0);
        let (mut at, mut owner) = ((0.0, 0.0), (2.0, 0.0));
        assert!(!dog.is_owned());
        walk(&mut dog, &mut at, &mut owner, 1.5, 5.0);
        assert_eq!(at, (0.0, 0.0), "a stray follows nobody");
        assert!(dog.befriend());
        assert!(!dog.befriend(), "it has an owner now");
        // It runs to catch up and then keeps at heel.
        let apart = walk(&mut dog, &mut at, &mut owner, 1.5, 10.0);
        assert!(apart < 2.5, "{apart}");
        assert_eq!(dog.mood, DogMood::Following);
        // Sprinting, the owner does not lose it.
        let apart = walk(&mut dog, &mut at, &mut owner, 6.0, 10.0);
        assert!(apart < 6.0, "{apart}");
        // Standing about, it comes to heel and sits.
        walk(&mut dog, &mut at, &mut owner, 0.0, 6.0);
        assert_eq!(dog.mood, DogMood::Sitting);
        assert!(dog.mood.is_resting());
    }

    #[test]
    fn told_to_stay_it_stays_and_told_again_it_comes() {
        let mut dog = Dog::stray(0.0);
        dog.befriend();
        let (mut at, mut owner) = ((0.0, 0.0), (1.0, 0.0));
        assert_eq!(dog.speak_to(), Some(DogMood::Staying));
        walk(&mut dog, &mut at, &mut owner, 2.0, 10.0);
        assert_eq!(at, (0.0, 0.0));
        assert_eq!(dog.speak_to(), Some(DogMood::Following));
        let apart = walk(&mut dog, &mut at, &mut owner, 0.0, 5.0);
        assert!(apart < 2.0, "{apart}");
        assert_eq!(Dog::stray(0.0).speak_to(), None, "a stray does not listen");
    }

    #[test]
    fn it_runs_after_a_ball_and_brings_it_back() {
        let rules = DogRules::default();
        let mut dog = Dog::stray(0.0);
        let ball = (0.0, 20.0);
        let mut at = (0.0, 0.0);
        let sees = |at: (f64, f64), has_it: bool| DogSees {
            owner: Some((-at.0, -at.1)),
            can_follow: true,
            fetch: Some(if has_it {
                Fetch::HasIt
            } else {
                Fetch::After(ball.0 - at.0, ball.1 - at.1)
            }),
            ..DogSees::default()
        };
        assert_eq!(dog.step(DT, &sees(at, false), &rules), (0.0, 0.0));
        assert_eq!(dog.mood, DogMood::Stray, "a stray fetches for nobody");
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
        assert_eq!(dog.mood, DogMood::Bringing);
        let given = DogSees {
            fetch: None,
            ..sees(at, true)
        };
        dog.step(DT, &given, &rules);
        assert_eq!(dog.mood, DogMood::Following);
    }

    #[test]
    fn it_waits_where_it_cannot_follow_and_comes_when_it_can() {
        let rules = DogRules::default();
        let mut dog = Dog::stray(0.0);
        dog.befriend();
        // Its owner is out in the sea.
        let far = DogSees {
            owner: Some((0.0, 30.0)),
            can_follow: false,
            ..DogSees::default()
        };
        assert_eq!(dog.step(DT, &far, &rules), (0.0, 0.0));
        assert_eq!(dog.mood, DogMood::Waiting);
        // Back on the beach: it comes.
        let back = DogSees {
            can_follow: true,
            ..far
        };
        let (_, north) = dog.step(DT, &back, &rules);
        assert!(north > 0.0);
        assert_eq!(dog.mood, DogMood::Following);
        // Water in its way: it waits at the edge.
        dog.blocked();
        assert_eq!(dog.mood, DogMood::Waiting);
        // Gone altogether.
        let gone = DogSees::default();
        dog.step(DT, &gone, &rules);
        assert_eq!(dog.mood, DogMood::Waiting);
    }

    #[test]
    fn it_rides_in_the_car_and_gets_out_with_its_owner() {
        let rules = DogRules::default();
        let mut dog = Dog::stray(0.0);
        dog.befriend();
        let driving = DogSees {
            owner: Some((2.0, 0.0)),
            in_car: true,
            ..DogSees::default()
        };
        dog.step(DT, &driving, &rules);
        assert_eq!(dog.mood, DogMood::Riding);
        assert_eq!(dog.speak_to(), None);
        let out = DogSees {
            owner: Some((1.0, 0.0)),
            can_follow: true,
            ..DogSees::default()
        };
        dog.step(DT, &out, &rules);
        assert_eq!(dog.mood, DogMood::Following);
        // Too far from the car when its owner drives off, it waits.
        let left = DogSees {
            owner: Some((40.0, 0.0)),
            in_car: true,
            ..DogSees::default()
        };
        dog.step(DT, &left, &rules);
        assert_eq!(dog.mood, DogMood::Waiting);
    }

    #[test]
    fn it_cowers_while_the_ground_shakes_and_a_little_after() {
        let rules = DogRules::default();
        let mut dog = Dog::stray(0.0);
        dog.befriend();
        let shaking = DogSees {
            owner: Some((10.0, 0.0)),
            can_follow: true,
            shaking_m_s: 0.5,
            ..DogSees::default()
        };
        assert_eq!(dog.step(DT, &shaking, &rules), (0.0, 0.0));
        assert_eq!(dog.mood, DogMood::Cowering);
        assert!(dog.is_owned());
        let still = DogSees {
            shaking_m_s: 0.0,
            ..shaking
        };
        dog.step(1.0, &still, &rules);
        assert_eq!(dog.mood, DogMood::Cowering);
        dog.step(4.0, &still, &rules);
        assert_eq!(dog.mood, DogMood::Following);
        // A stray that cowers is a stray again afterwards.
        let mut stray = Dog::stray(0.0);
        stray.step(DT, &shaking, &rules);
        assert!(!stray.is_owned());
        stray.step(10.0, &still, &rules);
        assert_eq!(stray.mood, DogMood::Stray);
    }
}
