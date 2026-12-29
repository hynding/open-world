//! Finding a place by its name while nobody plays, from space or from over a street.

use crate::earth::explore::Sight;
use crate::earth::{AtlasLayer, CameraPose, Pins, ShopSign};
use crate::play::typed;
use ow_geo::Geodetic;
use ow_port_platform::Key;
use ow_viewer::{AtlasPlace, MAX_PITCH_RAD, PlaceKind, names_reach_m, orbited};

/// The longest name that can be typed, in letters.
const MOST_LETTERS: usize = 40;
/// How many places are offered at once.
const OFFERED: usize = 6;
/// How far off things are looked at from, in metres.
const LANDMARK_FROM_M: f64 = 420.0;
const STREET_FROM_M: f64 = 600.0;
const NEIGHBOURHOOD_FROM_M: f64 = 2_600.0;
/// A town that is not built in full is seen from so far that its land looks right.
const TOWN_FROM_M: f64 = 450_000.0;
/// What covers much ground is seen from this part of how far off its name is shown.
const WIDE_SHARE: f64 = 0.13;
/// And from no nearer and no farther than this, in metres.
const WIDE_FROM_M: (f64, f64) = (500_000.0, 14_000_000.0);
/// How far from straight down near things and far ones are looked at, in radians.
const NEAR_TILT_RAD: f64 = 0.95;
const FAR_TILT_RAD: f64 = 0.12;

/// A place that was found.
#[derive(Debug, Clone, PartialEq)]
pub struct Goal {
    /// Its name.
    pub name: String,
    /// What it is and where, in words.
    pub about: String,
    at: Geodetic,
    from_m: f64,
}

impl Goal {
    fn of(place: &AtlasPlace) -> Self {
        let from_m = match place.kind {
            PlaceKind::Landmark => LANDMARK_FROM_M,
            PlaceKind::Street => STREET_FROM_M,
            PlaceKind::Neighbourhood => NEIGHBOURHOOD_FROM_M,
            PlaceKind::City | PlaceKind::Capital => TOWN_FROM_M,
            PlaceKind::Country | PlaceKind::State | PlaceKind::Sea | PlaceKind::Land => {
                (names_reach_m(place.zoom) * WIDE_SHARE).clamp(WIDE_FROM_M.0, WIDE_FROM_M.1)
            }
        };
        let about = if place.within.is_empty() {
            place.kind.word().to_owned()
        } else {
            format!("{}, {}", place.kind.word(), place.within)
        };
        Self {
            name: place.name.clone(),
            about,
            at: place.at(),
            from_m,
        }
    }

    fn near(sign: &ShopSign, about: &str) -> Self {
        Self {
            name: sign.name.clone(),
            about: about.to_owned(),
            at: sign.at,
            from_m: LANDMARK_FROM_M,
        }
    }

    /// The view of it, with north up, and from straight above on a map.
    pub fn view(&self, sight: &Sight<'_>) -> CameraPose {
        look_at(self.at, self.from_m, 0.0, sight)
    }
}

/// The view of a place from so many metres off, looking along a compass direction in
/// radians: from the side when it is near, and from above when it is far away.
pub fn look_at(at: Geodetic, from_m: f64, heading_rad: f64, sight: &Sight<'_>) -> CameraPose {
    let ground = (sight.ground_m)(at.latitude_rad, at.longitude_rad).unwrap_or(0.0);
    let on_ground = Geodetic::new(at.latitude_rad, at.longitude_rad, ground.max(0.0));
    let over = CameraPose {
        position: Geodetic::new(
            at.latitude_rad,
            at.longitude_rad,
            on_ground.height_m + from_m,
        ),
        heading_rad,
        pitch_rad: -MAX_PITCH_RAD,
    };
    let is_near = from_m < TOWN_FROM_M / 2.0;
    let tilt = match (sight.is_map, is_near) {
        (true, _) => 0.0,
        (false, true) => NEAR_TILT_RAD,
        (false, false) => FAR_TILT_RAD,
    };
    orbited(&over, on_ground, 0.0, tilt)
}

/// What a key did.
#[derive(Debug, Clone, PartialEq)]
pub enum Found {
    /// The search goes on.
    Nothing,
    /// It was given up.
    Closed,
    /// A place was chosen.
    Goal(Goal),
}

/// The search for a place, while it is open.
#[derive(Debug, Default)]
pub struct Finder {
    typed: String,
    goals: Vec<Goal>,
    chosen: usize,
}

impl Finder {
    /// Takes a key that was pressed.
    pub fn press(&mut self, key: Key) -> Found {
        match key {
            Key::Escape => return Found::Closed,
            Key::Enter => {
                if let Some(goal) = self.goals.get(self.chosen) {
                    return Found::Goal(goal.clone());
                }
                if self.typed.trim().is_empty() {
                    return Found::Closed;
                }
            }
            Key::ArrowDown => self.chosen = (self.chosen + 1).min(self.goals.len().max(1) - 1),
            Key::ArrowUp => self.chosen = self.chosen.saturating_sub(1),
            Key::Backspace => {
                self.typed.pop();
            }
            _ => {
                if let Some(letter) = typed(key)
                    && self.typed.chars().count() < MOST_LETTERS
                {
                    self.typed.push(letter);
                }
            }
        }
        Found::Nothing
    }

    /// Looks for what was typed, for an eye at `eye`: pins, then the places of the
    /// world, then shops near by.
    pub fn look<'a>(
        &mut self,
        eye: Geodetic,
        atlas: &AtlasLayer,
        pins: &Pins,
        shops: impl Iterator<Item = &'a ShopSign>,
    ) {
        let query = self.typed.trim().to_lowercase();
        let before = self.goals.get(self.chosen).cloned();
        self.goals.clear();
        if query.is_empty() {
            self.chosen = 0;
            return;
        }
        let signs = pins.signs();
        let fits = |sign: &&ShopSign| sign.name.to_lowercase().contains(&query);
        let starts = signs
            .iter()
            .filter(|sign| sign.name.to_lowercase().starts_with(&query));
        self.goals
            .extend(starts.map(|sign| Goal::near(sign, "in the map")));
        if let Some(atlas) = atlas.atlas() {
            let found = atlas.search(&query, eye, OFFERED);
            self.goals
                .extend(found.iter().map(|found| Goal::of(found.place)));
        }
        self.goals.extend(
            shops
                .filter(fits)
                .take(OFFERED)
                .map(|sign| Goal::near(sign, "shop")),
        );
        self.goals.truncate(OFFERED);
        // The one chosen stays so while it is still among them.
        self.chosen = before
            .and_then(|before| self.goals.iter().position(|goal| *goal == before))
            .unwrap_or(0);
    }

    /// What was typed changed, so whatever was chosen among the old answers no longer
    /// says anything.
    pub fn choose_first(&mut self) {
        self.chosen = 0;
        self.goals.clear();
    }

    /// The search as a list: what is typed, what to do, and what was found.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![format!("Find: {}_", self.typed)];
        lines.push(if self.typed.trim().is_empty() {
            "Type the name of a street, a town, a country or a sea".to_owned()
        } else if self.goals.is_empty() {
            "Nothing has that name".to_owned()
        } else {
            "Enter flies there, the arrows choose, Escape closes".to_owned()
        });
        for (number, goal) in self.goals.iter().enumerate() {
            let mark = if number == self.chosen { "> " } else { "" };
            lines.push(format!("{mark}{}  ({})", goal.name, goal.about));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::great_circle_distance_m;
    use ow_viewer::ground_at;

    #[test]
    fn a_view_of_a_place_has_it_in_the_middle() {
        for (from_m, latitude) in [(400.0, 34.0), (450_000.0, 65.0), (9_000_000.0, -20.0)] {
            let at = Geodetic::from_degrees(latitude, -118.5, 0.0);
            let sight = Sight {
                viewport: ow_port_platform::Viewport::default(),
                ground_m: &|_, _| Some(80.0),
                is_map: false,
            };
            let view = look_at(at, from_m, 0.3, &sight);
            let seen = ground_at(view.position.to_ecef(), view.forward(), &|_, _| Some(80.0));
            assert!(great_circle_distance_m(seen.unwrap(), at) < from_m * 0.001);
            let away = view.position.to_ecef().distance(seen.unwrap().to_ecef());
            assert!((away / from_m - 1.0).abs() < 0.01);
        }
    }

    #[test]
    fn letters_spell_a_name_and_pins_are_found_by_theirs() {
        let mut finder = Finder::default();
        let mut pins = Pins::default();
        pins.add(Geodetic::from_degrees(34.0, -118.5, 10.0));
        pins.add(Geodetic::from_degrees(34.1, -118.5, 10.0));
        let eye = Geodetic::from_degrees(0.0, 0.0, 1.0e7);
        for key in [Key::P, Key::I, Key::N, Key::X, Key::Backspace] {
            assert_eq!(finder.press(key), Found::Nothing);
        }
        finder.look(eye, &AtlasLayer::new("base"), &pins, std::iter::empty());
        assert_eq!(finder.lines()[0], "Find: pin_");
        assert!(finder.lines()[2].starts_with("> Pin 1"));
        finder.press(Key::ArrowDown);
        finder.press(Key::ArrowDown);
        finder.look(eye, &AtlasLayer::new("base"), &pins, std::iter::empty());
        let Found::Goal(goal) = finder.press(Key::Enter) else {
            panic!("the second pin was chosen");
        };
        assert_eq!(goal.name, "Pin 2");
        assert_eq!(finder.press(Key::Escape), Found::Closed);
        assert_eq!(Finder::default().press(Key::Enter), Found::Closed);
    }
}
