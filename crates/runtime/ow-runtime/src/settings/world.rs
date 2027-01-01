//! What a player wants a world of their own to be like: how things handle, its gravity, its
//! air and what its surfaces do.
//!
//! These are the only settings a server hears of. It is asked for the laws they come to, and
//! grants them where the world is the player's alone or they moderate it.

use super::after;
use ow_nature::{EARTH_AIR_KG_M3, EARTH_GRAVITY_M_S2, Globe};
use ow_session::Wanted;
use std::fmt::Write as _;

/// The pulls of gravity there are to choose from, as percent of Earth's.
const GRAVITY_PERCENT: [u32; 9] = [14, 17, 38, 50, 75, 100, 150, 200, 253];
/// How thick the air can be, as percent of Earth's.
const AIR_PERCENT: [u32; 8] = [0, 2, 13, 50, 75, 100, 200, 433];
/// How much of their usual grip tyres, feet and loose things can have, in percent.
const GRIP_PERCENT: [u32; 5] = [5, 15, 40, 70, 100];
/// How bouncy things can be, in percent of a ball that never comes to rest.
const BOUNCE_PERCENT: [u32; 4] = [0, 30, 60, 90];
/// How much what breaks can bear, as percent of the usual.
const STRENGTH_PERCENT: [u32; 6] = [10, 25, 50, 100, 300, 1_000];
/// How hard the wind can blow, as percent of the usual.
const WIND_PERCENT: [u32; 5] = [0, 50, 100, 200, 400];

/// By which presets things handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Feel {
    /// Those the world was set up with.
    #[default]
    AsMade,
    /// The realistic ones.
    Realistic,
    /// The arcade ones.
    Arcade,
}

/// What becomes of whoever nobody has helped in time in a world of one's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fate {
    /// What the world was set up with: they wake in a hospital, unless it says otherwise.
    #[default]
    AsMade,
    /// They go on as somebody else.
    Somebody,
    /// Their life is over for good.
    ForGood,
}

impl Fate {
    const ALL: [Self; 3] = [Self::AsMade, Self::Somebody, Self::ForGood];

    fn words(self) -> &'static str {
        match self {
            Self::AsMade => "you wake in a hospital",
            Self::Somebody => "you go on as somebody else",
            Self::ForGood => "it is over for good",
        }
    }
}

/// What a player wants a world of their own to be like. Whatever is at 100 percent, and a
/// bounce of 0, is left as the world was set up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnWorld {
    /// How things handle.
    pub feel: Feel,
    /// The pull of gravity, as percent of Earth's.
    pub gravity_percent: u32,
    /// How thick the air is, as percent of Earth's.
    pub air_percent: u32,
    /// How much of their usual grip tyres, feet and loose things have, in percent.
    pub grip_percent: u32,
    /// How bouncy things are, in percent of a ball that never comes to rest.
    pub bounce_percent: u32,
    /// How much what breaks can bear, as percent of the usual.
    pub strength_percent: u32,
    /// How hard the wind blows, as percent of the usual.
    pub wind_percent: u32,
    /// What becomes of whoever nobody has helped in time.
    pub fate: Fate,
}

impl Default for OwnWorld {
    fn default() -> Self {
        Self {
            feel: Feel::AsMade,
            gravity_percent: 100,
            air_percent: 100,
            grip_percent: 100,
            bounce_percent: 0,
            strength_percent: 100,
            wind_percent: 100,
            fate: Fate::AsMade,
        }
    }
}

/// The gravity and the air of a place, as percent of Earth's.
fn percent_of(globe: Globe) -> (u32, u32) {
    let (gravity, air) = globe.pull_and_air();
    let percent = |share: f64| (share * 100.0).round() as u32;
    (
        percent(gravity / EARTH_GRAVITY_M_S2),
        percent(air / EARTH_AIR_KG_M3),
    )
}

/// What a place is called.
fn name_of(globe: Globe) -> &'static str {
    match globe {
        Globe::Earth => "the Earth",
        Globe::Moon => "the Moon",
        Globe::Mars => "Mars",
        Globe::Titan => "Titan",
        Globe::Jupiter => "Jupiter",
    }
}

impl OwnWorld {
    /// The place whose gravity and air it has, if there is one.
    pub fn globe(&self) -> Option<Globe> {
        let own = (self.gravity_percent, self.air_percent);
        Globe::ALL
            .into_iter()
            .find(|globe| percent_of(*globe) == own)
    }

    /// What the server is asked for.
    pub fn wanted(&self) -> Wanted {
        let usual = Self::default();
        let mut rules = String::new();
        let mut set = |differs: bool, name: &str, value: f64| {
            if differs {
                let _ = writeln!(rules, "{name} {value}");
            }
        };
        let share = |percent: u32| f64::from(percent) / 100.0;
        // A place has its own numbers, and not those rounded to percents.
        let (gravity, air) = self.globe().map_or(
            (
                share(self.gravity_percent) * EARTH_GRAVITY_M_S2,
                share(self.air_percent) * EARTH_AIR_KG_M3,
            ),
            Globe::pull_and_air,
        );
        let pulls = self.gravity_percent != usual.gravity_percent;
        set(pulls, "world.gravity_m_s2", gravity);
        let thins = self.air_percent != usual.air_percent;
        set(thins, "world.air_density_kg_m3", air);
        let grips = self.grip_percent != usual.grip_percent;
        set(grips, "world.grip", share(self.grip_percent));
        let bounces = self.bounce_percent != usual.bounce_percent;
        set(bounces, "world.bounce", share(self.bounce_percent));
        let bears = self.strength_percent != usual.strength_percent;
        let strength = share(self.strength_percent);
        set(bears, "destruction.strength_scale", strength);
        let blows = self.wind_percent != usual.wind_percent;
        set(blows, "weather.wind_scale", share(self.wind_percent));
        let dies = self.fate != Fate::AsMade;
        set(dies, "emergency.death", f64::from(self.fate as u32));
        Wanted {
            arcade: match self.feel {
                Feel::AsMade => None,
                Feel::Realistic => Some(false),
                Feel::Arcade => Some(true),
            },
            rules,
        }
    }

    /// The choices in the settings, in order.
    pub(super) fn lines(&self) -> Vec<String> {
        vec![
            format!(
                "Things handle: {}",
                match self.feel {
                    Feel::AsMade => "as the world was made",
                    Feel::Realistic => "as in life",
                    Feel::Arcade => "easily, as in a game",
                }
            ),
            format!(
                "Gravity and air of: {}",
                self.globe().map_or("a place of your own", name_of)
            ),
            format!("Gravity: {}%", self.gravity_percent),
            format!("Air: {}%", self.air_percent),
            format!("Grip: {}%", self.grip_percent),
            format!("Bounce: {}%", self.bounce_percent),
            format!("Strength of walls and trees: {}%", self.strength_percent),
            format!("Wind: {}%", self.wind_percent),
            "Death, and putting it all back".to_owned(),
        ]
    }

    /// The choices on the page after that, in order.
    pub(super) fn more_lines(&self) -> Vec<String> {
        vec![
            format!("If nobody helps you in time: {}", self.fate.words()),
            "Put it all back".to_owned(),
        ]
    }

    /// Takes the next value of a choice of that page by its number, from 1.
    pub(super) fn choose_more(&mut self, number: usize) {
        match number {
            1 => {
                let next = Fate::ALL.iter().position(|fate| *fate == self.fate);
                let next = next.map_or(0, |at| (at + 1) % Fate::ALL.len());
                self.fate = Fate::ALL.get(next).copied().unwrap_or_default();
            }
            2 => *self = Self::default(),
            _ => {}
        }
    }

    /// Takes the next value of a choice by its number, from 1.
    pub(super) fn choose(&mut self, number: usize) {
        match number {
            1 => {
                self.feel = match self.feel {
                    Feel::AsMade => Feel::Realistic,
                    Feel::Realistic => Feel::Arcade,
                    Feel::Arcade => Feel::AsMade,
                }
            }
            2 => {
                let at = self
                    .globe()
                    .and_then(|own| Globe::ALL.iter().position(|globe| *globe == own))
                    .map_or(0, |at| (at + 1) % Globe::ALL.len());
                let globe = Globe::ALL.get(at).copied().unwrap_or_default();
                (self.gravity_percent, self.air_percent) = percent_of(globe);
            }
            3 => self.gravity_percent = after(&GRAVITY_PERCENT, self.gravity_percent),
            4 => self.air_percent = after(&AIR_PERCENT, self.air_percent),
            5 => self.grip_percent = after(&GRIP_PERCENT, self.grip_percent),
            6 => self.bounce_percent = after(&BOUNCE_PERCENT, self.bounce_percent),
            7 => self.strength_percent = after(&STRENGTH_PERCENT, self.strength_percent),
            8 => self.wind_percent = after(&WIND_PERCENT, self.wind_percent),
            _ => {}
        }
    }

    /// Writes it as lines of the settings' text.
    pub(super) fn write(&self, text: &mut String) {
        let feel = match self.feel {
            Feel::AsMade => 0,
            Feel::Realistic => 1,
            Feel::Arcade => 2,
        };
        for (name, value) in [
            ("world_feel", feel),
            ("world_gravity_percent", self.gravity_percent),
            ("world_air_percent", self.air_percent),
            ("world_grip_percent", self.grip_percent),
            ("world_bounce_percent", self.bounce_percent),
            ("world_strength_percent", self.strength_percent),
            ("world_wind_percent", self.wind_percent),
            ("world_fate", self.fate as u32),
        ] {
            let _ = writeln!(text, "{name} {value}");
        }
    }

    /// Takes in a line of the settings' text if it is about this.
    pub(super) fn read(&mut self, name: &str, number: u32) {
        match name {
            "world_feel" => {
                self.feel = match number {
                    1 => Feel::Realistic,
                    2 => Feel::Arcade,
                    _ => Feel::AsMade,
                }
            }
            "world_gravity_percent" => self.gravity_percent = number.clamp(3, 400),
            "world_air_percent" => self.air_percent = number.min(1_600),
            "world_grip_percent" => self.grip_percent = number.clamp(2, 100),
            "world_bounce_percent" => self.bounce_percent = number.min(95),
            "world_strength_percent" => self.strength_percent = number.clamp(1, 10_000),
            "world_fate" => {
                let fate = usize::try_from(number).ok();
                let fate = fate.and_then(|at| Fate::ALL.get(at));
                self.fate = fate.copied().unwrap_or_default();
            }
            "world_wind_percent" => self.wind_percent = number.min(1_000),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_rules::RuleSet;

    #[test]
    fn nothing_is_asked_for_until_something_is_chosen() {
        assert_eq!(OwnWorld::default().wanted(), Wanted::default());
        assert_eq!(OwnWorld::default().globe(), Some(Globe::Earth));
    }

    #[test]
    fn every_place_comes_round_with_its_own_gravity_and_air() {
        let mut world = OwnWorld::default();
        for globe in Globe::ALL.into_iter().skip(1).chain([Globe::Earth]) {
            world.choose(2);
            assert_eq!(world.globe(), Some(globe));
            let rules = RuleSet::parse(&world.wanted().rules).unwrap();
            if globe != Globe::Earth {
                let (gravity, _) = globe.pull_and_air();
                assert_eq!(rules.get("world.gravity_m_s2"), Some(gravity));
            }
        }
        // A place's own gravity and air are among those to choose one by one.
        for globe in Globe::ALL {
            let (gravity, air) = percent_of(globe);
            assert!(GRAVITY_PERCENT.contains(&gravity), "{globe:?} {gravity}");
            assert!(AIR_PERCENT.contains(&air), "{globe:?} {air}");
        }
        world.choose(3);
        assert_eq!(world.globe(), None);
    }

    #[test]
    fn every_choice_reads_back_and_goes_back() {
        let mut world = OwnWorld::default();
        for number in 1..=8 {
            world.choose(number);
        }
        world.choose_more(1);
        assert!(world.wanted().rules.contains("emergency.death 1"));
        let mut text = String::new();
        world.write(&mut text);
        let mut again = OwnWorld::default();
        for line in text.lines() {
            let (name, value) = line.split_once(' ').unwrap();
            again.read(name, value.parse().unwrap());
        }
        assert_eq!(again, world);
        world.choose_more(2);
        assert_eq!(world, OwnWorld::default());
        assert_eq!(world.lines().len(), 9);
    }
}
