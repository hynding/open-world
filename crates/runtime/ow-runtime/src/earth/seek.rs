//! Looking for a place while one plays: by typing a name, or what the place is for, and by the
//! nearest places of a kind.

use crate::earth::guide::{ShopSign, flat_distance_m};
use crate::earth::welcome::{Outing, far};
use crate::handbook::Theme;
use ow_built::{Hall, Label, LabelKind};
use ow_economy::ShopKind;
use ow_geo::Geodetic;
use ow_port_platform::Key;
use ow_viewer::{Atlas, PlaceKind, folded};

/// How many answers are offered while a name is typed, and how many of them topics of the
/// handbook may take.
const OFFERED: usize = 7;
const TOPICS: usize = 2;
/// How many places of a kind are in its list: two pages.
const OF_A_KIND: usize = 16;
/// Nothing farther off than this is a place to be led to, in metres.
const WITHIN_M: f64 = 120_000.0;
/// How many places of the atlas are looked at for some that are within that.
const OF_THE_ATLAS: usize = 60;
/// A name that the map and the atlas both have within this of each other, in metres, is one
/// place.
const SAME_WITHIN_M: f64 = 2_500.0;

/// What a place is good for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceSort {
    /// Somewhere to eat and drink.
    Eating,
    /// Food to take home.
    Groceries,
    /// Any other shop.
    Goods,
    /// Fuel for cars.
    Fuel,
    /// Hospitals, and stations of the police and the fire brigade.
    Help,
    /// Buildings to walk into that are no shops.
    Halls,
    /// Stations.
    Stops,
}

impl PlaceSort {
    /// Every sort, in the order they are listed.
    pub const ALL: &[Self] = &[
        Self::Eating,
        Self::Groceries,
        Self::Goods,
        Self::Fuel,
        Self::Help,
        Self::Halls,
        Self::Stops,
    ];

    /// What places of the sort are called together.
    pub fn words(self) -> &'static str {
        match self {
            Self::Eating => "Food and drink",
            Self::Groceries => "Groceries",
            Self::Goods => "Clothes, sport, tools and more",
            Self::Fuel => "Gas stations",
            Self::Help => "Hospital, police and fire station",
            Self::Halls => "Libraries, gyms, hotels and more",
            Self::Stops => "Trams and trains",
        }
    }

    /// Other words that somebody may look for them by.
    fn also(self) -> &'static str {
        match self {
            Self::Eating => "restaurant cafe coffee bar eat lunch dinner hungry thirsty",
            Self::Groceries => "supermarket market shop store food water",
            Self::Goods => "shop store hardware clothing outfit paint",
            Self::Fuel => "petrol fuel diesel",
            Self::Help => "doctor clinic ambulance emergency",
            Self::Halls => "bank church school office gallery salon haircut museum",
            Self::Stops => "station metro rail bus",
        }
    }

    /// The sort of a kind of shop.
    pub(crate) fn of_shop(kind: ShopKind) -> Self {
        match kind {
            ShopKind::Food | ShopKind::Cafe | ShopKind::Bar => Self::Eating,
            ShopKind::Grocery => Self::Groceries,
            ShopKind::Fuel => Self::Fuel,
            ShopKind::Clothing
            | ShopKind::Sport
            | ShopKind::Hardware
            | ShopKind::General
            | ShopKind::YardSale => Self::Goods,
        }
    }

    /// The sort of a hall.
    pub(crate) fn of_hall(hall: Hall) -> Self {
        match hall {
            Hall::Clinic | Hall::FireStation => Self::Help,
            _ => Self::Halls,
        }
    }
}

/// How well a name fits what was typed: less is better.
fn fit(name: &str, typed: &str) -> Option<u8> {
    if name == typed {
        Some(0)
    } else if name.starts_with(typed) {
        Some(1)
    } else if name.split(' ').any(|word| word.starts_with(typed)) || name.contains(&spaced(typed)) {
        Some(2)
    } else if name.contains(typed) {
        Some(3)
    } else {
        None
    }
}

/// The same for the name of a street. Streets are called after what people look for, so that
/// they come after the places, unless the whole name was typed.
fn fit_street(name: &str, typed: &str) -> Option<u8> {
    fit(name, typed).map(|rank| if rank == 0 { 0 } else { 3 })
}

/// What was typed as it stands after another word.
fn spaced(typed: &str) -> String {
    format!(" {typed}")
}

/// How well a place fits by what it is for rather than by its name.
const BY_SORT: u8 = 4;

/// What an answer leads to.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Goal {
    /// A place to be led to.
    Place(Outing),
    /// A topic of the handbook: its theme, and its place in that.
    Topic((usize, usize)),
}

/// One answer to what was typed.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Answer {
    /// A line for it.
    pub(super) line: String,
    /// What it leads to.
    pub(super) goal: Goal,
}

/// What can be found.
pub(super) struct Among<'a, F: Fn(&mut String)> {
    /// Names with what else they are looked for by: pins, friends, shops, things to do.
    pub(super) signs: Vec<ShopSign>,
    /// The names in the map around the player.
    pub(super) labels: Vec<&'a Label>,
    /// The names of the whole world.
    pub(super) atlas: Option<&'a Atlas>,
    /// The handbook.
    pub(super) handbook: &'a [Theme],
    /// Puts a line in the player's language.
    pub(super) turn: F,
}

/// The search by typing, while one plays.
#[derive(Debug, Default)]
pub(super) struct Seek {
    /// What the answers are for.
    typed: String,
    answers: Vec<Answer>,
    chosen: usize,
}

impl Seek {
    /// Forgets what was looked for.
    pub(super) fn close(&mut self) {
        *self = Self::default();
    }

    /// Whether the answers are for something else than what is typed now.
    pub(super) fn is_behind(&self, typed: &str) -> bool {
        self.typed != typed
    }

    /// Moves the mark among the answers by the arrows.
    pub(super) fn press(&mut self, key: Key) {
        match key {
            Key::ArrowDown => {
                self.chosen = (self.chosen + 1).min(self.answers.len().max(1) - 1);
            }
            Key::ArrowUp => self.chosen = self.chosen.saturating_sub(1),
            _ => {}
        }
    }

    /// The answers, the best first.
    pub(super) fn answers(&self) -> &[Answer] {
        &self.answers
    }

    /// The answer that is marked.
    pub(super) fn chosen(&self) -> Option<&Answer> {
        self.answers.get(self.chosen)
    }

    /// Looks for what was typed, for somebody at a place: the names that fit best, and of those
    /// that fit as well the nearest; last what the handbook has on it.
    pub(super) fn look<F: Fn(&mut String)>(
        &mut self,
        typed: &str,
        from: Geodetic,
        among: Among<'_, F>,
    ) {
        typed.clone_into(&mut self.typed);
        self.chosen = 0;
        self.answers.clear();
        let wanted = folded(typed);
        if wanted.is_empty() {
            return;
        }
        let said = |words: &str| {
            let mut words = words.to_owned();
            (among.turn)(&mut words);
            folded(&words)
        };
        let fits = |name: &str| {
            let own = fit(&folded(name), &wanted);
            let turned = fit(&said(name), &wanted);
            own.into_iter().chain(turned).min()
        };
        let is_sort = |sort: PlaceSort| {
            let words = [folded(sort.words()), said(sort.words()), sort.also().into()];
            let mut words = words.iter().flat_map(|words| words.split(' '));
            words.any(|word| word.starts_with(&wanted))
        };
        let sorts: Vec<PlaceSort> = (PlaceSort::ALL.iter().copied())
            .filter(|sort| is_sort(*sort))
            .collect();
        let of_signs = among.signs.into_iter().filter_map(|sign| {
            let by_sort = || (sign.sort.is_some_and(|it| sorts.contains(&it))).then_some(BY_SORT);
            let rank = fits(&sign.name).or_else(by_sort)?;
            Some((rank, sign.name, sign.at))
        });
        let of_labels = among.labels.into_iter().filter_map(|label| {
            let at = Geodetic::from_degrees(
                label.point.latitude_deg,
                label.point.longitude_deg,
                f64::from(label.height_m),
            );
            // Names in the map are the same in every language.
            let fit = match label.kind {
                LabelKind::Road => fit_street,
                _ => fit,
            };
            Some((fit(&folded(&label.text), &wanted)?, label.text.clone(), at))
        });
        let mut found: Vec<(u8, f64, String, Geodetic)> = of_signs
            .chain(of_labels)
            .map(|(rank, name, at)| (rank, flat_distance_m(from, at), name, at))
            .collect();
        let atlas = among
            .atlas
            .map(|atlas| atlas.search(typed, from, OF_THE_ATLAS));
        for place in atlas.into_iter().flatten().map(|found| found.place) {
            let at = place.at();
            let is_place = matches!(
                place.kind,
                PlaceKind::Landmark
                    | PlaceKind::Street
                    | PlaceKind::Neighbourhood
                    | PlaceKind::City
            );
            let is_known = |one: &(u8, f64, String, Geodetic)| {
                one.2.starts_with(&place.name) && flat_distance_m(one.3, at) < SAME_WITHIN_M
            };
            let fit = match place.kind {
                PlaceKind::Street => fit_street,
                _ => fit,
            };
            let Some(rank) = fit(&folded(&place.name), &wanted).filter(|_| is_place) else {
                continue;
            };
            if !found.iter().any(is_known) {
                let name = match place.within.split(',').next() {
                    Some(within) if !within.is_empty() => format!("{}, {within}", place.name),
                    _ => place.name.clone(),
                };
                found.push((rank, flat_distance_m(from, at), name, at));
            }
        }
        found.retain(|one| one.1 < WITHIN_M);
        found.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut topics: Vec<(u8, String, (usize, usize))> = Vec::new();
        for (theme, it) in among.handbook.iter().enumerate() {
            for (place, topic) in it.topics.iter().enumerate() {
                let also = || {
                    let mut also = topic.also.split(' ');
                    also.any(|word| word.starts_with(&wanted))
                        .then_some(BY_SORT)
                };
                if let Some(rank) = fits(&topic.title).or_else(also) {
                    topics.push((rank, topic.title.clone(), (theme, place)));
                }
            }
        }
        topics.sort_by_key(|topic| topic.0);
        topics.truncate(TOPICS);
        for (_, far_m, name, at) in found {
            if self.answers.len() + topics.len() >= OFFERED {
                break;
            }
            // Of what is called the same the nearest is enough.
            let is_told = |one: &Answer| matches!(&one.goal, Goal::Place(it) if it.words == name);
            if !self.answers.iter().any(is_told) {
                self.answers.push(Answer {
                    line: format!("{name}: {}", far(far_m)),
                    goal: Goal::Place(Outing::new(&name, at)),
                });
            }
        }
        self.answers
            .extend(topics.into_iter().map(|(_, title, at)| Answer {
                line: format!("How to play: {title}"),
                goal: Goal::Topic(at),
            }));
    }

    /// The search as a list: what is typed, what to do, and what was found. `marks` is whether
    /// the player has arrows to choose with.
    pub(super) fn lines(&self, marks: bool) -> Vec<String> {
        let mut lines = vec![format!("Find: {}_", self.typed)];
        lines.push(if self.typed.trim().is_empty() {
            "Type a name, or what you need, such as food or fuel".to_owned()
        } else if self.answers.is_empty() {
            "Nothing has that name".to_owned()
        } else if marks {
            "Enter leads there, the arrows choose, Escape closes".to_owned()
        } else {
            "Find goes on to what was found".to_owned()
        });
        lines.extend(self.answers.iter().enumerate().map(|(number, answer)| {
            let mark = if marks && number == self.chosen {
                "> "
            } else {
                ""
            };
            format!("{mark}{}", answer.line)
        }));
        lines
    }
}

/// The nearest places of each sort from a place, each sort that has any with what it is called.
/// Of places that are called the same the nearest is enough.
pub(super) fn by_sort<'a>(
    signs: impl Iterator<Item = &'a ShopSign>,
    from: Geodetic,
) -> Vec<(&'static str, Vec<(Outing, f64)>)> {
    let signs = signs.filter_map(|sign| Some((sign.sort?, sign, flat_distance_m(from, sign.at))));
    let mut signs: Vec<(PlaceSort, &ShopSign, f64)> = signs.collect();
    signs.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut all = Vec::new();
    for sort in PlaceSort::ALL.iter().copied() {
        let mut places: Vec<(Outing, f64)> = Vec::new();
        for (_, sign, far_m) in signs.iter().filter(|it| it.0 == sort) {
            if places.len() >= OF_A_KIND {
                break;
            }
            if places.iter().all(|(place, _)| place.words != sign.name) {
                places.push((Outing::new(&sign.name, sign.at), *far_m));
            }
        }
        if !places.is_empty() {
            all.push((sort.words(), places));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handbook::handbook;
    use ow_built::GeoPoint;
    use ow_session::PlayerActivity;

    fn here() -> Geodetic {
        Geodetic::from_degrees(34.0, -118.5, 0.0)
    }

    fn sign(name: &str, latitude_deg: f64, sort: Option<PlaceSort>) -> ShopSign {
        ShopSign {
            name: name.to_owned(),
            at: Geodetic::from_degrees(latitude_deg, -118.5, 0.0),
            sort,
        }
    }

    fn signs() -> Vec<ShopSign> {
        vec![
            sign("Ocean Grill", 34.02, Some(PlaceSort::Eating)),
            sign("Blue Coffee", 34.01, Some(PlaceSort::Eating)),
            sign("Blue Coffee", 34.03, Some(PlaceSort::Eating)),
            sign("Golden Gas and Go", 34.04, Some(PlaceSort::Fuel)),
            sign("Ana", 34.05, None),
        ]
    }

    fn found(typed: &str, turn: &dyn Fn(&mut String)) -> Vec<String> {
        let labels = [Label {
            point: GeoPoint {
                latitude_deg: 34.015,
                longitude_deg: -118.5,
            },
            height_m: 5.0,
            text: "Ocean Avenue".to_owned(),
            kind: LabelKind::Road,
            rank: 3,
        }];
        let themes = handbook(PlayerActivity::OnFoot, &|_, _| None);
        let mut seek = Seek::default();
        seek.look(
            typed,
            here(),
            Among {
                signs: signs(),
                labels: labels.iter().collect(),
                atlas: None,
                handbook: &themes,
                turn,
            },
        );
        seek.answers().iter().map(|it| it.line.clone()).collect()
    }

    #[test]
    fn names_are_found_and_then_what_a_place_is_for_and_the_handbook() {
        let plain = |typed: &str| found(typed, &|_| {});
        // A street is called after something, which goes before it.
        assert_eq!(
            plain("ocean")[..2],
            ["Ocean Grill: 2.2 km", "Ocean Avenue: 1.7 km"]
        );
        assert_eq!(plain("ocean avenue")[0], "Ocean Avenue: 1.7 km");
        // The nearest of two of one name, and no other.
        assert_eq!(plain("blue co"), ["Blue Coffee: 1.1 km"]);
        assert_eq!(plain("ana")[0], "Ana: 5.5 km");
        let fuel = plain("petrol");
        assert_eq!(fuel[0], "Golden Gas and Go: 4.4 km");
        assert_eq!(fuel[1], "How to play: Fuel, charging and repairs");
        assert_eq!(plain("parachute")[0], "How to play: Parachute and wingsuit");
        assert!(plain("zzz").is_empty() && plain(" ").is_empty());
    }

    #[test]
    fn words_of_the_players_language_find_things_too_without_their_accents() {
        let turn = |line: &mut String| {
            if line == "Food and drink" {
                "Comida y café".clone_into(line);
            }
        };
        assert_eq!(found("cafe", &turn)[0], "Blue Coffee: 1.1 km");
        assert_eq!(found("comida", &turn)[1], "Ocean Grill: 2.2 km");
    }

    #[test]
    fn the_arrows_mark_an_answer() {
        let mut seek = Seek::default();
        seek.press(Key::ArrowDown);
        assert!(seek.chosen().is_none());
        let signs = signs();
        seek.look(
            "blue",
            here(),
            Among {
                signs: vec![
                    signs[0].clone(),
                    signs[1].clone(),
                    sign("Blue Sky", 34.2, None),
                ],
                labels: Vec::new(),
                atlas: None,
                handbook: &[],
                turn: |_: &mut String| {},
            },
        );
        assert!(seek.is_behind("blu") && !seek.is_behind("blue"));
        seek.press(Key::ArrowDown);
        seek.press(Key::ArrowDown);
        assert!(seek.lines(true)[3].starts_with("> Blue Sky"));
        assert!(seek.lines(false).iter().all(|line| !line.contains('>')));
        seek.press(Key::ArrowUp);
        let Some(Goal::Place(place)) = seek.chosen().map(|it| it.goal.clone()) else {
            panic!("it is a place");
        };
        assert_eq!(place.words, "Blue Coffee");
        seek.close();
        assert_eq!(seek.lines(true).len(), 2);
    }

    #[test]
    fn places_are_sorted_by_what_they_are_for_and_how_far_off() {
        let signs = signs();
        let sorted = by_sort(signs.iter(), here());
        let words: Vec<&str> = sorted.iter().map(|it| it.0).collect();
        assert_eq!(words, ["Food and drink", "Gas stations"]);
        let eating: Vec<&str> = (sorted[0].1.iter().map(|it| it.0.words.as_str())).collect();
        assert_eq!(eating, ["Blue Coffee", "Ocean Grill"]);
    }
}
