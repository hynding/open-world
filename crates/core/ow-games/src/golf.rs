//! A hole of golf: the clubs, the swing, and how the ball flies, bounces, rolls and drops.
//!
//! The hole lies on a plane whose X runs east and whose Y runs north, with Z up, all in metres.
//! Whoever runs it says how high the ground is and what grows there ([`Links`]). One golfer
//! plays one ball. A swing takes two presses: the first begins it, after which its power rises
//! and falls again, and the second strikes with the power there is.

use crate::volleyball::G_M_S2;
use ow_math::hypot;
use ow_rules::rule_struct;

/// How far ahead the ground is looked at for its slope, in metres.
const SLOPE_OVER_M: f64 = 0.5;
/// The least a bounce leaves for the ball to go up again, in metres per second.
const BOUNCES_FROM_M_S: f64 = 0.7;
/// A ball slower than this on ground that holds it lies still, in metres per second.
const LIES_UNDER_M_S: f64 = 0.06;
/// The longest step the ball is moved in, in seconds.
const STEP_S: f64 = 1.0 / 120.0;
/// How far over the ground a ball lies, in metres.
const BALL_RADIUS_M: f64 = 0.021;
/// The share of its speed a ball keeps that meets a tree or a wall.
const OFF_SOLID_KEEPS: f64 = 0.35;
/// The longest hole that wants three strokes, and that wants four, in metres.
const PAR_UP_TO_M: [f64; 2] = [215.0, 430.0];
/// How much further than the pin a putt with all its power would roll, as a share and in metres.
const PUTT_PAST: (f64, f64) = (1.7, 2.0);
/// How far past the pin a good putt would roll, in metres.
const PUTT_ON_M: f64 = 0.6;
/// The least power a stroke has.
const LEAST_POWER: f64 = 0.04;

rule_struct! {
    /// How golf is played.
    pub struct GolfRules under "golf" {
        /// 1 lets players tee off on the map's golf courses.
        enabled: 1.0,
        /// The share of the holes near players that others play too.
        in_use_share: 0.45,
        /// How far beside a tee somebody may still tee off, in metres.
        join_m: 1.5,
        /// How near their ball a golfer must be to play it, in metres.
        reach_m: 2.2,
        /// How long the power of a swing takes to rise, and then again to fall, in seconds.
        rises_s: 1.3,
        /// How far from the hole the putter is taken off the green, in metres.
        putts_within_m: 12.0,
        /// The radius of the hole as it counts, in metres.
        cup_m: 0.14,
        /// The fastest a ball drops into the hole, in metres per second.
        drops_under_m_s: 2.4,
        /// How much the wind drives a ball in the air, in metres per second squared for each
        /// metre per second of it.
        wind_drives: 0.07,
        /// How many times as far as the hole is long a ball may be from the pin before it is
        /// lost.
        lost_beyond: 1.5,
        /// How long a ball may move before it is lost, on a roof for one, in seconds.
        moves_for_s: 45.0,
        /// The strokes after which a hole is given up.
        most_strokes: 15.0,
    }
}

/// What a ball lies on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turf {
    /// Where a hole begins.
    Tee,
    /// Short grass.
    Fairway,
    /// The shortest, round the hole.
    Green,
    /// Long grass and all else.
    Rough,
    /// Sand.
    Sand,
    /// Water, which the ball is lost in.
    Water,
}

impl Turf {
    /// How hard it is to roll on, as a share of the ball's weight.
    fn drags(self) -> f64 {
        match self {
            Self::Green => 0.065,
            Self::Tee | Self::Fairway => 0.14,
            Self::Rough => 0.38,
            Self::Sand | Self::Water => 1.1,
        }
    }

    /// The share of its speed downward and along the ground that a ball keeps.
    fn bounces(self) -> (f64, f64) {
        match self {
            Self::Green => (0.3, 0.34),
            Self::Tee | Self::Fairway => (0.34, 0.42),
            Self::Rough => (0.24, 0.3),
            Self::Sand | Self::Water => (0.0, 0.12),
        }
    }

    /// The share of its reach a club has from here.
    pub fn helps(self) -> f64 {
        match self {
            Self::Rough => 0.85,
            Self::Sand => 0.65,
            _ => 1.0,
        }
    }

    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Tee => "the tee",
            Self::Fairway => "the fairway",
            Self::Green => "the green",
            Self::Rough => "the rough",
            Self::Sand => "the sand",
            Self::Water => "the water",
        }
    }
}

/// A club.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Club {
    /// For the longest strokes, off a tee.
    Driver,
    /// For long strokes from the fairway.
    Wood,
    /// An iron for the middle of a hole.
    FiveIron,
    /// An iron for the way to the green.
    EightIron,
    /// For short high strokes.
    Wedge,
    /// For the shortest, and out of the sand.
    SandWedge,
    /// For rolling the ball.
    Putter,
}

impl Club {
    /// Every club, the longest first.
    pub const ALL: [Self; 7] = [
        Self::Driver,
        Self::Wood,
        Self::FiveIron,
        Self::EightIron,
        Self::Wedge,
        Self::SandWedge,
        Self::Putter,
    ];

    /// How far it sends a ball through the air at most, in metres, and how steeply the ball
    /// goes off, in radians. The putter does not lift it.
    pub fn sends(self) -> (f64, f64) {
        match self {
            Self::Driver => (205.0, 0.26),
            Self::Wood => (180.0, 0.29),
            Self::FiveIron => (150.0, 0.33),
            Self::EightIron => (118.0, 0.42),
            Self::Wedge => (85.0, 0.56),
            Self::SandWedge => (48.0, 0.78),
            Self::Putter => (0.0, 0.0),
        }
    }

    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Driver => "driver",
            Self::Wood => "wood",
            Self::FiveIron => "five iron",
            Self::EightIron => "eight iron",
            Self::Wedge => "wedge",
            Self::SandWedge => "sand wedge",
            Self::Putter => "putter",
        }
    }
}

/// The ground a hole lies on, as whoever runs it knows it. Places are east, north and up, in
/// metres.
pub trait Links {
    /// How high the ground is and what is on it, if that is known yet.
    fn ground(&self, at: (f64, f64)) -> Option<(f64, Turf)>;

    /// Something solid between two places: the share of the way it is at, and which way its
    /// surface faces, as a unit vector.
    fn meets(&self, from: [f64; 3], to: [f64; 3]) -> Option<(f64, [f64; 3])>;

    /// The wind towards the east and the north, in metres per second.
    fn wind_m_s(&self) -> (f64, f64);
}

/// How a hole stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GolfPhase {
    /// The ball lies, and the golfer is to play it.
    Lies,
    /// The golfer swings: for how long already, in seconds.
    Swings(f64),
    /// The ball is on its way.
    Moves,
    /// It is in the hole, or the hole was given up.
    Over,
}

/// Something that happened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GolfEvent {
    /// The ball was struck.
    Struck(Club),
    /// It came down on this, for the first time after a stroke.
    Landed(Turf),
    /// It met something solid.
    Knocked,
    /// It lies still.
    Stopped(Turf),
    /// It was lost, which costs a stroke, and lies where it was played from.
    Lost,
    /// It is in the hole.
    Holed,
    /// There were too many strokes.
    GivenUp,
}

/// One hole as one golfer plays it.
#[derive(Debug, Clone, PartialEq)]
pub struct Golf {
    rules: GolfRules,
    pin: (f64, f64),
    long_m: f64,
    ball: [f64; 3],
    velocity: [f64; 3],
    in_air: bool,
    has_landed: bool,
    played_from: [f64; 3],
    turf: Turf,
    phase: GolfPhase,
    strokes: u32,
    left_s: f64,
    moved_s: f64,
}

impl Golf {
    /// A ball on its tee, and the pin, in metres east and north. `None` while the ground at the
    /// tee is not known.
    pub fn new(
        rules: GolfRules,
        tee: (f64, f64),
        pin: (f64, f64),
        links: &dyn Links,
    ) -> Option<Self> {
        let (height_m, _) = links.ground(tee)?;
        let ball = [tee.0, tee.1, height_m + BALL_RADIUS_M];
        Some(Self {
            rules,
            pin,
            long_m: hypot(pin.0 - tee.0, pin.1 - tee.1),
            ball,
            velocity: [0.0; 3],
            in_air: false,
            has_landed: false,
            played_from: ball,
            turf: Turf::Tee,
            phase: GolfPhase::Lies,
            strokes: 0,
            left_s: 0.0,
            moved_s: 0.0,
        })
    }

    /// Where the middle of the ball is, in metres east, north and up.
    pub fn ball(&self) -> [f64; 3] {
        self.ball
    }

    /// How the hole stands.
    pub fn phase(&self) -> GolfPhase {
        self.phase
    }

    /// What the ball lies on.
    pub fn turf(&self) -> Turf {
        self.turf
    }

    /// How many strokes there have been, with those a lost ball costs.
    pub fn strokes(&self) -> u32 {
        self.strokes
    }

    /// How long the hole is, in metres.
    pub fn long_m(&self) -> f64 {
        self.long_m
    }

    /// How far the ball is from the pin, in metres.
    pub fn left_m(&self) -> f64 {
        hypot(self.pin.0 - self.ball[0], self.pin.1 - self.ball[1])
    }

    /// How many strokes a good golfer needs.
    pub fn par(&self) -> u32 {
        par_of(self.long_m)
    }

    /// The club for the ball where it lies: the shortest that reaches the pin.
    pub fn club(&self) -> Club {
        let left_m = self.left_m();
        let putts = match self.turf {
            Turf::Green => true,
            Turf::Tee | Turf::Fairway => left_m <= self.rules.putts_within_m,
            _ => false,
        };
        if putts {
            return Club::Putter;
        }
        let longest = match self.turf {
            Turf::Tee => 0,
            Turf::Fairway => 1,
            Turf::Sand => 4,
            _ => 2,
        };
        let clubs = Club::ALL[longest..Club::ALL.len() - 1].iter().rev();
        let mut reach = clubs
            .copied()
            .filter(|club| club.sends().0 * self.turf.helps() >= left_m);
        reach.next().unwrap_or(Club::ALL[longest])
    }

    /// The power of the swing now, 0 to 1.
    pub fn power(&self) -> f64 {
        let GolfPhase::Swings(since_s) = self.phase else {
            return 0.0;
        };
        let rises_s = self.rules.rises_s.max(0.1);
        (1.0 - (since_s / rises_s - 1.0).abs()).clamp(0.0, 1.0)
    }

    /// The golfer presses: this begins a swing, or strikes the ball `toward` the east and the
    /// north with the power the swing has.
    pub fn press(&mut self, toward: (f64, f64)) -> Option<GolfEvent> {
        match self.phase {
            GolfPhase::Lies => {
                self.phase = GolfPhase::Swings(0.0);
                None
            }
            GolfPhase::Swings(_) => {
                let club = self.club();
                self.strike(club, self.power().max(LEAST_POWER), toward);
                Some(GolfEvent::Struck(club))
            }
            _ => None,
        }
    }

    /// Strikes a ball that lies with a power, 0 to 1, `toward` the east and the north.
    pub fn play(&mut self, power: f64, toward: (f64, f64)) -> Option<GolfEvent> {
        if self.phase != GolfPhase::Lies {
            return None;
        }
        let club = self.club();
        self.strike(club, power.clamp(LEAST_POWER, 1.0), toward);
        Some(GolfEvent::Struck(club))
    }

    /// Lets go of a swing without striking.
    pub fn put_down(&mut self) {
        if matches!(self.phase, GolfPhase::Swings(_)) {
            self.phase = GolfPhase::Lies;
        }
    }

    fn strike(&mut self, club: Club, power: f64, toward: (f64, f64)) {
        let long = hypot(toward.0, toward.1).max(1e-9);
        let way = (toward.0 / long, toward.1 / long);
        let (reach_m, steep) = club.sends();
        let (level_m_s, up_m_s) = if club == Club::Putter {
            let far_m = putt_reach_m(self.left_m()) * power;
            ((2.0 * self.turf.drags() * G_M_S2 * far_m).sqrt(), 0.0)
        } else {
            let far_m = reach_m * self.turf.helps() * power;
            let speed = (far_m * G_M_S2 / (2.0 * steep).sin()).sqrt();
            let (sin, cos) = steep.sin_cos();
            (speed * cos, speed * sin)
        };
        self.velocity = [way.0 * level_m_s, way.1 * level_m_s, up_m_s];
        self.in_air = up_m_s > 0.0;
        self.has_landed = false;
        self.played_from = self.ball;
        self.strokes += 1;
        self.left_s = 0.0;
        self.moved_s = 0.0;
        self.phase = GolfPhase::Moves;
    }

    /// Moves the ball and the swing on by `dt` seconds. A ball over ground that is not known yet
    /// waits for it.
    pub fn step(&mut self, dt: f64, links: &dyn Links) -> Vec<GolfEvent> {
        let mut events = Vec::new();
        if let GolfPhase::Swings(since_s) = self.phase {
            let since_s = since_s + dt;
            self.phase = if since_s >= self.rules.rises_s * 2.0 {
                GolfPhase::Lies
            } else {
                GolfPhase::Swings(since_s)
            };
        }
        self.left_s += dt;
        while self.phase == GolfPhase::Moves && self.left_s >= STEP_S {
            let went = if self.in_air {
                self.fly(links, &mut events)
            } else {
                self.roll(links, &mut events)
            };
            if went.is_none() {
                self.left_s = 0.0;
                break;
            }
            self.left_s -= STEP_S;
            self.moved_s += STEP_S;
            let is_far = self.left_m() > (self.long_m * self.rules.lost_beyond).max(60.0);
            if self.phase == GolfPhase::Moves && (is_far || self.moved_s > self.rules.moves_for_s) {
                self.lose(&mut events);
            }
        }
        events
    }

    fn lose(&mut self, events: &mut Vec<GolfEvent>) {
        self.strokes += 1;
        self.ball = self.played_from;
        self.velocity = [0.0; 3];
        self.phase = GolfPhase::Lies;
        events.push(GolfEvent::Lost);
        self.give_up(events);
    }

    fn give_up(&mut self, events: &mut Vec<GolfEvent>) {
        if f64::from(self.strokes) >= self.rules.most_strokes {
            self.phase = GolfPhase::Over;
            events.push(GolfEvent::GivenUp);
        }
    }

    /// Sends the ball back off what it met on its way, if anything.
    fn knock(&mut self, to: [f64; 3], links: &dyn Links, events: &mut Vec<GolfEvent>) -> bool {
        let Some((share, normal)) = links.meets(self.ball, to) else {
            return false;
        };
        let into: f64 = dot(self.velocity, normal);
        if into >= 0.0 {
            return false;
        }
        for axis in 0..3 {
            // It stops short of what it met.
            let step = (to[axis] - self.ball[axis]) * (share * 0.9).clamp(0.0, 1.0);
            self.ball[axis] += step;
            let back = self.velocity[axis] - 2.0 * into * normal[axis];
            self.velocity[axis] = back * OFF_SOLID_KEEPS;
        }
        events.push(GolfEvent::Knocked);
        true
    }

    fn fly(&mut self, links: &dyn Links, events: &mut Vec<GolfEvent>) -> Option<()> {
        let wind = links.wind_m_s();
        self.velocity[0] += wind.0 * self.rules.wind_drives * STEP_S;
        self.velocity[1] += wind.1 * self.rules.wind_drives * STEP_S;
        self.velocity[2] -= G_M_S2 * STEP_S;
        let to: [f64; 3] =
            std::array::from_fn(|axis| self.ball[axis] + self.velocity[axis] * STEP_S);
        let (ground_m, turf) = links.ground((to[0], to[1]))?;
        if self.knock(to, links, events) {
            return Some(());
        }
        self.ball = to;
        if to[2] > ground_m + BALL_RADIUS_M {
            return Some(());
        }
        self.ball[2] = ground_m + BALL_RADIUS_M;
        self.turf = turf;
        if !self.has_landed {
            self.has_landed = true;
            events.push(GolfEvent::Landed(turf));
        }
        if turf == Turf::Water {
            self.lose(events);
            return Some(());
        }
        let normal = self.normal_at(ground_m, links);
        let into = dot(self.velocity, normal);
        let (up, along) = turf.bounces();
        for (axis, way) in normal.into_iter().enumerate() {
            let slides = self.velocity[axis] - into * way;
            self.velocity[axis] = slides * along - into.min(0.0) * way * up;
        }
        if dot(self.velocity, normal) < BOUNCES_FROM_M_S {
            self.in_air = false;
        }
        Some(())
    }

    /// Which way the ground under the ball faces.
    fn normal_at(&self, ground_m: f64, links: &dyn Links) -> [f64; 3] {
        let (east, north) = self.slope_at(ground_m, links);
        let long = (east * east + north * north + 1.0).sqrt();
        [-east / long, -north / long, 1.0 / long]
    }

    /// How much the ground under the ball rises for each metre east and north.
    fn slope_at(&self, ground_m: f64, links: &dyn Links) -> (f64, f64) {
        let rises = |east: f64, north: f64| {
            let there = links.ground((self.ball[0] + east, self.ball[1] + north));
            there.map_or(0.0, |(height_m, _)| (height_m - ground_m) / SLOPE_OVER_M)
        };
        (rises(SLOPE_OVER_M, 0.0), rises(0.0, SLOPE_OVER_M))
    }

    fn roll(&mut self, links: &dyn Links, events: &mut Vec<GolfEvent>) -> Option<()> {
        let (ground_m, turf) = links.ground((self.ball[0], self.ball[1]))?;
        self.turf = turf;
        if turf == Turf::Water {
            self.lose(events);
            return Some(());
        }
        let (east, north) = self.slope_at(ground_m, links);
        let speed = hypot(self.velocity[0], self.velocity[1]);
        let drags = turf.drags();
        if speed < LIES_UNDER_M_S && hypot(east, north) < drags {
            self.velocity = [0.0; 3];
            self.phase = GolfPhase::Lies;
            events.push(GolfEvent::Stopped(turf));
            self.give_up(events);
            return Some(());
        }
        let slows = (drags * G_M_S2 * STEP_S / speed.max(1e-6)).min(1.0);
        self.velocity[0] -= self.velocity[0] * slows + east * G_M_S2 * STEP_S;
        self.velocity[1] -= self.velocity[1] * slows + north * G_M_S2 * STEP_S;
        let to = (
            self.ball[0] + self.velocity[0] * STEP_S,
            self.ball[1] + self.velocity[1] * STEP_S,
        );
        let (next_m, _) = links.ground(to)?;
        let to = [to.0, to.1, next_m + BALL_RADIUS_M];
        if self.knock(to, links, events) {
            return Some(());
        }
        let passes_m = self.passes_pin_m(to);
        self.ball = to;
        self.velocity[2] = 0.0;
        if passes_m < self.rules.cup_m && speed < self.rules.drops_under_m_s {
            self.ball = [self.pin.0, self.pin.1, next_m - BALL_RADIUS_M];
            self.velocity = [0.0; 3];
            self.phase = GolfPhase::Over;
            events.push(GolfEvent::Holed);
        }
        Some(())
    }

    /// How near the pin the ball comes on its way to a place, in metres.
    fn passes_pin_m(&self, to: [f64; 3]) -> f64 {
        let way = (to[0] - self.ball[0], to[1] - self.ball[1]);
        let from = (self.pin.0 - self.ball[0], self.pin.1 - self.ball[1]);
        let long2 = (way.0 * way.0 + way.1 * way.1).max(1e-12);
        let share = ((from.0 * way.0 + from.1 * way.1) / long2).clamp(0.0, 1.0);
        hypot(from.0 - way.0 * share, from.1 - way.1 * share)
    }
}

/// How far a putt with all its power rolls on level ground, `left_m` metres from the pin.
fn putt_reach_m(left_m: f64) -> f64 {
    left_m * PUTT_PAST.0 + PUTT_PAST.1
}

/// The power of a putt that rolls a little past the pin on level ground, `left_m` metres from
/// it, 0 to 1.
pub fn putt_power(left_m: f64) -> f64 {
    ((left_m + PUTT_ON_M) / putt_reach_m(left_m)).clamp(0.0, 1.0)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn par_of(long_m: f64) -> u32 {
    3 + PAR_UP_TO_M.iter().filter(|up_to| long_m > **up_to).count() as u32
}

/// What golfers call so many strokes on a hole of this par.
pub fn score_name(strokes: u32, par: u32) -> String {
    let over = i64::from(strokes) - i64::from(par);
    if strokes == 1 {
        return "a hole in one".to_owned();
    }
    match over {
        ..=-3 => "an albatross".to_owned(),
        -2 => "an eagle".to_owned(),
        -1 => "a birdie".to_owned(),
        0 => "par".to_owned(),
        1 => "a bogey".to_owned(),
        2 => "a double bogey".to_owned(),
        _ => format!("{over} over par"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hole along the north: a green round the pin, a fairway to it, and rough beside.
    struct Lawn {
        slope: f64,
        wind: (f64, f64),
        wall_at_m: Option<f64>,
        known_to_m: f64,
        water: bool,
    }

    const PLAIN: Lawn = Lawn {
        slope: 0.0,
        wind: (0.0, 0.0),
        wall_at_m: None,
        known_to_m: 1e9,
        water: false,
    };

    impl Links for Lawn {
        fn ground(&self, (east, north): (f64, f64)) -> Option<(f64, Turf)> {
            if north > self.known_to_m {
                return None;
            }
            let turf = if hypot(east, north - 300.0) < 14.0 {
                Turf::Green
            } else if self.water && (120.0..220.0).contains(&north) {
                Turf::Water
            } else if east.abs() < 18.0 {
                Turf::Fairway
            } else {
                Turf::Rough
            };
            Some((east * self.slope, turf))
        }

        fn meets(&self, from: [f64; 3], to: [f64; 3]) -> Option<(f64, [f64; 3])> {
            let at = self.wall_at_m?;
            (from[1] < at && to[1] >= at)
                .then(|| ((at - from[1]) / (to[1] - from[1]), [0.0, -1.0, 0.0]))
        }

        fn wind_m_s(&self) -> (f64, f64) {
            self.wind
        }
    }

    fn hole(links: &Lawn) -> Golf {
        Golf::new(GolfRules::default(), (0.0, 0.0), (0.0, 300.0), links).unwrap()
    }

    /// Strikes with a power and waits for the ball.
    fn play(golf: &mut Golf, links: &Lawn, power: f64, toward: (f64, f64)) -> Vec<GolfEvent> {
        assert_eq!(golf.press(toward), None);
        let mut events = Vec::new();
        while golf.power() < power {
            events.extend(golf.step(1.0 / 60.0, links));
        }
        events.extend(golf.press(toward));
        for _ in 0..60 * 60 {
            if golf.phase() != GolfPhase::Moves {
                break;
            }
            events.extend(golf.step(1.0 / 60.0, links));
        }
        events
    }

    fn to_pin(golf: &Golf) -> (f64, f64) {
        (-golf.ball()[0], 300.0 - golf.ball()[1])
    }

    #[test]
    fn a_drive_goes_as_far_as_the_club_sends_it_and_rolls_on() {
        let mut golf = hole(&PLAIN);
        assert_eq!((golf.par(), golf.club()), (4, Club::Driver));
        let events = play(&mut golf, &PLAIN, 0.97, (0.0, 1.0));
        assert_eq!(events.first(), Some(&GolfEvent::Struck(Club::Driver)));
        assert!(events.contains(&GolfEvent::Landed(Turf::Fairway)));
        let far = golf.ball()[1];
        assert!((205.0..260.0).contains(&far), "{far}");
        assert_eq!(golf.phase(), GolfPhase::Lies);
    }

    #[test]
    fn a_hole_is_played_from_the_tee_into_the_cup() {
        let mut golf = hole(&PLAIN);
        for _ in 0..12 {
            if golf.phase() == GolfPhase::Over {
                break;
            }
            let left = golf.left_m();
            let club = golf.club();
            // With as much of a club as it wants, a little less for the roll.
            let power = if club == Club::Putter {
                putt_power(left)
            } else {
                (left * 0.9 / (club.sends().0 * golf.turf().helps())).min(0.96)
            };
            let toward = to_pin(&golf);
            play(&mut golf, &PLAIN, power, toward);
        }
        assert_eq!(golf.phase(), GolfPhase::Over);
        assert!((3..=6).contains(&golf.strokes()), "{}", golf.strokes());
    }

    #[test]
    fn a_putt_too_fast_goes_over_the_hole() {
        let links = PLAIN;
        let mut golf = hole(&links);
        golf.ball = [0.0, 297.0, BALL_RADIUS_M];
        golf.turf = Turf::Green;
        golf.velocity = [0.0, 4.0, 0.0];
        golf.phase = GolfPhase::Moves;
        while golf.phase() == GolfPhase::Moves {
            golf.step(1.0 / 60.0, &links);
        }
        assert_eq!(golf.phase(), GolfPhase::Lies);
        assert!(golf.ball()[1] > 301.0);
    }

    #[test]
    fn wind_and_slopes_turn_the_ball_and_walls_stop_it() {
        let blown = Lawn {
            wind: (6.0, 0.0),
            ..PLAIN
        };
        let mut golf = hole(&blown);
        play(&mut golf, &blown, 0.9, (0.0, 1.0));
        assert!(golf.ball()[0] > 2.0, "{:?}", golf.ball());
        let tilted = Lawn {
            slope: 0.05,
            ..PLAIN
        };
        let mut golf = hole(&tilted);
        play(&mut golf, &tilted, 0.5, (0.0, 1.0));
        assert!(golf.ball()[0] < -1.0, "{:?}", golf.ball());
        let walled = Lawn {
            wall_at_m: Some(60.0),
            ..PLAIN
        };
        let mut golf = hole(&walled);
        let events = play(&mut golf, &walled, 0.9, (0.0, 1.0));
        assert!(events.contains(&GolfEvent::Knocked));
        assert!(golf.ball()[1] < 60.0);
    }

    #[test]
    fn a_ball_in_the_water_costs_a_stroke_and_comes_back() {
        let pond = Lawn {
            water: true,
            ..PLAIN
        };
        let mut golf = hole(&pond);
        let events = play(&mut golf, &pond, 0.8, (0.0, 1.0));
        assert!(events.contains(&GolfEvent::Lost), "{events:?}");
        assert_eq!((golf.strokes(), golf.phase()), (2, GolfPhase::Lies));
        assert_eq!(golf.ball()[1], 0.0);
        // Again and again, until it is given up.
        while golf.phase() != GolfPhase::Over {
            play(&mut golf, &pond, 0.8, (0.0, 1.0));
        }
        assert!(golf.strokes() >= 15);
    }

    #[test]
    fn a_ball_waits_over_ground_that_is_not_known_and_a_swing_runs_out() {
        let half = Lawn {
            known_to_m: 80.0,
            ..PLAIN
        };
        let mut golf = hole(&half);
        play(&mut golf, &half, 0.9, (0.0, 1.0));
        assert_eq!(golf.phase(), GolfPhase::Moves);
        assert!(golf.ball()[1] <= 80.0 && golf.ball()[2] > 5.0);
        let mut golf = hole(&PLAIN);
        golf.press((0.0, 1.0));
        for _ in 0..200 {
            golf.step(1.0 / 60.0, &PLAIN);
        }
        assert_eq!((golf.phase(), golf.strokes()), (GolfPhase::Lies, 0));
        golf.press((0.0, 1.0));
        golf.put_down();
        assert_eq!(golf.phase(), GolfPhase::Lies);
    }

    #[test]
    fn scores_have_their_names() {
        assert_eq!(score_name(4, 4), "par");
        assert_eq!(score_name(1, 3), "a hole in one");
        assert_eq!(score_name(2, 5), "an albatross");
        assert_eq!(score_name(8, 4), "4 over par");
    }
}
