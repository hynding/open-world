//! The stalls: bottles to knock off a shelf, necks to throw rings over, and balloons to
//! burst.

use super::{
    BEST_POWER, GRAVITY_M_S2, Meter, PIER_EYE_M, PierEvent, PierGameKind, PierHands, PierLook,
    PierPart, PierRules, PierStanding, PrizeSize,
};
use ow_math::{DVec3, Quat, SeededRng};

/// How far to a side of the middle whoever throws can step, and how fast, in metres and
/// metres per second.
const STEPS_ASIDE_M: f64 = 0.8;
const STEPS_M_S: f64 = 1.1;
/// Where the hand lets go: to the right of the eyes, how high, and how far before the front.
const HAND_M: (f64, f64, f64) = (0.18, 1.42, 0.0);
/// The longest step something thrown is moved in, in seconds.
const STEP_S: f64 = 1.0 / 240.0;
/// How long it is looked at what came of the last throw, in seconds.
const LOOKS_BACK_S: f64 = 1.4;

/// How wide and high a bottle is, in metres.
pub const BOTTLE_M: (f64, f64) = (0.11, 0.25);
/// How high the shelf with the bottles is, and how far away, in metres.
pub const BOTTLES_AT_M: (f64, f64) = (1.0, 2.7);
/// How many balls there are for the bottles, and how thick one is, in metres.
const BALLS: u32 = 3;
const BALL_RADIUS_M: f64 = 0.042;
/// How far apart two bottles on the shelf stand, in metres.
const BOTTLES_APART_M: f64 = 0.125;
/// The share of the ball's speed a bottle takes on, and what the ball keeps of it.
const BOTTLE_TAKES: f64 = 0.7;
const BALL_KEEPS: f64 = 0.62;
/// A bottle pushed faster than this falls, in metres per second.
const TOPPLES_M_S: f64 = 0.7;
/// The share of its speed a falling bottle gives to one right in its way.
const PASSES_ON: f64 = 0.65;

/// How many bottles the rings go over: in a row, and rows.
pub const NECKS: (u32, u32) = (7, 6);
/// How far apart they stand, how high their necks end and how far away the nearest are, in
/// metres.
const NECKS_APART_M: f64 = 0.2;
const NECKS_UP_M: f64 = 1.02;
const NECKS_FROM_M: f64 = 1.35;
const RINGS: u32 = 6;
/// How far from the middle of a neck a ring still goes over it, in metres.
const RINGS_WITHIN_M: f64 = 0.055;

/// How wide a balloon is, in metres.
pub const BALLOON_M: f64 = 0.24;
/// How many balloons there are in a row, and rows.
const BALLOONS: (u32, u32) = (6, 4);
const BALLOONS_APART_M: f64 = 0.31;
/// How high the middle of the board is and how far away it is, in metres.
const BOARD_AT_M: (f64, f64) = (1.6, 2.75);
const DARTS: u32 = 4;

/// Where the neck of a bottle of the ring toss ends, by its place in its row and its row.
pub fn neck_at(across: u32, row: u32) -> DVec3 {
    let aside = f64::from(across) - f64::from(NECKS.0 - 1) * 0.5;
    DVec3::new(
        aside * NECKS_APART_M,
        NECKS_UP_M,
        -NECKS_FROM_M - f64::from(row) * NECKS_APART_M,
    )
}

/// Where the middle of a balloon is, by its number.
pub fn pier_balloon_at(number: u32) -> DVec3 {
    let (across, row) = (number % BALLOONS.0, number / BALLOONS.0);
    let from_middle = |at: u32, count: u32| f64::from(at) - f64::from(count - 1) * 0.5;
    DVec3::new(
        from_middle(across, BALLOONS.0) * BALLOONS_APART_M,
        BOARD_AT_M.0 + from_middle(row, BALLOONS.1) * BALLOONS_APART_M,
        -BOARD_AT_M.1,
    )
}

/// A bottle, and how it falls once it does.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bottle {
    /// Its middle.
    at: DVec3,
    /// How fast it goes once it has been knocked down.
    falls: Option<DVec3>,
    lean_rad: f64,
}

impl Bottle {
    /// Three at the bottom, two over them and one on top.
    fn stacked() -> Vec<Self> {
        let place = |across: f64, level: f64| Self {
            at: DVec3::new(
                across * BOTTLES_APART_M,
                BOTTLES_AT_M.0 + (level + 0.5) * BOTTLE_M.1,
                -BOTTLES_AT_M.1,
            ),
            falls: None,
            lean_rad: 0.0,
        };
        vec![
            place(-1.0, 0.0),
            place(0.0, 0.0),
            place(1.0, 0.0),
            place(-0.5, 1.0),
            place(0.5, 1.0),
            place(0.0, 2.0),
        ]
    }
}

/// The two bottles each of the upper ones stands on.
const STANDS_ON: [(usize, [usize; 2]); 3] = [(3, [0, 1]), (4, [1, 2]), (5, [3, 4])];

/// Something in the air.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Flying {
    at: DVec3,
    velocity: DVec3,
    gone_s: f64,
}

/// What a stall has standing there, and what has been thrown.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Stall {
    kind: PierGameKind,
    aside_m: f64,
    meter: Meter,
    left: u32,
    flying: Option<Flying>,
    bottles: Vec<Bottle>,
    /// Which balloons are whole.
    balloons: Vec<bool>,
    /// Where each thing thrown came to lie, and stays to be seen.
    lies: Vec<DVec3>,
    hits: u32,
    throws: u32,
    rests_s: f64,
}

impl Stall {
    pub(super) fn new(kind: PierGameKind) -> Self {
        let left = match kind {
            PierGameKind::Rings => RINGS,
            PierGameKind::Balloons => DARTS,
            _ => BALLS,
        };
        Self {
            kind,
            aside_m: 0.0,
            meter: Meter::default(),
            left,
            flying: None,
            bottles: if kind == PierGameKind::Bottles {
                Bottle::stacked()
            } else {
                Vec::new()
            },
            balloons: if kind == PierGameKind::Balloons {
                vec![true; (BALLOONS.0 * BALLOONS.1) as usize]
            } else {
                Vec::new()
            },
            lies: Vec::new(),
            hits: 0,
            throws: 0,
            rests_s: 0.0,
        }
    }

    pub(super) fn aside_m(&self) -> f64 {
        self.aside_m
    }

    fn eyes(&self) -> DVec3 {
        DVec3::new(self.aside_m, PIER_EYE_M.0, PIER_EYE_M.1)
    }

    /// The place among what is thrown at that somebody looks at.
    fn looked_at(&self, (aside_rad, up_rad): (f64, f64)) -> DVec3 {
        let way = DVec3::new(
            aside_rad.sin() * up_rad.cos(),
            up_rad.sin(),
            -aside_rad.cos() * up_rad.cos(),
        );
        let eyes = self.eyes();
        // Rings come down on the necks, and all else goes to what stands there.
        let far = if self.kind == PierGameKind::Rings {
            (NECKS_UP_M - eyes.y) / way.y.min(-0.05)
        } else {
            let away_m = if self.kind == PierGameKind::Bottles {
                BOTTLES_AT_M.1
            } else {
                BOARD_AT_M.1
            };
            (-away_m - eyes.z) / way.z.min(-0.2)
        };
        eyes + way * far.min(6.0)
    }

    /// Which way to look to see a place, as [`PierHands::looks_rad`] has it.
    pub(super) fn looks_to(&self, at: DVec3) -> (f64, f64) {
        let to = at - self.eyes();
        (to.x.atan2(-to.z), to.y.atan2(to.x.hypot(to.z)))
    }

    /// The speed a throw at a place goes off with. At the best power it goes there.
    fn thrown(&self, to: DVec3, power: f64) -> Flying {
        // How steeply it goes off, in radians, and how much of the speed is in the power.
        let (loft_rad, spread) = match self.kind {
            PierGameKind::Rings => (0.75_f64, 0.3),
            PierGameKind::Balloons => (0.12, 0.7),
            _ => (0.14, 0.7),
        };
        let from = DVec3::new(self.aside_m + HAND_M.0, HAND_M.1, HAND_M.2);
        let way = to - from;
        let level_m = way.x.hypot(way.z).max(0.3);
        // Steeper for what is far above.
        let loft_rad = loft_rad.max((way.y / level_m).atan() + 0.1);
        let over_m = (level_m * loft_rad.tan() - way.y).max(0.01);
        let speed = (GRAVITY_M_S2 * 0.5 / over_m).sqrt() * level_m / loft_rad.cos();
        let speed = speed * (1.0 + spread * (power - BEST_POWER));
        let along = speed * loft_rad.cos() / level_m;
        Flying {
            at: from,
            velocity: DVec3::new(way.x * along, speed * loft_rad.sin(), way.z * along),
            gone_s: 0.0,
        }
    }

    pub(super) fn step(
        &mut self,
        hands: &PierHands,
        rules: &PierRules,
        rng: &mut SeededRng,
        dt: f64,
        events: &mut Vec<PierEvent>,
    ) -> bool {
        self.aside_m = (self.aside_m + hands.right.clamp(-1.0, 1.0) * STEPS_M_S * dt)
            .clamp(-STEPS_ASIDE_M, STEPS_ASIDE_M);
        let can_throw = self.flying.is_none() && self.left > 0;
        let presses = hands.presses && can_throw;
        if let Some(power) = self.meter.step(presses, rules.rises_s, dt) {
            let mut off = || rng.range(-1.0, 1.0) * rules.hand_off_rad;
            let looks_rad = (hands.looks_rad.0 + off(), hands.looks_rad.1 + off());
            self.flying = Some(self.thrown(self.looked_at(looks_rad), power));
            self.left -= 1;
            self.throws += 1;
            events.push(PierEvent::Sent);
        }
        let steps = (dt / STEP_S).ceil().max(1.0);
        for _ in 0..steps as u32 {
            self.moves(dt / steps, events);
        }
        if self.flying.is_some() || self.left > 0 {
            self.rests_s = 0.0;
            // With nothing left to hit there is nothing left to throw at.
            if self.flying.is_none() && self.has_cleared() {
                self.left = 0;
            }
            return true;
        }
        self.rests_s += dt;
        self.rests_s < LOOKS_BACK_S
    }

    fn has_cleared(&self) -> bool {
        self.kind == PierGameKind::Bottles && self.hits as usize == self.bottles.len()
    }

    /// One short step of all that moves.
    fn moves(&mut self, dt: f64, events: &mut Vec<PierEvent>) {
        for bottle in &mut self.bottles {
            if let Some(falls) = &mut bottle.falls
                && bottle.at.y > BOTTLE_M.0 * 0.5
            {
                falls.y -= GRAVITY_M_S2 * dt;
                bottle.at += *falls * dt;
                bottle.lean_rad += 7.0 * dt;
            }
        }
        let Some(mut flying) = self.flying else {
            return;
        };
        let before = flying.at;
        flying.velocity.y -= GRAVITY_M_S2 * dt;
        flying.at += flying.velocity * dt;
        flying.gone_s += dt;
        self.flying = Some(flying);
        match self.kind {
            PierGameKind::Bottles => self.meets_bottles(&mut flying, events),
            PierGameKind::Rings => self.meets_necks(before, &mut flying, events),
            _ => self.meets_board(before, &flying, events),
        }
        if self.flying.is_none() {
            return;
        }
        self.flying = Some(flying);
        let is_done = flying.at.y < 0.04 || flying.at.z < -3.1 || flying.gone_s > 4.0;
        if is_done {
            self.lands(None, events);
        }
    }

    /// Ends the flight of what was thrown. It stays where it lies, if it does.
    fn lands(&mut self, lies: Option<DVec3>, events: &mut Vec<PierEvent>) {
        self.flying = None;
        match lies {
            Some(at) => self.lies.push(at),
            None if self.kind != PierGameKind::Bottles => events.push(PierEvent::Missed),
            None => {}
        }
    }

    fn meets_bottles(&mut self, ball: &mut Flying, events: &mut Vec<PierEvent>) {
        for index in 0..self.bottles.len() {
            let bottle = self.bottles[index];
            let to = bottle.at - ball.at;
            let level_m = to.x.hypot(to.z);
            let touches = bottle.falls.is_none()
                && level_m < BALL_RADIUS_M + BOTTLE_M.0 * 0.5
                && to.y.abs() < BALL_RADIUS_M + BOTTLE_M.1 * 0.5;
            if !touches {
                continue;
            }
            let way = DVec3::new(to.x, 0.0, to.z) / level_m.max(1e-6);
            let into = ball.velocity.dot(way);
            if into <= 0.0 {
                continue;
            }
            ball.velocity -= way * (into * (1.0 - BALL_KEEPS));
            events.push(PierEvent::Knocked);
            self.pushed(index, way * (into * BOTTLE_TAKES), events);
        }
        self.unheld(events);
    }

    /// A bottle is pushed: it falls when that is hard enough, and pushes those in its way.
    fn pushed(&mut self, index: usize, push: DVec3, events: &mut Vec<PierEvent>) {
        if self.bottles[index].falls.is_some() || push.length() < TOPPLES_M_S {
            return;
        }
        self.bottles[index].falls = Some(push + DVec3::Y * 0.4);
        self.hits += 1;
        events.push(PierEvent::Scored(1));
        let at = self.bottles[index].at;
        for other in 0..self.bottles.len() {
            let to = self.bottles[other].at - at;
            let is_beside = to.y.abs() < BOTTLE_M.1 * 0.5 && to.length() < BOTTLES_APART_M * 1.3;
            if other == index || !is_beside {
                continue;
            }
            let way = to / to.length().max(1e-6);
            let into = push.dot(way);
            if into > 0.0 {
                self.pushed(other, way * (into * PASSES_ON), events);
            }
        }
    }

    /// Those come down that have lost one of the two they stood on.
    fn unheld(&mut self, events: &mut Vec<PierEvent>) {
        for (upper, on) in STANDS_ON {
            if self.bottles[upper].falls.is_none()
                && on.iter().any(|lower| self.bottles[*lower].falls.is_some())
            {
                let gone = on.iter().filter_map(|lower| self.bottles[*lower].falls);
                let with = gone.fold(DVec3::ZERO, |sum, falls| sum + falls) * 0.3;
                self.bottles[upper].falls = Some(DVec3::new(with.x, 0.0, with.z));
                self.hits += 1;
                events.push(PierEvent::Scored(1));
            }
        }
    }

    fn meets_necks(&mut self, before: DVec3, ring: &mut Flying, events: &mut Vec<PierEvent>) {
        if !(before.y >= NECKS_UP_M && ring.at.y < NECKS_UP_M) {
            return;
        }
        let across = (ring.at.x / NECKS_APART_M + f64::from(NECKS.0 - 1) * 0.5).round();
        let row = ((-ring.at.z - NECKS_FROM_M) / NECKS_APART_M).round();
        let is_among =
            (0.0..f64::from(NECKS.0)).contains(&across) && (0.0..f64::from(NECKS.1)).contains(&row);
        if !is_among {
            return;
        }
        let neck = neck_at(across as u32, row as u32);
        let off_m = (ring.at.x - neck.x).hypot(ring.at.z - neck.z);
        if off_m < RINGS_WITHIN_M {
            self.hits += 1;
            events.push(PierEvent::Rung);
            events.push(PierEvent::Scored(1));
            self.lands(Some(neck - DVec3::Y * 0.09), events);
        } else {
            // It glances off the glass and drops between them.
            events.push(PierEvent::Knocked);
            events.push(PierEvent::Missed);
            let lies = DVec3::new(ring.at.x, NECKS_UP_M - 0.07, ring.at.z);
            self.lands(Some(lies), events);
        }
    }

    fn meets_board(&mut self, before: DVec3, dart: &Flying, events: &mut Vec<PierEvent>) {
        let plane = -BOARD_AT_M.1;
        if !(before.z > plane && dart.at.z <= plane) {
            return;
        }
        let share = (before.z - plane) / (before.z - dart.at.z).max(1e-9);
        let at = before + (dart.at - before) * share;
        let nearest = (0..self.balloons.len())
            .filter(|number| self.balloons[*number])
            .map(|number| (pier_balloon_at(number as u32).distance(at), number))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, number)) = nearest.filter(|(off_m, _)| *off_m < BALLOON_M * 0.5) {
            self.balloons[number] = false;
            self.hits += 1;
            events.push(PierEvent::Popped);
            events.push(PierEvent::Scored(1));
        } else {
            events.push(PierEvent::Knocked);
            events.push(PierEvent::Missed);
        }
        self.lands(Some(at + DVec3::Z * 0.02), events);
    }

    pub(super) fn standing(&self, rules: &PierRules) -> PierStanding {
        PierStanding {
            power: self.meter.power(rules.rises_s),
            left: self.left,
            score: self.hits,
            left_s: None,
            waits: self.flying.is_some() || self.left == 0,
        }
    }

    pub(super) fn prize(&self) -> Option<PrizeSize> {
        match (self.kind, self.hits) {
            (PierGameKind::Bottles, _) if self.has_cleared() => Some(match self.throws {
                1 => PrizeSize::Large,
                2 => PrizeSize::Middling,
                _ => PrizeSize::Small,
            }),
            (PierGameKind::Rings, 1) | (PierGameKind::Balloons, 2) => Some(PrizeSize::Small),
            (PierGameKind::Rings, 2) | (PierGameKind::Balloons, 3) => Some(PrizeSize::Middling),
            (PierGameKind::Rings, 3..) | (PierGameKind::Balloons, 4..) => Some(PrizeSize::Large),
            _ => None,
        }
    }

    /// Something that still stands there to be aimed at, by a number that picks it.
    pub(super) fn target(&self, pick: u64) -> DVec3 {
        match self.kind {
            PierGameKind::Rings => {
                let (across, rows) = (u64::from(NECKS.0), u64::from(NECKS.1));
                // The rows in the middle, where a ring that goes too far still finds one.
                neck_at(
                    (pick % across) as u32,
                    (1 + pick / across % (rows - 2)) as u32,
                )
            }
            PierGameKind::Balloons => {
                let whole: Vec<u32> = (0..self.balloons.len() as u32)
                    .filter(|number| self.balloons[*number as usize])
                    .collect();
                let number = whole.get(pick as usize % whole.len().max(1));
                pier_balloon_at(number.copied().unwrap_or(0))
            }
            _ => {
                let stands: Vec<DVec3> = self
                    .bottles
                    .iter()
                    .filter(|bottle| bottle.falls.is_none())
                    .map(|bottle| bottle.at)
                    .collect();
                // The middle of the lowest row brings down the most.
                let low = stands.iter().copied().filter(|at| {
                    (at.y - BOTTLES_AT_M.0) < BOTTLE_M.1 && (stands.len() < 6 || at.x == 0.0)
                });
                low.min_by(|a, b| a.x.abs().total_cmp(&b.x.abs()))
                    .unwrap_or(DVec3::new(0.0, BOTTLES_AT_M.0, -BOTTLES_AT_M.1))
            }
        }
    }

    pub(super) fn parts(&self) -> Vec<Option<PierPart>> {
        let most = match self.kind {
            PierGameKind::Rings => RINGS,
            PierGameKind::Balloons => DARTS,
            _ => 0,
        };
        let look = match self.kind {
            PierGameKind::Rings => PierLook::Ring,
            PierGameKind::Balloons => PierLook::Dart,
            _ => PierLook::Ball,
        };
        let bottles = self.bottles.iter().map(|bottle| {
            Some(PierPart {
                look: PierLook::Bottle,
                at: bottle.at,
                turned: Quat::from_rotation_x(-bottle.lean_rad as f32),
            })
        });
        let balloons = self.balloons.iter().zip(0_u32..).map(|(is_whole, number)| {
            // Neighbours are never of one colour.
            let color = (number + number / BALLOONS.0) % 5;
            is_whole
                .then(|| PierPart::upright(PierLook::Balloon(color as u8), pier_balloon_at(number)))
        });
        let lies = (0..most as usize).map(|index| {
            let at = self.lies.get(index)?;
            Some(PierPart::upright(look, *at))
        });
        let flying = self.flying.map(|flying| {
            let way = flying.velocity;
            let up_rad = if self.kind == PierGameKind::Balloons {
                way.y.atan2(way.x.hypot(way.z))
            } else {
                0.0
            };
            PierPart {
                look,
                at: flying.at,
                turned: Quat::from_rotation_x(up_rad as f32),
            }
        });
        bottles
            .chain(balloons)
            .chain(lies)
            .chain([flying])
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    /// Throws once at a place, with a power and no shaking of the hand.
    fn throws_at(stall: &mut Stall, at: DVec3, power: f64) -> Vec<PierEvent> {
        let rules = PierRules {
            hand_off_rad: 0.0,
            ..PierRules::default()
        };
        let mut rng = SeededRng::new(1);
        let mut events = Vec::new();
        stall.meter = Meter(Some(power * rules.rises_s));
        let hands = PierHands {
            looks_rad: stall.looks_to(at),
            presses: true,
            ..PierHands::default()
        };
        stall.step(&hands, &rules, &mut rng, DT, &mut events);
        while stall.flying.is_some() {
            stall.step(&PierHands::default(), &rules, &mut rng, DT, &mut events);
        }
        events
    }

    #[test]
    fn a_good_throw_at_the_lowest_row_has_all_six_down() {
        let mut stall = Stall::new(PierGameKind::Bottles);
        let at = stall.target(0) + DVec3::Y * 0.02;
        throws_at(&mut stall, at, BEST_POWER);
        let first = stall.hits;
        assert!(first >= 4, "{first}");
        while stall.left > 0 && !stall.has_cleared() {
            let at = stall.target(0);
            throws_at(&mut stall, at, BEST_POWER);
        }
        assert!(stall.has_cleared(), "{} down", stall.hits);
        assert!(stall.prize().is_some());
    }

    #[test]
    fn the_top_bottle_alone_comes_down_from_the_top() {
        let mut stall = Stall::new(PierGameKind::Bottles);
        let at = stall.bottles[5].at;
        throws_at(&mut stall, at, BEST_POWER);
        assert_eq!(stall.hits, 1);
    }

    #[test]
    fn a_ring_goes_over_the_neck_looked_at_with_the_right_power() {
        for (across, row) in [(3, 2), (0, 1), (6, 4)] {
            let mut stall = Stall::new(PierGameKind::Rings);
            let events = throws_at(&mut stall, neck_at(across, row), BEST_POWER);
            assert!(
                events.contains(&PierEvent::Rung),
                "{across} {row}: {events:?}"
            );
        }
        let mut stall = Stall::new(PierGameKind::Rings);
        let events = throws_at(&mut stall, neck_at(3, 2), 0.05);
        assert!(events.contains(&PierEvent::Missed), "{events:?}");
    }

    #[test]
    fn a_dart_bursts_the_balloon_looked_at_from_wherever_one_stands() {
        for (aside_m, number) in [(0.0, 9), (0.8, 0), (-0.8, 23)] {
            let mut stall = Stall::new(PierGameKind::Balloons);
            stall.aside_m = aside_m;
            throws_at(&mut stall, pier_balloon_at(number), BEST_POWER);
            assert!(!stall.balloons[number as usize], "{number}");
        }
    }
}
