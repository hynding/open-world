//! The games on a pier: stalls where things are thrown for prizes, the machines of an arcade,
//! and the counter where tickets are changed for prizes.
//!
//! Where they stand comes from the models of the landmarks ([`crate::GameSpot`]), and how each
//! goes is `ow_games::PierGame`, which knows only itself. This module has players and people of
//! the town play them, shows what moves, takes the money and hands out what is won.

use super::guessing::{self, Question};
use super::offered::{MACHINE_M, STALL_M, Sight};
use super::town::Panel;
use super::{PlayServer, Player};
use crate::pier_stands::{PartLook, SCREEN_M, look_of};
use crate::{GameSpot, GameStand, PlacedLandmark, PlayerInputs, ServerContext, spawn_replicated};
use ow_character::Mode;
use ow_destruction::Material;
use ow_entity::{Entity, World};
use ow_games::{
    BEST_POWER, PIER_EYE_M, PIER_STANDS_M, PierEvent, PierGame, PierGameKind, PierHands, PierPart,
    PierRegular, PierRules, PrizeSize, Screen, Winnings,
};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::Catalogue;
use ow_math::{DVec3, SeededRng, Transform, Vec3, wrap_angle};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, CloseUp, SCREEN_BYTES, StandIn};
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet};

/// How near a player a game is set up, and beyond which it is taken away, in metres.
/// How long after somebody guessed the answers of others at the booth still count as those to
/// what was asked before, in seconds.
const READS_ANEW_S: f64 = 1.5;
const SET_UP_WITHIN_M: f64 = 50.0;
const TAKEN_BEYOND_M: f64 = 65.0;
/// How near to where one plays somebody has to be to begin, in metres.
const REACH_M: f64 = 1.1;
/// How much wider a stall and the prize counter are reached to each side, in metres.
const WIDE_M: f64 = 1.0;
/// A player this near has whoever plays there make room, in metres, and how long that takes
/// them at most, in seconds.
const MAKES_ROOM_WITHIN_M: f64 = 2.4;
const MAKES_ROOM_S: f64 = 3.0;
/// Once nobody has been this near for so long, they play again, in metres and seconds.
const COMES_BACK_BEYOND_M: f64 = 4.0;
const COMES_BACK_S: f64 = 4.0;
/// Where one of the town who does not play stands and looks on, as the game is seen, in metres,
/// and how fast they step there, in metres per second.
const LOOKS_ON_M: DVec3 = DVec3::new(0.75, 0.0, 1.75);
const STEPS_M_S: f64 = 1.1;
/// How long the end of a game is looked at before another can begin, in seconds.
const RESTS_S: f64 = 1.5;
/// How long somebody of the town waits before they play again, in seconds.
const PLAYS_AGAIN_S: (f64, f64) = (2.0, 9.0);
/// How long somebody of the town is seen to throw, in seconds.
const THROWS_FOR_S: f64 = 0.4;
/// Where whoever minds a stall and the prize counter stands, as the game is seen, in metres.
const KEEPER_M: DVec3 = DVec3::new(1.02, 0.0, -0.8);
const PRIZES_KEEPER_M: DVec3 = DVec3::new(0.0, 0.0, -1.1);
/// How far off a booth somebody may look who means to play there, in radians.
const LOOKS_AT_BOOTH_RAD: f64 = 1.0;
/// A stand something is gone from this near does not work, in metres.
const BROKEN_WITHIN_M: f32 = 1.9;
/// How long what came of a game is told, in seconds.
const TOLD_FOR_S: f64 = 5.0;
/// How long it is told how a game is played, so that the words are out of the way then, in
/// seconds.
const TOLD_HOW_FOR_S: f64 = 6.0;
/// How many marks the power of a throw is shown with.
const POWER_MARKS: usize = 14;
/// How hard wood is knocked by a ball, in joules.
const KNOCK_J: f64 = 12.0;
/// Every how many ticks it is looked who is near.
const LOOKS_EVERY_TICKS: u64 = 20;
/// Mixed into the session's number for how the games go.
const PIER_SALT: u64 = 0x7069_6572;
/// The colours those who play wear.
const SHIRTS: [[f32; 4]; 6] = [
    [0.55, 0.1, 0.08, 1.0],
    [0.1, 0.25, 0.5, 1.0],
    [0.6, 0.55, 0.45, 1.0],
    [0.12, 0.35, 0.2, 1.0],
    [0.6, 0.4, 0.06, 1.0],
    [0.14, 0.13, 0.16, 1.0],
];
/// The colour whoever minds a stall wears.
const KEEPS_IN: [f32; 4] = [0.7, 0.08, 0.06, 1.0];

/// What tickets are called in the catalogue.
const TICKETS: &str = "prize-tickets";
/// The prizes of each size, by their names in the catalogue. The small ones are the toys in the
/// case of the claw, by their numbers.
const SMALL: [&str; 5] = [
    "plush-dolphin",
    "plush-octopus",
    "toy-bear",
    "toy-robot",
    "small-beach-ball",
];
const MIDDLING: [&str; 2] = ["large-bear", "large-octopus"];
const LARGE: [&str; 2] = ["giant-bear", "giant-dolphin"];

/// A player at a game.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct AtPier {
    /// Which stand, in the order of the world.
    stand: usize,
    /// Whether they pressed since the last tick, and the number they picked.
    presses: bool,
    picks: u8,
    /// Whether they held the jump control at the last tick.
    jumped: bool,
}

/// What is known of the games on piers, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PierWatch {
    /// The games that are set up, each with whether one of the town plays it now.
    pub games: Vec<(PierGameKind, bool)>,
    /// Where whoever plays each of them stands, in the same order.
    pub places: Vec<Geodetic>,
    /// Where one stands to guess at each booth of a festival that is set up.
    pub guesses: Vec<Geodetic>,
    /// How many players play.
    pub playing: usize,
    /// How many games players have played to the end, and how many others have.
    pub finished: u32,
    /// How many games others have.
    pub finished_by_others: u32,
    /// How many prizes players have won or been given, and how many tickets they have won.
    pub prizes: u32,
    /// How many tickets players have won.
    pub tickets: u32,
    /// How the game of the first player who plays stands: its points, and how much is left.
    pub score: (u32, u32),
}

/// A stand of a landmark, in the world.
struct Place {
    /// Which landmark it is of; `None` for a booth on a street.
    landmark: Option<usize>,
    /// Whether it has been taken down.
    is_gone: bool,
    spot: GameSpot,
    /// The frame the game is seen in: its zero in Earth-centred metres, and how it is turned.
    seen: Transform,
    /// The compass direction whoever plays looks, in radians.
    faces_rad: f64,
}

impl Place {
    fn at(&self, seen: DVec3) -> DVec3 {
        self.seen.translation + self.seen.rotation.rotate(seen.as_vec3()).as_dvec3()
    }

    fn game(&self) -> Option<PierGameKind> {
        match self.spot.stand {
            GameStand::Game(kind) => Some(kind),
            GameStand::Prizes | GameStand::Guess(_) => None,
        }
    }

    /// Where whoever plays stands, so far aside.
    fn player_at(&self, aside_m: f64) -> DVec3 {
        self.at(DVec3::new(aside_m, 0.0, PIER_STANDS_M))
    }

    /// Whether somebody stands where one plays.
    fn is_reached(&self, here: DVec3) -> bool {
        let to = here - self.seen.translation;
        let along = |way: Vec3| to.dot(self.seen.rotation.rotate(way).as_dvec3());
        let (x, y, z) = (along(Vec3::X), along(Vec3::Y), along(Vec3::Z));
        let wide_m = match self.game() {
            Some(kind) if !kind.is_stall() => 0.0,
            _ => WIDE_M,
        };
        let aside_m = (x.abs() - wide_m).max(0.0);
        y.abs() < 1.2 && z > 0.0 && aside_m.hypot(z - PIER_STANDS_M) < REACH_M
    }
}

/// One of the town who plays at a stand, or looks on while a player does.
struct Regular {
    entity: Entity,
    color: [f32; 4],
    plays: PierRegular,
    /// Where they are, as the game is seen, in metres.
    at: DVec3,
    is_playing: bool,
    /// How long until they go on: until they begin another game, or leave this one to a player.
    waits_s: f64,
    /// How long nobody has been near.
    alone_s: f64,
    throws_s: f64,
}

/// A stand that is set up.
struct SetUp {
    game: Option<PierGame>,
    /// How many games were begun, and the most points of one.
    games: u64,
    best: u32,
    /// How long the end of the last game is still looked at, in seconds.
    rests_s: f64,
    /// How long a player has played this game, in seconds.
    played_s: f64,
    /// Whether what is won in this game was handed out.
    given: bool,
    parts: Vec<Shown>,
    screen: Option<(Entity, Option<Screen>)>,
    /// What is asked there, and what lies there to guess from.
    question: Option<(Question, Vec<Entity>)>,
    /// Who guessed last, and when, in seconds of play.
    guessed: Option<(PeerId, f64)>,
    keeper: Option<Entity>,
    regular: Option<Regular>,
}

/// Something that moves in a game, and how it was last shown.
struct Shown {
    entity: Entity,
    was: Option<PierPart>,
}

/// The games of the world, and those set up near players.
pub(super) struct Pier {
    pub(super) rules: PierRules,
    places: Vec<Place>,
    out: BTreeMap<usize, SetUp>,
    watch: PierWatch,
}

impl Pier {
    pub(super) fn new(rules: PierRules, landmarks: &[PlacedLandmark]) -> Self {
        let mut places = Vec::new();
        for (landmark, placed) in landmarks.iter().enumerate() {
            for spot in &placed.model.games {
                let seen = placed.place(spot.at, spot.rotation());
                let frame = LocalFrame::at(Geodetic::from_ecef(seen.translation));
                let ahead = frame.direction_to_local(seen.rotation.rotate(-Vec3::Z).as_dvec3());
                places.push(Place {
                    landmark: Some(landmark),
                    is_gone: false,
                    spot: *spot,
                    seen,
                    faces_rad: ahead.x.atan2(-ahead.z),
                });
            }
        }
        Self {
            rules,
            places,
            out: BTreeMap::new(),
            watch: PierWatch::default(),
        }
    }

    /// What a go costs, in cents.
    fn price_cents(&self, kind: PierGameKind) -> i64 {
        let dollars = if kind.is_stall() {
            self.rules.stall_price
        } else {
            self.rules.machine_price
        };
        (dollars * 100.0).round() as i64
    }

    /// Whether there are games at all.
    pub(super) fn has_games(&self) -> bool {
        self.rules.enabled >= 0.5
    }

    /// Whether a stand is open at an hour of the day. A booth on a street is for as long as it
    /// stands there.
    fn is_open(&self, place: &Place, hour: f64) -> bool {
        let hours = self.rules.from_hour..self.rules.until_hour;
        self.has_games() && (place.landmark.is_none() || hours.contains(&hour))
    }

    /// Adds a booth on a street, seen from `seen` by whoever plays there, who looks along a
    /// compass direction. Returns which place it has.
    pub(super) fn put_up(&mut self, spot: GameSpot, seen: Transform, faces_rad: f64) -> usize {
        let place = Place {
            landmark: None,
            is_gone: false,
            spot,
            seen,
            faces_rad,
        };
        // Those who play know a place by its number, so that none moves up.
        let free = (self.places.iter().enumerate())
            .position(|(index, place)| place.is_gone && !self.out.contains_key(&index));
        match free.and_then(|index| Some((index, self.places.get_mut(index)?))) {
            Some((index, old)) => {
                *old = place;
                index
            }
            None => {
                self.places.push(place);
                self.places.len() - 1
            }
        }
    }

    /// Takes a booth on a street away.
    pub(super) fn take_down(&mut self, index: usize, world: &mut World) {
        if let Some(place) = self.places.get_mut(index) {
            place.is_gone = true;
        }
        if let Some(set_up) = self.out.remove(&index) {
            set_up.vanish(world);
        }
    }

    /// What prizes of a size cost, in tickets.
    fn tickets_for(&self, size: PrizeSize) -> u32 {
        let tickets = match size {
            PrizeSize::Small => self.rules.small_tickets,
            PrizeSize::Middling => self.rules.middling_tickets,
            PrizeSize::Large => self.rules.large_tickets,
        };
        tickets.round().max(1.0) as u32
    }
}

/// The prizes of a size.
fn prizes_of(size: PrizeSize) -> &'static [&'static str] {
    match size {
        PrizeSize::Small => &SMALL,
        PrizeSize::Middling => &MIDDLING,
        PrizeSize::Large => &LARGE,
    }
}

/// Every prize the counter gives, with its size: the lines to choose from.
fn on_the_shelves() -> impl Iterator<Item = (&'static str, PrizeSize)> {
    [PrizeSize::Small, PrizeSize::Middling, PrizeSize::Large]
        .into_iter()
        .flat_map(|size| prizes_of(size).iter().map(move |prize| (*prize, size)))
}

impl SetUp {
    fn vanish(self, world: &mut World) {
        let parts = self.parts.into_iter().map(|part| part.entity);
        let screen = self.screen.map(|(entity, _)| entity);
        let regular = self.regular.map(|one| one.entity);
        let shown = self.question.into_iter().flat_map(|(_, shown)| shown);
        let parts = parts.chain(shown);
        for entity in parts.chain(screen).chain(self.keeper).chain(regular) {
            world.despawn(entity);
        }
    }

    /// Shows what moves where it is now, and what is on the screen.
    fn show(&mut self, place: &Place, is_powered: bool, world: &mut World) {
        let Some(game) = &self.game else {
            return;
        };
        for (shown, part) in self.parts.iter_mut().zip(game.parts()) {
            if shown.was == part {
                continue;
            }
            if shown.was.map(|was| was.look) != part.map(|part| part.look) {
                let look = part.map_or(Appearance::Hidden, |part| appearance(look_of(part.look)));
                let _ = world.insert(shown.entity, look);
            }
            if let Some(part) = part {
                let _ = world.insert(shown.entity, where_shown(place, &part));
            }
            shown.was = part;
        }
        if let Some((entity, was)) = &mut self.screen {
            let now = game.screen().filter(|_| is_powered);
            if *was != now {
                let _ = world.insert(*entity, screen_look(now.as_ref()));
                *was = now;
            }
        }
    }
}

fn appearance(look: PartLook) -> Appearance {
    Appearance::Primitive {
        shape: look.shape,
        size: look.size,
        color: look.color,
    }
}

fn where_shown(place: &Place, part: &PierPart) -> Transform {
    let look = look_of(part.look);
    let turned = part.turned * look.turned;
    let middle = part.at + turned.rotate(look.to_middle).as_dvec3();
    Transform::from_translation(place.at(middle)).with_rotation(place.seen.rotation * turned)
}

/// How a screen looks, or a dark one.
fn screen_look(screen: Option<&Screen>) -> Appearance {
    let mut cells = [0; SCREEN_BYTES];
    if let Some(Screen(tints)) = screen {
        for (byte, pair) in cells.iter_mut().zip(tints.as_chunks::<2>().0) {
            *byte = pair[0] as u8 | (pair[1] as u8) << 4;
        }
    }
    Appearance::Screen {
        size: SCREEN_M,
        cells,
    }
}

/// An amount of money in words.
fn dollars(cents: i64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

/// What there is left of in a game, and what has been done in it, for whoever plays it.
fn words_of(kind: PierGameKind) -> (&'static str, &'static str) {
    match kind {
        PierGameKind::Bottles => ("Balls left", "Bottles down"),
        PierGameKind::Rings => ("Rings left", "Rings on bottles"),
        PierGameKind::Balloons => ("Darts left", "Balloons burst"),
        PierGameKind::Roller => ("Balls left", "Points"),
        PierGameKind::Claw | PierGameKind::Gophers => ("Time left", "Points"),
        PierGameKind::Bricks => ("Lives left", "Points"),
        PierGameKind::Worm => ("Lives left", "Points"),
    }
}

/// So many tickets, in words.
fn tickets_text(tickets: u32) -> String {
    match tickets {
        1 => "1 ticket".to_owned(),
        _ => format!("{tickets} tickets"),
    }
}

/// How the game stands and what to do in it, for whoever plays it.
fn playing_words(game: &PierGame, played_s: f64) -> String {
    let kind = game.kind();
    let standing = game.standing();
    let (left, done) = words_of(kind);
    if let Some(power) = standing.power {
        let on = (power * POWER_MARKS as f64).round() as usize;
        // A throw is best let go at a mark. Which cup a ball is to reach is up to the player.
        let mark = kind
            .is_stall()
            .then(|| (BEST_POWER * POWER_MARKS as f64).round() as usize);
        let marks: String = (0..=POWER_MARKS)
            .map(|place| match (Some(place) == mark, place < on) {
                (true, _) => '|',
                (false, true) => '#',
                (false, false) => '-',
            })
            .collect();
        return if kind.is_stall() {
            format!("[{marks}]. Press Q to let go at the line")
        } else {
            format!("[{marks}]. Press Q to let go: more power reaches farther")
        };
    }
    let left = match standing.left_s {
        Some(left_s) => format!("{left}: {:.0} s", left_s.ceil()),
        None => format!("{left}: {}", standing.left),
    };
    let so_far = match kind {
        // It does the rest by itself.
        PierGameKind::Claw if standing.waits => return "The claw is on its way".to_owned(),
        PierGameKind::Claw => left,
        PierGameKind::Worm => format!("{done}: {}", standing.score),
        _ => format!("{left}. {done}: {}", standing.score),
    };
    // A thrower has all the time in the world, and may have looked about since the last throw.
    let is_known = !kind.is_stall() && kind != PierGameKind::Roller && played_s > TOLD_HOW_FOR_S;
    if standing.waits || is_known {
        return so_far;
    }
    let how = match kind {
        PierGameKind::Bottles | PierGameKind::Rings | PierGameKind::Balloons => "Press Q to throw",
        PierGameKind::Roller => "Walk left or right to move the ball. Press Q to roll it",
        PierGameKind::Claw => "Walk to steer the claw. Press Q to let it down",
        PierGameKind::Gophers => "Walk to choose a hole. Press Q to strike, or 1 to 9 for a hole",
        PierGameKind::Bricks => "Walk left or right to move the bat",
        PierGameKind::Worm => "Walk to turn the worm. It must not meet a wall or itself",
    };
    format!("{so_far}. {how}")
}

/// Where the eyes of whoever plays are, and what they look at first, as the game is seen, in
/// metres.
fn eyes_and_aim(kind: PierGameKind) -> (DVec3, DVec3) {
    let (up, before) = PIER_EYE_M;
    match kind {
        PierGameKind::Bottles => (DVec3::new(0.0, up, before), DVec3::new(0.0, 1.35, -2.7)),
        PierGameKind::Rings => (DVec3::new(0.0, up, before), DVec3::new(0.0, 1.02, -1.85)),
        PierGameKind::Balloons => (DVec3::new(0.0, up, before), DVec3::new(0.0, 1.6, -2.75)),
        PierGameKind::Roller => (DVec3::new(0.0, 1.8, 0.35), DVec3::new(0.0, 1.5, -2.4)),
        PierGameKind::Claw => (DVec3::new(0.0, 1.6, 0.65), DVec3::new(0.0, 1.22, -0.3)),
        PierGameKind::Gophers => (DVec3::new(0.0, 1.8, 0.45), DVec3::new(0.0, 0.9, -0.5)),
        PierGameKind::Bricks | PierGameKind::Worm => {
            (DVec3::new(0.0, 1.5, 0.34), DVec3::new(0.0, 1.2, -0.39))
        }
    }
}

impl PlayServer {
    /// The stand a player could do something at, and whether another player is at it.
    fn stand_near(&self, player: &Player) -> Option<(usize, bool)> {
        if !Self::has_hands_free(player) || player.character.mode != Mode::OnFoot {
            return None;
        }
        let here = player.place.to_ecef();
        let (index, _) = self
            .pier
            .out
            .keys()
            .filter_map(|index| Some((*index, self.pier.places.get(*index)?)))
            .filter(|(_, place)| place.is_reached(here))
            .map(|(index, place)| (index, place.player_at(0.0).distance(here)))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        Some((index, self.player_at_stand(index).is_some()))
    }

    /// Whether a player looks at a booth on a street from where one plays. There are always
    /// others about then, who do not come first.
    pub(super) fn is_at_booth(&self, player: &Player) -> bool {
        let stand = self.stand_near(player);
        let place = stand.and_then(|(index, _)| self.pier.places.get(index));
        place.is_some_and(|place| {
            let off_rad = wrap_angle(player.character.facing_rad - place.faces_rad);
            place.landmark.is_none() && off_rad.abs() < LOOKS_AT_BOOTH_RAD
        })
    }

    fn player_at_stand(&self, index: usize) -> Option<PeerId> {
        self.players
            .iter()
            .find(|(_, player)| player.at_pier.is_some_and(|at| at.stand == index))
            .map(|(peer, _)| *peer)
    }

    /// Whether something of a stand is gone.
    fn is_stand_broken(&self, index: usize) -> bool {
        self.pier.places.get(index).is_some_and(|place| {
            let middle = place.spot.place(Vec3::new(0.0, 1.0, -0.9));
            (place.landmark).is_some_and(|landmark| {
                self.landmarks
                    .has_lost_near(landmark, middle, BROKEN_WITHIN_M)
            })
        })
    }

    /// Whether a player at a game watches its marks to let go at the right moment.
    pub(super) fn times_a_throw(&self, player: &Player) -> bool {
        let set_up = player.at_pier.and_then(|at| self.pier.out.get(&at.stand));
        set_up
            .and_then(|set_up| set_up.game.as_ref())
            .is_some_and(|game| !game.is_over() && game.standing().power.is_some())
    }

    /// What is told to a player at a game, or before one.
    pub(super) fn pier_prompt(&self, player: &Player, hour: f64) -> Option<String> {
        if let Some(at) = player.at_pier {
            let set_up = self.pier.out.get(&at.stand)?;
            let game = set_up.game.as_ref()?;
            if !game.is_over() {
                return Some(playing_words(game, set_up.played_s));
            }
            let price = dollars(self.pier.price_cents(game.kind()));
            let again = format!("Press Q to play again for {price}. Press E to leave");
            return Some(if set_up.best > 0 && !game.kind().is_stall() {
                let points = game.standing().score;
                format!("Points: {points}. The best here: {}. {again}", set_up.best)
            } else {
                again
            });
        }
        let (index, is_taken) = self.stand_near(player)?;
        if self.is_stand_broken(index) {
            return None;
        }
        let place = self.pier.places.get(index)?;
        let opens = self.pier.rules.from_hour;
        let is_open = self.pier.is_open(place, hour);
        if matches!(place.spot.stand, GameStand::Guess(_)) {
            return Some("Press E to guess for a prize".to_owned());
        }
        let Some(kind) = place.game() else {
            return Some(if is_open {
                "Press E to change tickets for prizes".to_owned()
            } else {
                format!("The prize counter opens at {opens:.0} o'clock")
            });
        };
        let name = kind.name();
        let price = self.pier.price_cents(kind);
        let set_up = self.pier.out.get(&index)?;
        let is_busy = is_taken || set_up.regular.as_ref().is_some_and(|one| one.is_playing);
        Some(if !is_open {
            format!("{name}. It opens at {opens:.0} o'clock")
        } else if !kind.is_stall() && !self.has_power_at(player.place) {
            format!("{name}. It has no power")
        } else if is_busy {
            format!("{name}. Somebody plays: wait for your turn")
        } else if player.inventory.money_cents < price {
            format!("{name}. A game costs {}", dollars(price))
        } else {
            format!("{name}. Press E to play for {}", dollars(price))
        })
    }

    /// The stand or the machine those words are about.
    pub(super) fn pier_sight(&self, player: &Player) -> Option<Sight> {
        let (index, _) = self.stand_near(player)?;
        let place = self.pier.places.get(index)?;
        let size_m = match place.game() {
            Some(kind) if !kind.is_stall() => MACHINE_M,
            _ => STALL_M,
        };
        let middle = place.at(DVec3::new(0.0, 0.0, -size_m.2 * 0.5));
        Some(Sight::spot(
            Geodetic::from_ecef(middle),
            place.faces_rad,
            size_m,
        ))
    }

    /// The use control at a stand, or while playing. Returns whether the press was used up.
    pub(super) fn use_pier(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if player.at_pier.is_some() {
            if let Some(player) = self.players.get_mut(&peer) {
                player.at_pier = None;
            }
            return true;
        }
        let Some((index, is_taken)) = self.stand_near(player) else {
            return false;
        };
        let hour = self.hour(context.clock.simulated_seconds());
        if self.is_stand_broken(index) {
            return false;
        }
        let Some(place) = self.pier.places.get(index) else {
            return false;
        };
        let is_open = self.pier.is_open(place, hour);
        let Some(kind) = place.game() else {
            let (counter, said) = (index, String::new());
            let panel = match place.spot.stand {
                GameStand::Guess(_) => Panel::Guess { counter, said },
                _ => Panel::Prizes { counter, said },
            };
            if let Some(player) = self.players.get_mut(&peer).filter(|_| is_open) {
                player.panel = panel;
            }
            return true;
        };
        let is_busy = is_taken
            || (self.pier.out.get(&index))
                .and_then(|set_up| set_up.regular.as_ref())
                .is_some_and(|one| one.is_playing);
        if !is_open || is_busy || (!kind.is_stall() && !self.has_power_at(player.place)) {
            return true;
        }
        if self.pays_for_game(peer, index, kind, context)
            && let Some(player) = self.players.get_mut(&peer)
        {
            player.at_pier = Some(AtPier {
                stand: index,
                ..AtPier::default()
            });
            player.fighter.bout.call_off();
        }
        true
    }

    /// Has a player pay for a go and begins it. Returns whether they could.
    fn pays_for_game(
        &mut self,
        peer: PeerId,
        index: usize,
        kind: PierGameKind,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let price = self.pier.price_cents(kind);
        let paid = self
            .players
            .get_mut(&peer)
            .is_some_and(|player| price <= 0 || player.inventory.pay(price).is_ok());
        if !paid {
            return false;
        }
        if let Some(set_up) = self.pier.out.get_mut(&index) {
            set_up.begin();
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player plays {} for {}", kind.name(), dollars(price)),
        );
        true
    }

    /// The throw and strike controls while playing. Returns whether the press was used up.
    pub(super) fn press_at_pier(&mut self, peer: PeerId) -> bool {
        let at = self
            .players
            .get_mut(&peer)
            .and_then(|player| player.at_pier.as_mut());
        if let Some(at) = at {
            at.presses = true;
            return true;
        }
        false
    }

    /// A number pressed while playing. Returns whether it was used up.
    pub(super) fn pick_at_pier(&mut self, peer: PeerId, number: u8) -> bool {
        let at = self
            .players
            .get_mut(&peer)
            .and_then(|player| player.at_pier.as_mut());
        if let Some(at) = at {
            at.picks = number;
            return true;
        }
        false
    }

    /// The view a player has of the game they play.
    pub(super) fn close_up(&self, player: &Player) -> Option<CloseUp> {
        let place = self.pier.places.get(player.at_pier?.stand)?;
        let kind = place.game()?;
        let game = self.pier.out.get(&player.at_pier?.stand)?.game.as_ref()?;
        let (eyes, aim) = eyes_and_aim(kind);
        let to = aim - eyes;
        let eyes = eyes + DVec3::X * game.stands_aside_m();
        Some(CloseUp {
            to_eye_m: (place.at(eyes) - player.place.to_ecef()).as_vec3(),
            heading_rad: place.faces_rad as f32,
            pitch_rad: to.y.atan2(-to.z) as f32,
            aims: kind.is_stall(),
        })
    }

    /// Whether a player still stands at the prize counter whose panel they have open.
    pub(super) fn is_at_prizes(&self, player: &Player, counter: usize) -> bool {
        self.pier
            .places
            .get(counter)
            .is_some_and(|place| !place.is_gone && place.is_reached(player.place.to_ecef()))
    }

    /// The lines of a guessing booth: what came of the last guess, what is asked and the answers
    /// to choose from.
    pub(super) fn guess_lines(&self, counter: usize, said: &str) -> Vec<String> {
        let set_up = self.pier.out.get(&counter);
        let Some((question, _)) = set_up.and_then(|set_up| set_up.question.as_ref()) else {
            return Vec::new();
        };
        let mut lines = vec![if said.is_empty() {
            format!("One try costs {}", dollars(self.guess_cents()))
        } else {
            said.to_owned()
        }];
        lines.push(question.asks.clone());
        let answers = question.answers.iter().enumerate();
        lines.extend(answers.map(|(number, answer)| format!("{} {answer}", number + 1)));
        lines.push("0 Close".to_owned());
        lines
    }

    fn guess_cents(&self) -> i64 {
        (self.town.festival.guess_price.max(0.0) * 100.0).round() as i64
    }

    /// Has a player guess the answer on a line. Whoever is right is given a small prize, and
    /// something else is asked next.
    pub(super) fn guess(
        &mut self,
        peer: PeerId,
        counter: usize,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let price = self.guess_cents();
        let Some(place) = self.pier.places.get(counter) else {
            return;
        };
        let at = place.at(DVec3::new(0.0, 1.2, -0.8));
        let (set_up, player) = (self.pier.out.get_mut(&counter), self.players.get_mut(&peer));
        let (Some(set_up), Some(player)) = (set_up, player) else {
            return;
        };
        let Some((question, _)) = &set_up.question else {
            return;
        };
        let Some(answer) = question.answers.get(line) else {
            return;
        };
        // Whoever chose just as somebody else did chose an answer to what is asked no more.
        let now_s = context.clock.simulated_seconds();
        let others = (set_up.guessed)
            .is_some_and(|(by, at_s)| by != peer && (0.0..READS_ANEW_S).contains(&(now_s - at_s)));
        if others {
            let said = "Somebody else was quicker. Here is the next one".to_owned();
            player.panel = Panel::Guess { counter, said };
            return;
        }
        if price > 0 && player.inventory.pay(price).is_err() {
            let said = "You cannot pay for that".to_owned();
            player.panel = Panel::Guess { counter, said };
            return;
        }
        let is_right = line == question.right;
        let said = if is_right {
            let prize = SMALL[set_up.games as usize % SMALL.len()];
            let name = name_of(&self.town.catalogue, prize);
            self.noise.make(NoiseKind::PrizeBell, at, 0.0);
            if player.inventory.add(prize, 1, &self.town.catalogue).is_ok() {
                self.pier.watch.prizes += 1;
                format!("That is right! {name}: yours")
            } else {
                format!("That is right! {name}: too much to carry")
            }
        } else {
            self.noise.make(NoiseKind::GameLost, at, 0.0);
            let right = question.answers.get(question.right);
            format!("No, it was this: {}", right.unwrap_or(answer))
        };
        player.panel = Panel::Guess { counter, said };
        self.pier.watch.finished += 1;
        set_up.games += 1;
        set_up.guessed = Some((peer, now_s));
        let words = if is_right { "right" } else { "wrong" };
        let line = format!("a player guessed {words} at a festival");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        set_up.ask(place, &self.town.catalogue, context.world);
    }

    /// The lines of the prize counter.
    pub(super) fn prize_lines(&self, player: &Player, said: &str) -> Vec<String> {
        let tickets = player.inventory.count(TICKETS);
        let mut lines = vec![if said.is_empty() {
            format!("Prizes. You have {}", tickets_text(tickets))
        } else {
            format!("{said}. You have {}", tickets_text(tickets))
        }];
        for (number, (prize, size)) in on_the_shelves().enumerate() {
            let name = name_of(&self.town.catalogue, prize);
            let price = self.pier.tickets_for(size);
            lines.push(format!("{} {name}: {price} tickets", number + 1));
        }
        lines.push("0 Close".to_owned());
        lines
    }

    /// Changes tickets for the prize on a line of the counter.
    pub(super) fn choose_prize(
        &mut self,
        peer: PeerId,
        counter: usize,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let Some((prize, size)) = on_the_shelves().nth(line) else {
            return;
        };
        let price = self.pier.tickets_for(size);
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let name = name_of(&self.town.catalogue, prize);
        let said = if player.inventory.count(TICKETS) < price {
            format!("{name}: you need {price} tickets")
        } else if player
            .inventory
            .add(prize, 1, &self.town.catalogue)
            .is_err()
        {
            format!("{name}: too much to carry")
        } else {
            let _ = player.inventory.remove(TICKETS, price);
            self.pier.watch.prizes += 1;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("a player changed {price} tickets for: {name}"),
            );
            format!("{name}: yours")
        };
        player.panel = Panel::Prizes { counter, said };
    }

    /// Hands a player what they won, and says so.
    fn hand_out(
        &mut self,
        peer: PeerId,
        place: DVec3,
        winnings: Winnings,
        pick: u64,
        seconds: f64,
    ) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let small = winnings.toy.map(|toy| (usize::from(toy), PrizeSize::Small));
        let from_shelf = winnings.prize.map(|size| (pick as usize, size));
        let said = if let Some((number, size)) = small.or(from_shelf) {
            let of = prizes_of(size);
            let prize = of[number % of.len()];
            let name = name_of(&self.town.catalogue, prize);
            self.noise.make(NoiseKind::PrizeBell, place, 0.0);
            if size == PrizeSize::Large {
                self.noise.make(NoiseKind::Cheer, place, 0.0);
            }
            if player.inventory.add(prize, 1, &self.town.catalogue).is_ok() {
                self.pier.watch.prizes += 1;
                format!("You won. {name}: yours")
            } else {
                format!("You won. {name}: too much to carry")
            }
        } else if winnings.tickets > 0 {
            let tickets = winnings.tickets;
            self.noise.make(NoiseKind::PrizeBell, place, 0.0);
            self.pier.watch.tickets += tickets;
            let _ = player.inventory.add(TICKETS, tickets, &self.town.catalogue);
            let won = tickets_text(tickets);
            format!("You won {won}. The prize counter takes them")
        } else {
            // Said no longer than they have to wait, so that they see how to play again.
            player.said = Some(("Nothing won this time".to_owned(), seconds + RESTS_S));
            return;
        };
        player.said = Some((said, seconds + TOLD_FOR_S));
    }

    /// One tick of the games and of everybody at them.
    pub(super) fn step_pier(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        if self.pier.places.is_empty() {
            return;
        }
        if context.clock.tick().0.is_multiple_of(LOOKS_EVERY_TICKS) {
            self.set_games_up(context);
        }
        let seconds = context.clock.simulated_seconds();
        let hour = self.hour(seconds);
        let grid = self.grid();
        let mut hands: BTreeMap<usize, (PeerId, PierHands)> = BTreeMap::new();
        let mut off = Vec::new();
        for (peer, player) in &mut self.players {
            let Some(at) = &mut player.at_pier else {
                continue;
            };
            let input = inputs.of(*peer).copied().unwrap_or_default();
            let (place, set_up) = (self.pier.places.get(at.stand), self.pier.out.get(&at.stand));
            let (Some(place), Some(set_up)) = (place, set_up) else {
                off.push(*peer);
                continue;
            };
            let is_dead =
                place.game().is_none_or(|kind| !kind.is_stall()) && !grid.is_on_at(player.place);
            if is_dead || player.composure.is_down() || !player.character.is_alive() {
                off.push(*peer);
                continue;
            }
            let jumps = input.jump && !at.jumped;
            at.jumped = input.jump;
            let aside = wrap_angle(f64::from(input.heading_rad) - place.faces_rad);
            let played = PierHands {
                right: f64::from(input.right),
                ahead: f64::from(input.forward),
                looks_rad: (aside, f64::from(input.pitch_rad)),
                presses: std::mem::take(&mut at.presses) || jumps,
                picks: std::mem::take(&mut at.picks),
            };
            hands.insert(at.stand, (*peer, played));
            let aside_m = set_up.game.as_ref().map_or(0.0, PierGame::stands_aside_m);
            player.place = Geodetic::from_ecef(place.player_at(aside_m));
            player.character.facing_rad = place.faces_rad;
            player.character.velocity = DVec3::ZERO;
            player.speed_m_s = 0.0;
            player.climb_m_s = 0.0;
            player.above_m = 0.0;
        }
        for peer in off {
            if let Some(player) = self.players.get_mut(&peer) {
                player.at_pier = None;
            }
        }
        let nearest = self.watchers();
        let person_m = self.person_size();
        self.pier.watch.score = (0, 0);
        let open: BTreeSet<usize> = (self.pier.out.keys().copied())
            .filter(|index| {
                let place = self.pier.places.get(*index);
                place.is_some_and(|place| self.pier.is_open(place, hour))
            })
            .collect();
        let mut ended: Vec<(PeerId, DVec3, Winnings, u64)> = Vec::new();
        let mut again: Vec<(PeerId, usize, PierGameKind)> = Vec::new();
        for (index, set_up) in &mut self.pier.out {
            let Some(place) = self.pier.places.get(*index) else {
                continue;
            };
            let at = place.at(DVec3::new(0.0, 1.2, -0.8));
            let front = place.player_at(0.0);
            let away_m = nearest
                .iter()
                .map(|watcher| watcher.distance(front))
                .fold(f64::MAX, f64::min);
            let Some(game) = &mut set_up.game else {
                continue;
            };
            let kind = game.kind();
            let is_powered = grid.is_on_at(Geodetic::from_ecef(place.at(DVec3::ZERO)));
            let works = open.contains(index) && (is_powered || kind.is_stall());
            let by_player = hands.get(index).copied();
            let mut played = by_player.map(|(_, played)| played);
            if let Some(regular) = &mut set_up.regular {
                let wants_in = by_player.is_some() || away_m < MAKES_ROOM_WITHIN_M;
                let plays = regular.step(game, (wants_in, away_m > COMES_BACK_BEYOND_M, works), dt);
                let goes = regular.show(place, person_m, context.world);
                if goes && by_player.is_none() {
                    match plays {
                        Turn::Begins => {
                            game.again();
                            set_up.games += 1;
                            set_up.given = false;
                        }
                        Turn::Plays(hands) => played = Some(hands),
                        Turn::LooksOn => {}
                    }
                }
            }
            if let Some((peer, hands)) = by_player {
                set_up.played_s += dt;
                self.pier.watch.score = (game.standing().score, game.standing().left);
                if game.is_over() {
                    set_up.rests_s -= dt;
                    if hands.presses && set_up.rests_s <= 0.0 {
                        again.push((peer, *index, kind));
                    }
                }
            }
            if let Some(hands) = played.filter(|_| works || by_player.is_some()) {
                for event in game.step(&hands, dt) {
                    let Some((noise, energy_j)) = heard_as(kind, event) else {
                        continue;
                    };
                    self.noise.make(noise, at, energy_j);
                }
                if hands.presses
                    && let Some(regular) = &mut set_up.regular
                    && by_player.is_none()
                {
                    regular.throws_s = THROWS_FOR_S;
                }
            }
            // A machine somebody has left goes on until the game is lost.
            if played.is_none() && works && !kind.is_stall() && set_up.games > 0 && !game.is_over()
            {
                game.step(&PierHands::default(), dt);
            }
            if game.is_over() && !set_up.given {
                set_up.given = true;
                set_up.rests_s = RESTS_S;
                set_up.best = set_up.best.max(game.standing().score);
                match by_player {
                    Some((peer, _)) => {
                        self.pier.watch.finished += 1;
                        let pick = set_up.games.wrapping_mul(7).wrapping_add(*index as u64);
                        ended.push((peer, at, game.winnings(), pick));
                    }
                    None if played.is_some() => self.pier.watch.finished_by_others += 1,
                    None => {}
                }
            }
            let is_powered = grid.is_on_at(Geodetic::from_ecef(place.at(DVec3::ZERO)));
            set_up.show(place, is_powered, context.world);
        }
        for (peer, at, winnings, pick) in ended {
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "a player finished a game: {} tickets, prize {:?}, toy {:?}",
                    winnings.tickets, winnings.prize, winnings.toy
                ),
            );
            self.hand_out(peer, at, winnings, pick, seconds);
        }
        for (peer, index, kind) in again {
            if open.contains(&index) {
                self.pays_for_game(peer, index, kind, context);
            }
        }
        let watch = &mut self.pier.watch;
        watch.playing = hands.len();
        watch.games.clear();
        watch.places.clear();
        let guessed = (self.pier.out.keys())
            .filter_map(|index| self.pier.places.get(*index))
            .filter(|place| matches!(place.spot.stand, GameStand::Guess(_)))
            .map(|place| Geodetic::from_ecef(place.player_at(0.0)));
        watch.guesses = guessed.collect();
        for (index, set_up) in &self.pier.out {
            let Some((place, kind)) =
                (self.pier.places.get(*index)).and_then(|place| Some((place, place.game()?)))
            else {
                continue;
            };
            let has_other = set_up.regular.as_ref().is_some_and(|one| one.is_playing);
            watch.games.push((kind, has_other));
            watch.places.push(Geodetic::from_ecef(place.player_at(0.0)));
        }
        context.world.insert_resource(watch.clone());
    }

    /// Sets up the games near players, and takes the others away.
    fn set_games_up(&mut self, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        let hour = self.hour(context.clock.simulated_seconds());
        let away_m = |place: &Place| {
            let at = place.seen.translation;
            watchers
                .iter()
                .map(|watcher| watcher.distance(at))
                .fold(f64::MAX, f64::min)
        };
        let person_m = self.person_size();
        let pier = &mut self.pier;
        let far: Vec<usize> = pier
            .out
            .keys()
            .copied()
            .filter(|index| {
                pier.places
                    .get(*index)
                    .is_none_or(|place| away_m(place) > TAKEN_BEYOND_M)
            })
            .collect();
        for index in far {
            if let Some(set_up) = pier.out.remove(&index) {
                set_up.vanish(context.world);
            }
        }
        let seed = self.config.weather_seed ^ PIER_SALT;
        for (index, place) in pier.places.iter().enumerate() {
            if !pier.has_games()
                || place.is_gone
                || pier.out.contains_key(&index)
                || away_m(place) > SET_UP_WITHIN_M
                || Self::is_ceded(&self.ceded, place.seen.translation)
            {
                continue;
            }
            let is_open = pier.is_open(place, hour);
            let mut rng = SeededRng::new(seed)
                .fork(index as u64)
                .fork(context.clock.tick().0);
            let mut spawn =
                |at: Transform, look: Appearance| spawn_replicated(context.world, at, look).0;
            let game = place
                .game()
                .map(|kind| PierGame::new(kind, pier.rules, rng.next_u64()));
            let parts = game.iter().flat_map(PierGame::parts);
            let parts = parts
                .map(|part| Shown {
                    entity: match &part {
                        Some(part) => {
                            spawn(where_shown(place, part), appearance(look_of(part.look)))
                        }
                        None => spawn(place.seen, Appearance::Hidden),
                    },
                    was: part,
                })
                .collect();
            let screen = place.spot.screen().map(|(at, turned)| {
                let on = place.spot.rotation().inverse();
                let seen = on.rotate(at - place.spot.at).as_dvec3();
                let at = Transform::from_translation(place.at(seen))
                    .with_rotation(place.seen.rotation * (on * turned));
                (spawn(at, screen_look(None)), None)
            });
            let keeps = match place.game() {
                Some(kind) => kind.is_stall().then_some(KEEPER_M),
                None if matches!(place.spot.stand, GameStand::Guess(_)) => Some(KEEPER_M),
                None => Some(PRIZES_KEEPER_M),
            };
            let keeper = keeps.filter(|_| is_open).map(|at| {
                let at = Geodetic::from_ecef(place.at(at));
                let faces_rad = place.faces_rad + std::f64::consts::PI;
                spawn(
                    Self::person_transform(at, faces_rad),
                    Appearance::figure(StandIn::Person, person_m, KEEPS_IN),
                )
            });
            let plays =
                place.game().is_some() && is_open && rng.next_f64() < pier.rules.others_share;
            let regular = plays.then(|| {
                let color = SHIRTS[rng.index(SHIRTS.len())];
                let at = DVec3::Z * PIER_STANDS_M;
                let stands =
                    Self::person_transform(Geodetic::from_ecef(place.at(at)), place.faces_rad);
                Regular {
                    entity: spawn(stands, Appearance::figure(StandIn::Person, person_m, color)),
                    color,
                    plays: PierRegular::new(rng.next_u64()),
                    at,
                    is_playing: true,
                    waits_s: 0.0,
                    alone_s: 0.0,
                    throws_s: 0.0,
                }
            });
            // What is asked at a booth is not the same each time it is set up.
            let games = rng.next_u64() >> 1;
            let is_guessed = matches!(place.spot.stand, GameStand::Guess(_));
            let mut set_up = SetUp {
                game,
                games: if is_guessed { games } else { 0 },
                best: 0,
                rests_s: 0.0,
                played_s: 0.0,
                given: false,
                parts,
                screen,
                question: None,
                guessed: None,
                keeper,
                regular,
            };
            set_up.ask(place, &self.town.catalogue, context.world);
            pier.out.insert(index, set_up);
        }
    }
}

impl SetUp {
    /// Asks something else at a guessing booth, and puts out what it is about.
    fn ask(&mut self, place: &Place, catalogue: &Catalogue, world: &mut World) {
        let GameStand::Guess(festival) = place.spot.stand else {
            return;
        };
        for entity in self
            .question
            .take()
            .into_iter()
            .flat_map(|(_, shown)| shown)
        {
            world.despawn(entity);
        }
        let question = guessing::question(festival, self.games, catalogue);
        let shown = (question.shows.iter())
            .map(|(at, look)| {
                let at = Transform::from_translation(place.at(at.as_dvec3()))
                    .with_rotation(place.seen.rotation * look.turned);
                spawn_replicated(world, at, appearance(*look)).0
            })
            .collect();
        self.question = Some((question, shown));
    }

    /// Begins another game for a player.
    fn begin(&mut self) {
        self.games += 1;
        self.given = false;
        self.rests_s = 0.0;
        self.played_s = 0.0;
        if let Some(game) = &mut self.game {
            game.again();
        }
    }
}

/// What one of the town does at a stand.
enum Turn {
    LooksOn,
    Begins,
    Plays(PierHands),
}

impl Regular {
    /// One tick: they play while nobody `wants_in`, make room for whoever does, and come back
    /// once they `are_alone` there, while the game `works`.
    fn step(
        &mut self,
        game: &PierGame,
        (wants_in, are_alone, works): (bool, bool, bool),
        dt: f64,
    ) -> Turn {
        self.throws_s = (self.throws_s - dt).max(0.0);
        self.alone_s = if are_alone && works {
            self.alone_s + dt
        } else {
            0.0
        };
        if !self.is_playing {
            let from = DVec3::Z * PIER_STANDS_M;
            let to = if self.alone_s > COMES_BACK_S {
                from
            } else {
                LOOKS_ON_M
            };
            self.goes_to(to, dt);
            if to == from && self.at.distance(from) < 0.05 {
                self.is_playing = true;
                self.waits_s = 0.0;
                return Turn::Begins;
            }
            return Turn::LooksOn;
        }
        if wants_in || !works {
            // They finish what they are about, but not for long.
            self.waits_s = self.waits_s.max(0.0) + dt;
            if game.is_over() || self.waits_s > MAKES_ROOM_S || !works {
                self.is_playing = false;
                return Turn::LooksOn;
            }
        } else if game.is_over() {
            if self.waits_s >= 0.0 {
                let (least_s, most_s) = PLAYS_AGAIN_S;
                let share = self.plays.looks_rad().0.abs().fract();
                self.waits_s = -(least_s + (most_s - least_s) * (share * 7.3).fract());
            }
            self.waits_s += dt;
            if self.waits_s >= 0.0 {
                self.waits_s = 0.0;
                return Turn::Begins;
            }
            return Turn::LooksOn;
        } else {
            self.waits_s = 0.0;
        }
        self.at.x = game.stands_aside_m();
        Turn::Plays(self.plays.plays(game, dt))
    }

    fn goes_to(&mut self, to: DVec3, dt: f64) {
        let way = to - self.at;
        let left_m = way.length();
        let step_m = STEPS_M_S * dt;
        self.at = if left_m <= step_m {
            to
        } else {
            self.at + way * (step_m / left_m)
        };
    }

    /// Shows them where they are. Returns whether they are at the game.
    fn show(&self, place: &Place, person_m: Vec3, world: &mut World) -> bool {
        let kind = if self.throws_s > 0.0 {
            StandIn::Striking
        } else {
            StandIn::Person
        };
        let look = Appearance::figure(kind, person_m, self.color);
        if world.get::<Appearance>(self.entity) != Some(&look) {
            let _ = world.insert(self.entity, look);
        }
        let at = Geodetic::from_ecef(place.at(self.at));
        let stands = PlayServer::person_transform(at, place.faces_rad);
        if world.get::<Transform>(self.entity) != Some(&stands) {
            let _ = world.insert(self.entity, stands);
        }
        self.is_playing
    }
}

/// What is heard of something that happened in a game, and with how much energy, in joules.
fn heard_as(kind: PierGameKind, event: PierEvent) -> Option<(NoiseKind, f64)> {
    match event {
        PierEvent::Knocked => Some((NoiseKind::Struck(Material::Wood, Material::Wood), KNOCK_J)),
        PierEvent::Rung => Some((NoiseKind::Struck(Material::Glass, Material::Wood), KNOCK_J)),
        PierEvent::Popped => Some((NoiseKind::BalloonPop, 0.0)),
        PierEvent::Scored(_) | PierEvent::Blip => Some((NoiseKind::GameBlip, 0.0)),
        PierEvent::Motor => Some((NoiseKind::Winch, 0.0)),
        PierEvent::Lost => Some((NoiseKind::GameLost, 0.0)),
        PierEvent::Sent if kind == PierGameKind::Roller => Some((NoiseKind::BallRolls, 0.0)),
        PierEvent::Sent | PierEvent::Missed | PierEvent::Over => None,
    }
}

/// What an item is called.
fn name_of(catalogue: &Catalogue, item: &str) -> String {
    catalogue
        .get(item)
        .map_or_else(|| item.to_owned(), |item| item.name.clone())
}
