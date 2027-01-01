//! Building places in the game: putting things and people down, moving them, trying the place
//! out, keeping it and passing it on.
//!
//! What is built is a mod of places and people ([`Layout`]), and stands in the world as it is
//! built: whatever changes is asked of the server with a [`PlaceAsk`]. In a world of the
//! player's own the places they want there are put up again each time they play. Here are the
//! lists there are to choose from, what the controls do to what is held, and what is asked of
//! others for it, as [`Deed`]s. The camera and what is drawn are the viewer's.

mod aim;
mod own;
mod shelf;

pub(crate) use aim::{Site, foot_of, shape_of};
pub(crate) use own::{Own, added_of, boxes_of, meets, put_of, wall_box, without};

use crate::PlaceUp;
use crate::play::digit;
use crate::settings::Language;
use aim::{Blocks, REACH_M, goes, meet, out_of};
use ow_built::{Added, GeoPoint, MapThing, Shell, TakenKind};
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_mods::{
    Content, Does, KitModel, KitTheme, LONGEST_LINE, Layout, MOST_LINES, Mod, Put, RAISED_M, SIZED,
    Things, kit,
};
use ow_port_platform::Key;
use ow_session::{PlaceAsk, place_from};
use shelf::{Kept, Shelf, Store};
use std::collections::BTreeMap;
use std::sync::Arc;

/// What a file with a place in it ends with.
pub(crate) const FILE_ENDING: &str = ".mod";
/// How many themes of things are on the first page of them, before the line to the others.
const FIRST_THEMES: usize = 7;
/// How many lines of a longer list are shown at once.
const A_PAGE: usize = 6;
/// How far a thing turns at a time, in degrees, rises, in metres, and grows, as a multiple.
const TURN_DEG: f64 = 15.0;
const LIFT_M: f64 = 0.25;
const GROW: f64 = 1.25;
/// The colours a thing can have in place of its main one, as linear red, green and blue.
const COLORS: [[f32; 3]; 10] = [
    [0.6, 0.02, 0.02],
    [0.75, 0.2, 0.01],
    [0.8, 0.55, 0.03],
    [0.08, 0.4, 0.06],
    [0.02, 0.3, 0.35],
    [0.02, 0.12, 0.6],
    [0.25, 0.05, 0.45],
    [0.8, 0.25, 0.4],
    [0.85, 0.85, 0.82],
    [0.03, 0.03, 0.035],
];
/// How long the last change waits until it is sent, in seconds: in the player's own world, and
/// on a server, which takes one a second.
const SENT_AFTER_S: (f64, f64) = (0.2, 1.1);
/// How long an answer is waited for before a place is asked for again, in seconds, and how
/// often that is done.
const ASKED_AGAIN_S: f64 = 4.0;
const MOST_ASKS: u32 = 3;
/// The names people are given.
const NAMES: [&str; 12] = [
    "rosa", "leo", "mina", "omar", "ivy", "sam", "tala", "hugo", "noor", "eli", "june", "kai",
];
/// What somebody says until the player has them say something else.
const FIRST_LINE: &str = "Hello! Nice to see you here.";

/// How much farther than a wall something of the map may be met that is taken to be before it, in
/// metres.
const AS_FAR_M: f64 = 0.05;
/// How far over the ground something of the map is on top of something, in metres.
const ON_TOP_FROM_M: f64 = 0.05;

/// What a player's choices depend on, beside what is kept here.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Around<'a> {
    /// Whether the world is the player's own, or a server's.
    pub(crate) is_own: bool,
    /// Whether files can be passed on and taken in.
    pub(crate) has_files: bool,
    /// The places that stand in the world.
    pub(crate) up: &'a BTreeMap<u32, PlaceUp>,
    /// What the player goes by.
    pub(crate) name: &'a str,
    /// Where the player is.
    pub(crate) here: Option<Geodetic>,
}

/// What the player is to type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Typing {
    /// A name.
    Name,
    /// Something that somebody says.
    Line,
    /// What a thing to put down is called.
    Thing,
}

/// Something that is done for a choice by others than the list.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Deed {
    /// Ask the server.
    Ask(PlaceAsk),
    /// Give the player a file: its name, and what is in it.
    Give(String, String),
    /// Ask the player for files.
    TakeFiles,
    /// Have the player type something.
    Type(Typing),
    /// Tell the player something.
    Tell(String),
}

/// What is chosen from.
#[derive(Debug, Clone, PartialEq, Default)]
enum Page {
    #[default]
    Main,
    /// What is to be done with the place that is being built.
    Building,
    /// What there is to put down: the themes, the groups of one, and what is in a group.
    Themes,
    /// The themes that the first page of them has no room for, from a number on.
    MoreThemes(usize),
    Theme(usize),
    Group(usize, usize),
    /// The things whose names have the words that were looked for, from a number on.
    Found(Vec<&'static str>, usize),
    /// What came with the place, from a number on.
    Own(usize),
    People,
    /// Somebody, by their number.
    Person(usize),
    /// What is taken away of the map, from a number on.
    Taken(usize),
    /// What the place is called and who gets it.
    Details,
    /// The player's own, from a number on.
    Mine(usize),
    One(String),
    ThrowAway(String),
    /// What stands on the server, from a number on.
    Here(usize),
    OneHere(u32),
}

/// What a line of the list does.
#[derive(Debug, Clone, PartialEq)]
enum Act {
    Go(Page),
    New,
    Fly,
    Walk,
    Hold(&'static str),
    HoldOwn(String),
    HoldSomebody(Does),
    LineUp,
    Undo,
    Redo,
    /// Has the map have something again that was taken away, by its number, or all of it.
    PutBack(Option<usize>),
    Finish,
    Seek,
    Name,
    NamePerson(usize),
    AnotherLook(usize),
    AnotherWay(usize),
    AddLine(usize),
    DropLines(usize),
    Change(String),
    PutUp(String, bool),
    TakeDown(u32),
    ShareFile(String),
    ThrowAway(String),
    Copy(u32),
    TakeFiles,
}

/// What is being typed for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TypedFor {
    Title,
    Thing,
    Name(usize),
    Line(usize),
}

/// Something in the player's hands.
#[derive(Debug, Clone, PartialEq)]
struct Held {
    put: Put,
    /// Which thing of the place it is, or something new.
    from: Option<usize>,
    /// How far it is over what is under it, in metres.
    lift_m: f64,
    /// Whether it is aimed at somewhere it can go.
    is_somewhere: bool,
    /// What says that the map is without it, if it was the map's until now.
    takes: Option<Put>,
    /// A building as it stands on the ground where it is held, with how high its foot is there,
    /// in metres above the ellipsoid.
    grounded: Option<(Arc<Shell>, f64)>,
}

impl Held {
    fn new(put: Put, from: Option<usize>) -> Self {
        Self {
            put,
            from,
            lift_m: 0.0,
            is_somewhere: from.is_some(),
            takes: None,
            grounded: None,
        }
    }

    /// Has something like what the map has stand `raised_m` over the ground where it is held.
    fn ground(&mut self, raised_m: f64, ground_m: aim::GroundM<'_>) {
        let Content::Map { thing, base_m } = &mut self.put.content else {
            return;
        };
        self.put.raised_m = 0.0;
        self.grounded = None;
        let (north, east) = self.put.at_deg;
        let height_m = ground_m(north.to_radians(), east.to_radians());
        let Some(height_m) = height_m.map(|height_m| height_m + raised_m) else {
            self.is_somewhere = false;
            return;
        };
        let mut foot_m = height_m;
        if let MapThing::Building(shell) = thing {
            // On a roof it stands on that alone.
            let under = |at: GeoPoint| {
                if raised_m > ON_TOP_FROM_M {
                    return Some(height_m);
                }
                ground_m(at.latitude_deg.to_radians(), at.longitude_deg.to_radians())
            };
            let turned_rad = self.put.facing_deg.to_radians();
            match shell.on_ground(GeoPoint::new(east, north), turned_rad, &under) {
                Some((shell, on_m)) => {
                    foot_m = on_m;
                    self.grounded = Some((Arc::new(shell), on_m + self.lift_m));
                }
                None => self.is_somewhere = false,
            }
        }
        *base_m = foot_m + self.lift_m;
    }

    /// It as it is put down.
    fn put_down(&self) -> Put {
        let mut put = self.put.clone();
        if let (Content::Map { thing, base_m }, Some((shell, foot_m))) =
            (&mut put.content, &self.grounded)
        {
            (*thing, *base_m) = (MapThing::Building(Arc::clone(shell)), *foot_m);
        }
        put
    }
}

/// The place that is being built.
#[derive(Debug)]
struct Work {
    layout: Layout,
    /// The identifier it is kept under, once it is.
    kept_as: Option<String>,
    /// Those it had before it was given another name.
    earlier: Vec<String>,
    held: Option<Held>,
    lines_up: bool,
    /// Which way the last thing looked, in degrees.
    facing_deg: Option<f64>,
    /// What is under the aim, when nothing is held.
    aimed: Option<usize>,
    /// What of the map's own is, when nothing of the place is.
    aimed_own: Option<Own>,
    blocks: Blocks,
    /// Whether anything has moved since `blocks` were made.
    is_moved: bool,
    /// How many people it has had, which gives the next their name and looks.
    people: u32,
}

/// What was asked of the server for a place.
#[derive(Debug, Clone, PartialEq)]
struct Asked {
    text: String,
    times: u32,
    at_s: f64,
}

/// A player's places, and the one they are building.
#[derive(Debug, Default)]
pub(crate) struct Builder {
    work: Option<Work>,
    /// What was put down last, until the camera has come out of it.
    put_down: Option<Put>,
    /// Whether the player is at the camera, and not walking about.
    is_flying: bool,
    /// The player's places, once they have been looked for.
    shelf: Option<Shelf>,
    page: Option<Page>,
    hint: String,
    typed_for: Option<TypedFor>,
    /// Whether files that come are for this.
    awaits_files: bool,
    /// What was last asked for, by the identifier of the place.
    asked: BTreeMap<String, Asked>,
    /// When the taking down of a place was last asked for, in seconds, by its number.
    asked_down_s: BTreeMap<u32, f64>,
    /// How long the player has played, in seconds, and when something may be asked for again.
    now_s: f64,
    asks_from_s: f64,
    /// Whether something was put down since that was last asked, or taken up or away, if
    /// either, and whether it is a building.
    touched: Option<(bool, bool)>,
}

/// Whether something is a building of the map, or says that one is taken away.
fn is_a_building(put: &Put) -> bool {
    matches!(
        put.content,
        Content::Without(TakenKind::Building)
            | Content::Map {
                thing: MapThing::Building(..),
                ..
            }
    )
}

fn count(many: usize, one: &str, more: &str) -> String {
    if many == 1 {
        format!("1 {one}")
    } else {
        format!("{many} {more}")
    }
}

/// How many things and people a place has, and how much it takes away of the map.
fn holds((things, people, taken): (usize, usize, usize)) -> String {
    let mut words = count(things, "thing", "things");
    if people > 0 {
        words.push_str(&format!(", {}", count(people, "person", "people")));
    }
    if taken > 0 {
        words.push_str(&format!(", {taken} taken from the map"));
    }
    words
}

fn holds_of(place: &Mod) -> String {
    holds(many_of(&place.things))
}

fn many_of(things: &Things) -> (usize, usize, usize) {
    let map = &things.map;
    (
        things.places.len() + map.added.len(),
        things.people.len(),
        map.taken.len(),
    )
}

/// Things and people of a layout and what it takes away of the map, in numbers.
fn many(layout: &Layout) -> (usize, usize, usize) {
    let mut many = (0, 0, 0);
    for put in layout.puts() {
        match put.content {
            Content::Thing(_) | Content::Map { .. } => many.0 += 1,
            Content::Person { .. } => many.1 += 1,
            Content::Without(_) => many.2 += 1,
        }
    }
    many
}

/// Words with a capital.
pub(crate) fn capital(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

/// What a thing is called for the player.
fn thing_words(layout: &Layout, content: &Content) -> String {
    match content {
        Content::Thing(word) => (kit().iter().flat_map(KitTheme::models))
            .find(|model| model.word == word && layout.is_of_kit(word))
            .map_or_else(|| word.clone(), |model| model.about.to_owned()),
        Content::Person { name, .. } => shown_name(name),
        Content::Without(kind) => capital(kind.name()),
        Content::Map { thing, .. } => capital(thing.name()),
    }
}

/// A name with a capital.
fn shown_name(name: &str) -> String {
    capital(name).replace('-', " ")
}

fn does_words(does: Does) -> &'static str {
    match does {
        Does::Stands => "Somebody who stands",
        Does::Sits => "Somebody who sits",
        Does::Dances => "Somebody who dances",
        Does::Plays => "Somebody who plays the guitar",
    }
}

/// The words of a text in small letters without accents, as they are compared.
fn plain_words(text: &str) -> Vec<String> {
    let plain = |letter: char| match letter {
        'á' | 'à' | 'â' => 'a',
        'é' | 'è' | 'ê' => 'e',
        'í' | 'ï' => 'i',
        'ó' | 'ô' | 'ö' => 'o',
        'ú' | 'ü' => 'u',
        'ñ' => 'n',
        'أ' | 'إ' | 'آ' => 'ا',
        'ة' => 'ه',
        'ى' => 'ي',
        other => other,
    };
    let text: String = text.to_lowercase().chars().map(plain).collect();
    let words = text.split(|letter: char| !letter.is_alphanumeric());
    words
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The things of the kit that are called by the words a player typed, in their language or in
/// English: each word has to begin one of the name. What else is in a group that is called so
/// comes after them. When there is neither, it is enough that each word is in one of the name.
fn found(words: &str, language: Language) -> Vec<&'static str> {
    let asked = plain_words(words);
    if asked.is_empty() {
        return Vec::new();
    }
    let has = |text: &str, fits: fn(&str, &str) -> bool| {
        [text.to_owned(), language.line(text)].iter().any(|text| {
            let words = plain_words(text);
            (asked.iter()).all(|asked| words.iter().any(|word| fits(word, asked)))
        })
    };
    let called = |fits: fn(&str, &str) -> bool| -> Vec<&'static str> {
        let models = kit().iter().flat_map(KitTheme::models);
        (models.filter(|model| has(model.about, fits)))
            .map(|model| model.word)
            .collect()
    };
    let mut found = called(|word, asked| word.starts_with(asked));
    let groups = kit().iter().flat_map(|theme| &theme.groups);
    for group in groups.filter(|group| has(group.title, |word, asked| word.starts_with(asked))) {
        for model in &group.models {
            if !found.contains(&model.word) {
                found.push(model.word);
            }
        }
    }
    if found.is_empty() {
        found = called(|word, asked| word.contains(asked));
    }
    found
}

/// The lines of a longer list from a number on, with one to go on from there.
fn paged<T>(
    all: &[T],
    from: usize,
    offer: impl Fn(&T) -> (String, Act),
    page: impl Fn(usize) -> Page,
) -> Vec<(String, Act)> {
    let mut offers: Vec<_> = all.iter().skip(from).take(A_PAGE).map(offer).collect();
    if all.len() > from + A_PAGE {
        offers.push(("More".to_owned(), Act::Go(page(from + A_PAGE))));
    } else if from > 0 {
        offers.push(("Back to the first".to_owned(), Act::Go(page(0))));
    }
    offers
}

impl Work {
    fn new(layout: Layout, kept_as: Option<String>) -> Self {
        let people = many(&layout).1 as u32;
        Self {
            layout,
            kept_as,
            earlier: Vec::new(),
            held: None,
            lines_up: true,
            facing_deg: None,
            aimed: None,
            aimed_own: None,
            blocks: Blocks::default(),
            is_moved: true,
            people,
        }
    }

    /// The place as others see it: without what is in the player's hands.
    fn seen(&self) -> Layout {
        let from = self.held.as_ref().and_then(|held| held.from);
        let mut seen = self.layout.without(from);
        let takes = self.held.as_ref().and_then(|held| held.takes.clone());
        // What is too much for the place is told of when it is put down.
        let _ = seen.add_all(takes);
        seen
    }

    /// Takes something new in hand, which looks at whoever looks so.
    fn hold(&mut self, content: Content, looks_deg: f64) {
        let toward = ((looks_deg + 180.0) / TURN_DEG).round() * TURN_DEG;
        let mut puts = self.layout.puts().iter();
        let first = puts.find(|put| self.lines_up && !put.content.is_of_map());
        // In line with the first of them, the quarter that comes nearest.
        let toward = first.map_or(toward, |first| {
            let quarters = ((toward - first.facing_deg) / 90.0).round();
            first.facing_deg + quarters * 90.0
        });
        let put = Put {
            content,
            at_deg: (0.0, 0.0),
            facing_deg: self.facing_deg.unwrap_or(toward).rem_euclid(360.0),
            raised_m: 0.0,
            sized: 1.0,
            color: None,
        };
        self.held = Some(Held::new(put, None));
        self.is_moved = true;
    }

    /// Somebody new who does this.
    fn somebody(&mut self, does: Does) -> Content {
        let number = self.people;
        self.people += 1;
        let name = NAMES[number as usize % NAMES.len()];
        Content::Person {
            name: self.layout.free_name(name),
            does,
            looks: number.wrapping_mul(7).wrapping_add(3),
            says: vec![FIRST_LINE.to_owned()],
        }
    }

    /// Changes somebody.
    fn change_person(&mut self, number: usize, change: impl FnOnce(&mut Content)) {
        if let Some(mut put) = self.layout.puts().get(number).cloned() {
            change(&mut put.content);
            // Somebody else in their place takes no more room.
            let _ = self.layout.replace(number, put);
        }
    }
}

impl Builder {
    /// Whether a place is being built.
    pub(crate) fn is_building(&self) -> bool {
        self.work.is_some()
    }

    /// Whether the player builds at the camera just now.
    pub(crate) fn is_flying(&self) -> bool {
        self.is_flying && self.work.is_some()
    }

    /// Whether a list is open.
    pub(crate) fn is_open(&self) -> bool {
        self.page.is_some()
    }

    /// Opens the list.
    pub(crate) fn open(&mut self) {
        self.hint.clear();
        self.page = Some(if self.is_building() {
            Page::Building
        } else {
            Page::Main
        });
    }

    /// Whether the player walks about, as when they left the camera or the world is gone.
    pub(crate) fn land(&mut self) {
        self.is_flying = false;
        self.page = None;
        if let Some(work) = &mut self.work {
            work.held = None;
            work.is_moved = true;
        }
    }

    fn shelf(&mut self, store: Store<'_>) -> &mut Shelf {
        self.shelf.get_or_insert_with(|| Shelf::open(store))
    }

    fn mine(&self) -> &[Kept] {
        self.shelf.as_ref().map_or(&[], |shelf| &shelf.places)
    }

    /// Keeps what is being built as it is now, if anything is there.
    fn keep(&mut self, mut store: Store<'_>) -> Result<(), String> {
        let Some(work) = &self.work else {
            return Ok(());
        };
        if work.layout.puts().is_empty() && work.kept_as.is_none() {
            return Ok(());
        }
        let place = place_from(&work.layout.to_text())?;
        let (id, before) = (place.id.clone(), work.kept_as.clone());
        let shelf = self.shelf(store.as_deref_mut());
        let up = before.as_ref().and_then(|id| shelf.get(id));
        let up = up.is_none_or(|kept| kept.up);
        if let Some(before) = before.filter(|before| *before != id) {
            shelf.throw_away(&before, store.as_deref_mut());
        }
        if !shelf.put(Kept { place, up }, store) {
            return Err("You have as many places as can be kept: throw one away first".to_owned());
        }
        if let Some(work) = &mut self.work {
            work.earlier.retain(|earlier| *earlier != id);
            let before = work.kept_as.replace(id.clone());
            work.earlier.extend(before.filter(|before| *before != id));
        }
        Ok(())
    }

    /// Does what follows from a change of what is being built.
    fn changed(&mut self, store: Store<'_>) {
        if let Some(work) = &mut self.work {
            work.is_moved = true;
        }
        if let Err(problem) = self.keep(store) {
            self.hint = problem;
        }
    }

    /// A title that none of the player's places has yet.
    fn free_title(&self, wanted: &str) -> String {
        let is_free = |title: &str| {
            let id = Layout::new(title, "").id();
            self.mine().iter().all(|kept| kept.place.id != id)
        };
        if is_free(wanted) {
            return wanted.to_owned();
        }
        // Room for the number at its end.
        let short: String = wanted.chars().take(ow_mods::LONGEST_TITLE - 4).collect();
        (2..=shelf::MOST + 2)
            .map(|number| format!("{short} {number}"))
            .find(|title| is_free(title))
            .unwrap_or(short)
    }

    /// Asks the server for what is to stand and does not yet, for as long as `elapsed_s`
    /// seconds have gone by since the last time.
    pub(crate) fn follow(
        &mut self,
        around: &Around<'_>,
        elapsed_s: f64,
        store: Store<'_>,
    ) -> Vec<Deed> {
        self.shelf(store);
        self.now_s += elapsed_s.max(0.0);
        if self.now_s < self.asks_from_s {
            return Vec::new();
        }
        let ask = self.wanted(around);
        if let Some(ask) = &ask {
            let (own_s, shared_s) = SENT_AFTER_S;
            self.asks_from_s = self.now_s + if around.is_own { own_s } else { shared_s };
            if let PlaceAsk::TakeDown(number) = ask {
                self.asked_down_s.insert(*number, self.now_s);
            }
            if let PlaceAsk::Put(text) = ask {
                let id = text.lines().next().unwrap_or_default();
                let id = id.trim_start_matches("mod ").to_owned();
                let asked = self.asked.entry(id).or_insert(Asked {
                    text: String::new(),
                    times: 0,
                    at_s: 0.0,
                });
                if asked.text != *text {
                    asked.text.clone_from(text);
                    asked.times = 0;
                }
                asked.times += 1;
                asked.at_s = self.now_s;
            }
        }
        ask.map(Deed::Ask).into_iter().collect()
    }

    /// Whether a place still has to be asked for, given which of its things are up.
    fn is_due(&self, place: &Mod, around: &Around<'_>) -> bool {
        let stands = around.up.values().any(|up| {
            up.put.own
                && up.put.shown.id == place.id
                && up.put.shown.title == place.title
                && up.put.shown.things_text == place.things_text
        });
        if stands {
            return false;
        }
        self.asked.get(&place.id).is_none_or(|asked| {
            asked.text != place.text
                || (asked.times < MOST_ASKS && self.now_s >= asked.at_s + ASKED_AGAIN_S)
        })
    }

    /// Whether the taking down of a place still has to be asked for.
    fn is_down_due(&self, number: u32) -> bool {
        let asked_s = self.asked_down_s.get(&number);
        asked_s.is_none_or(|asked_s| self.now_s >= asked_s + ASKED_AGAIN_S)
    }

    /// The next thing to ask the server for.
    fn wanted(&self, around: &Around<'_>) -> Option<PlaceAsk> {
        // What is being built is seen without what is in the player's hands.
        let work = self.work.as_ref();
        let kept_as = work.and_then(|work| work.kept_as.as_deref());
        if let Some(work) = work.filter(|_| kept_as.is_some()) {
            let named_before = around.up.values().find(|up| {
                up.put.own
                    && up.put.by == around.name
                    && work.earlier.contains(&up.put.shown.id)
                    && self.is_down_due(up.put.number)
            });
            if let Some(before) = named_before {
                return Some(PlaceAsk::TakeDown(before.put.number));
            }
            let place = place_from(&work.seen().to_text()).ok()?;
            if self.is_due(&place, around) {
                return Some(PlaceAsk::Put(place.text));
            }
        }
        if !around.is_own {
            return None;
        }
        // The player's own world has the places in it that they want there, and no others.
        let mine = || self.mine().iter().filter(|kept| kept.up);
        let gone = around.up.values().find(|up| {
            let id = &up.put.shown.id;
            up.put.own
                && Some(id.as_str()) != kept_as
                && mine().all(|kept| kept.place.id != *id)
                && self.is_down_due(up.put.number)
        });
        if let Some(gone) = gone {
            return Some(PlaceAsk::TakeDown(gone.put.number));
        }
        mine()
            .filter(|kept| Some(kept.place.id.as_str()) != kept_as)
            .find(|kept| self.is_due(&kept.place, around))
            .map(|kept| PlaceAsk::Put(kept.place.text.clone()))
    }

    /// Has the camera look somewhere: `eye` is in Earth-centred metres and `along` one metre
    /// long, or `None` where nothing is aimed at. What is held goes there.
    pub(crate) fn look(&mut self, eye: DVec3, along: Option<DVec3>, site: &Site<'_>) {
        let ground_m = site.ground_m;
        let Some(work) = &mut self.work else {
            return;
        };
        let from = work.held.as_ref().and_then(|held| held.from);
        if work.is_moved {
            work.blocks = Blocks::of(&work.layout, from, ground_m);
            // Until the ground is known under all of it.
            work.is_moved =
                !(work.layout.puts().iter()).all(|put| foot_of(put, ground_m).is_some());
        }
        let is_holding = work.held.is_some();
        let met = along.and_then(|along| meet(eye, along, &work.blocks, site, is_holding));
        work.aimed_own = None;
        let Some(held) = &mut work.held else {
            work.aimed = met.and_then(|met| met.item);
            let before_m = match met {
                Some(met) if met.item.is_some() => met.far_m,
                Some(met) => met.far_m + AS_FAR_M,
                None => REACH_M,
            };
            let own = along.and_then(|along| (site.own)(eye, along, before_m));
            if own.is_some() {
                (work.aimed, work.aimed_own) = (None, own);
            }
            return;
        };
        work.aimed = None;
        let place =
            met.and_then(|met| goes(&met, &held.put, &work.layout, from, work.lines_up, ground_m));
        held.is_somewhere = place.is_some();
        if let Some((at_deg, raised_m)) = place {
            held.put.at_deg = at_deg;
            if held.put.content.is_of_map() {
                held.lift_m = held.lift_m.clamp(RAISED_M.0, RAISED_M.1);
                held.ground(raised_m, ground_m);
            } else {
                held.put.raised_m = (raised_m + held.lift_m).clamp(RAISED_M.0, RAISED_M.1);
            }
        }
    }

    /// Where the camera goes if what was just put down stands around it: `back` is one metre
    /// away from where it looks. `None` if it can stay.
    pub(crate) fn way_out(&mut self, eye: DVec3, back: DVec3, site: &Site<'_>) -> Option<DVec3> {
        let put = self.put_down.take()?;
        out_of(&self.work.as_ref()?.layout, &put, eye, back, site.ground_m)
    }

    /// What is drawn that the server does not have in the world: what the player holds, and
    /// with false what they have put down that is not up yet. `stands` says whether something
    /// like what the map has is.
    pub(crate) fn drawn(
        &self,
        around: &Around<'_>,
        stands: &dyn Fn(&Added) -> bool,
    ) -> Vec<(Put, bool)> {
        let Some(work) = self.work.as_ref().filter(|_| self.is_flying()) else {
            return Vec::new();
        };
        let mut drawn = Vec::new();
        let held = work.held.as_ref();
        if let Some(held) = held.filter(|held| held.is_somewhere) {
            drawn.push((held.put.clone(), true));
        }
        let up = around
            .up
            .values()
            .find(|up| up.put.own && work.kept_as.as_deref() == Some(up.put.shown.id.as_str()));
        let from = held.and_then(|held| held.from);
        let there = |put: &Put| {
            if put.content.is_of_map() {
                return added_of(put).is_none_or(|added| stands(&added));
            }
            let Some(up) = up else {
                return false;
            };
            let things = &up.put.shown.things;
            match &put.content {
                Content::Thing(word) => {
                    let place = things.places.iter().position(|it| {
                        it.at_deg == put.at_deg
                            && it.word == *word
                            && it.facing_deg == put.facing_deg
                            && it.raised_m == put.raised_m
                            && it.sized == put.sized
                            && it.color == put.color
                    });
                    place.is_some_and(|at| up.feet.contains_key(&(at as u32)))
                }
                Content::Person { name, .. } => things
                    .people
                    .iter()
                    .any(|it| it.name == *name && it.at_deg == put.at_deg),
                Content::Without(_) | Content::Map { .. } => true,
            }
        };
        let puts = work.layout.puts().iter().enumerate();
        drawn.extend(
            puts.filter(|(number, put)| Some(*number) != from && !there(put))
                .map(|(_, put)| (put.clone(), false)),
        );
        drawn
    }

    /// The thing under the aim, to be marked.
    pub(crate) fn aimed(&self) -> Option<&Put> {
        let work = self.work.as_ref()?;
        work.layout.puts().get(work.aimed?)
    }

    /// What of the map's own is under the aim, to be marked.
    pub(crate) fn aimed_own(&self) -> Option<&Own> {
        self.work.as_ref()?.aimed_own.as_ref()
    }

    /// Whether what is held or aimed at is like what the map has, which keeps its size and its
    /// colour, and whether it can only be taken away.
    pub(crate) fn is_of_map(&self) -> (bool, bool) {
        let held = self.work.as_ref().and_then(|work| work.held.as_ref());
        let put = held.map(|held| &held.put).or(self.aimed());
        let own = self.aimed_own();
        (
            own.is_some() || put.is_some_and(|put| put.content.is_of_map()),
            own.is_some_and(|own| own.put.is_none()),
        )
    }

    /// What is being built.
    pub(crate) fn layout(&self) -> Option<&Layout> {
        self.work.as_ref().map(|work| &work.layout)
    }

    /// What there is to say of what is held or aimed at, and what of the place.
    pub(crate) fn words(&self) -> (String, String) {
        let Some(work) = &self.work else {
            return (String::new(), String::new());
        };
        let of = |put: &Put| {
            let mut words = thing_words(&work.layout, &put.content);
            if put.sized != 1.0 {
                words.push_str(&format!(", {:.0}%", put.sized * 100.0));
            }
            if put.raised_m != 0.0 {
                words.push_str(&format!(", {:.2} m up", put.raised_m));
            }
            words
        };
        let what = match (&work.held, self.aimed()) {
            (Some(held), _) => of(&held.put),
            (None, Some(put)) => of(put),
            (None, None) => (self.aimed_own()).map_or_else(String::new, |own| capital(own.name)),
        };
        let place = format!("{}: {}", work.layout.title, holds(many(&work.layout)));
        (what, place)
    }

    /// Whether something is in the player's hands.
    pub(crate) fn is_holding(&self) -> bool {
        self.work.as_ref().is_some_and(|work| work.held.is_some())
    }

    /// Whether what is held or aimed at is somebody.
    pub(crate) fn is_somebody(&self) -> bool {
        let held = self.work.as_ref().and_then(|work| work.held.as_ref());
        let put = held.map(|held| &held.put).or(self.aimed());
        put.is_some_and(|put| matches!(put.content, Content::Person { .. }))
    }

    /// Whether something was put down since this was last asked, or taken up or away, and
    /// whether it is a building; `None` for neither.
    pub(crate) fn take_touched(&mut self) -> Option<(bool, bool)> {
        self.touched.take()
    }

    /// Puts down what is held where it is aimed, or takes in hand what is aimed at.
    fn put_or_take(&mut self, store: Store<'_>) -> Result<(), String> {
        let Some(work) = &mut self.work else {
            return Ok(());
        };
        let Some(held) = work.held.take() else {
            if let Some(own) = work.aimed_own.take() {
                let Some(put) = own.put.clone() else {
                    let words = format!("A {} can be taken away, but not moved", own.name);
                    work.aimed_own = Some(own);
                    return Err(words);
                };
                self.touched = Some((false, is_a_building(&put)));
                let mut held = Held::new(put, None);
                (held.is_somewhere, held.takes) = (true, Some(own.without));
                work.held = Some(held);
                work.is_moved = true;
                return Ok(());
            }
            let Some(put) = work.aimed.and_then(|at| work.layout.puts().get(at)) else {
                return Err("There is nothing to take there".to_owned());
            };
            work.held = Some(Held::new(put.clone(), work.aimed));
            work.aimed = None;
            work.is_moved = true;
            self.touched = Some((false, is_a_building(put)));
            return Ok(());
        };
        if !held.is_somewhere {
            work.held = Some(held);
            return Err("Look at the ground, or at something of the place, near by".to_owned());
        }
        let put = held.put_down();
        if !put.content.is_of_map() {
            work.facing_deg = Some(put.facing_deg);
        }
        self.put_down = Some(put.clone());
        let is_large = is_a_building(&put);
        let done = match held.from {
            Some(number) => work.layout.replace(number, put),
            // What was the map's is gone there and put down here in one step.
            None => work
                .layout
                .add_all(held.takes.clone().into_iter().chain([put])),
        };
        if let Err(error) = done {
            work.held = Some(held);
            return Err(error.words().to_owned());
        }
        // Of what is new there is another one to put down; of people there is one of each.
        let is_new = held.from.is_none() && held.takes.is_none();
        if is_new && !matches!(held.put.content, Content::Person { .. }) {
            work.held = Some(held);
        }
        self.touched = Some((true, is_large));
        self.changed(store);
        Ok(())
    }

    /// Changes what is held, or what is aimed at where it stands.
    fn alter(&mut self, change: impl FnOnce(&mut Put, &mut f64), store: Store<'_>) -> Vec<Deed> {
        let (is_of_map, is_holding) = (self.is_of_map().0, self.is_holding());
        let Some(work) = &mut self.work else {
            return Vec::new();
        };
        if is_of_map && !is_holding {
            // It has to find its feet on the ground anew.
            return vec![Deed::Tell("Take it in your hands first".to_owned())];
        }
        if let Some(held) = &mut work.held {
            change(&mut held.put, &mut held.lift_m);
            held.put.facing_deg = held.put.facing_deg.rem_euclid(360.0);
            return Vec::new();
        }
        let Some((number, put)) = work
            .aimed
            .and_then(|number| Some((number, work.layout.puts().get(number)?)))
        else {
            return Vec::new();
        };
        let mut put = put.clone();
        let mut lift_m = 0.0;
        change(&mut put, &mut lift_m);
        put.raised_m += lift_m;
        // What is larger has as many pieces.
        let _ = work.layout.replace(number, put);
        self.changed(store);
        Vec::new()
    }

    /// Takes a key pressed at the camera while no list is open.
    pub(crate) fn tool(&mut self, key: Key, mut store: Store<'_>) -> Vec<Deed> {
        self.hint.clear();
        let grow = |by: f64| {
            move |put: &mut Put, _: &mut f64| {
                put.sized = (put.sized * by).clamp(SIZED.0, SIZED.1);
                // Back to its own size exactly.
                if (put.sized - 1.0).abs() < 0.05 {
                    put.sized = 1.0;
                }
            }
        };
        let turn = |by: f64| move |put: &mut Put, _: &mut f64| put.facing_deg += by;
        let lift = |by: f64| move |_: &mut Put, lift_m: &mut f64| *lift_m += by;
        let is_look = matches!(key, Key::Period | Key::Comma | Key::G);
        if is_look && self.is_of_map().0 {
            let words = "What the map has keeps its size and its colours";
            return vec![Deed::Tell(words.to_owned())];
        }
        match key {
            Key::Space | Key::Enter => {
                if let Err(problem) = self.put_or_take(store) {
                    return vec![Deed::Tell(problem)];
                }
            }
            Key::R => return self.alter(turn(TURN_DEG), store),
            Key::X => return self.alter(turn(-TURN_DEG), store),
            Key::I => return self.alter(lift(LIFT_M), store),
            Key::B => return self.alter(lift(-LIFT_M), store),
            Key::Period => return self.alter(grow(GROW), store),
            Key::Comma => return self.alter(grow(1.0 / GROW), store),
            Key::G => {
                let somebody = self.work.as_ref().and_then(|work| {
                    let aimed = work.aimed.filter(|_| work.held.is_none())?;
                    let put = work.layout.puts().get(aimed)?;
                    matches!(put.content, Content::Person { .. }).then_some(aimed)
                });
                if let Some(number) = somebody {
                    self.page = Some(Page::Person(number));
                    return Vec::new();
                }
                return self.alter(
                    |put, _| {
                        let now = COLORS.iter().position(|color| Some(*color) == put.color);
                        let next = now.map_or(0, |now| now + 1);
                        put.color = COLORS.get(next).copied();
                    },
                    store,
                );
            }
            Key::V => {
                let Some(work) = &mut self.work else {
                    return Vec::new();
                };
                if work.held.is_some() {
                    return self.remove(store);
                }
                // Of a fence there is no other, and on a gamepad this is what takes away too.
                if work.aimed_own.as_ref().is_some_and(|own| own.put.is_none()) {
                    return self.remove(store);
                }
                let own = work.aimed_own.take();
                let aimed = work
                    .aimed
                    .and_then(|at| work.layout.puts().get(at))
                    .cloned();
                if let Some(mut put) = own.and_then(|own| own.put).or(aimed) {
                    if let Content::Person { name, .. } = &mut put.content {
                        *name = work.layout.free_name(name.trim_end_matches(|letter: char| {
                            letter == '-' || letter.is_ascii_digit()
                        }));
                    }
                    work.held = Some(Held::new(put, None));
                }
            }
            Key::Backspace => return self.remove(store),
            Key::C => {
                if let Some(work) = &mut self.work {
                    work.held = None;
                    work.is_moved = true;
                }
            }
            Key::Z => return self.step_back(true, store.as_deref_mut()),
            Key::Y => return self.step_back(false, store),
            Key::F => {
                self.page = Some(Page::Themes);
            }
            Key::Escape | Key::U => {
                // First what is held goes back.
                let had = self.work.as_mut().and_then(|work| work.held.take());
                if had.is_some() {
                    if let Some(work) = &mut self.work {
                        work.is_moved = true;
                    }
                } else {
                    self.open();
                }
            }
            _ => {}
        }
        Vec::new()
    }

    /// Takes away what is held, or what is aimed at.
    fn remove(&mut self, store: Store<'_>) -> Vec<Deed> {
        let Some(work) = &mut self.work else {
            return Vec::new();
        };
        let own = work.aimed_own.take().map(|own| own.without);
        let (number, takes) = match work.held.take() {
            Some(held) => (held.from, held.takes),
            None => (work.aimed.take(), own),
        };
        if let Some(takes) = takes {
            let is_large = is_a_building(&takes);
            if let Err(error) = work.layout.add(takes) {
                return vec![Deed::Tell(error.words().to_owned())];
            }
            self.touched = Some((false, is_large));
            self.changed(store);
            return Vec::new();
        }
        if let Some(number) = number {
            let put = work.layout.puts().get(number);
            let is_large = put.is_some_and(is_a_building);
            work.layout.take_away(number);
            self.touched = Some((false, is_large));
            self.changed(store);
        }
        Vec::new()
    }

    /// Takes the last step back, or takes it again.
    fn step_back(&mut self, back: bool, store: Store<'_>) -> Vec<Deed> {
        let Some(work) = &mut self.work else {
            return Vec::new();
        };
        (work.held, work.aimed, work.aimed_own) = (None, None, None);
        let had = if back {
            work.layout.undo()
        } else {
            work.layout.redo()
        };
        if !had {
            let words = if back {
                "There is nothing to take back"
            } else {
                "There is nothing to do again"
            };
            return vec![Deed::Tell(words.to_owned())];
        }
        self.touched = Some((false, false));
        self.changed(store);
        Vec::new()
    }

    /// What there is to choose on a page, each with what it does.
    fn offers(&self, page: &Page, around: &Around<'_>) -> Vec<(String, Act)> {
        let mut offers = Vec::new();
        let mut offer = |words: String, act: Act| offers.push((words, act));
        match page {
            Page::Main => {
                offer("Build a place here".to_owned(), Act::New);
                if !self.mine().is_empty() {
                    offer(
                        format!("Your places: {}", self.mine().len()),
                        Act::Go(Page::Mine(0)),
                    );
                }
                if !around.is_own {
                    offer(
                        format!("Places on this server: {}", around.up.len()),
                        Act::Go(Page::Here(0)),
                    );
                }
                if around.has_files {
                    offer("Take in a place from a file".to_owned(), Act::TakeFiles);
                }
            }
            Page::Building => {
                let Some(work) = &self.work else {
                    return offers;
                };
                if self.is_flying {
                    offer("Things to put down".to_owned(), Act::Go(Page::Themes));
                    // A list has nine lines, and this one can be full.
                    let words = if work.layout.own_models().next().is_some() {
                        "People, and what came with this place"
                    } else {
                        "People"
                    };
                    offer(words.to_owned(), Act::Go(Page::People));
                    offer(
                        if work.lines_up {
                            "Things line up: yes".to_owned()
                        } else {
                            "Things line up: no".to_owned()
                        },
                        Act::LineUp,
                    );
                    offer("Take back the last step".to_owned(), Act::Undo);
                    offer("Do it again".to_owned(), Act::Redo);
                    let taken = many(&work.layout).2;
                    if taken > 0 {
                        offer(
                            format!("Taken from the map: {taken}"),
                            Act::Go(Page::Taken(0)),
                        );
                    }
                    offer("Walk about in it".to_owned(), Act::Walk);
                } else {
                    offer("Go on building".to_owned(), Act::Fly);
                }
                offer("Name it and share it".to_owned(), Act::Go(Page::Details));
                offer("Keep it and stop building".to_owned(), Act::Finish);
            }
            Page::Themes => {
                for (number, theme) in kit().iter().enumerate().take(FIRST_THEMES) {
                    offer(theme.title.to_owned(), Act::Go(Page::Theme(number)));
                }
                offer(
                    "More kinds of things".to_owned(),
                    Act::Go(Page::MoreThemes(0)),
                );
                offer("Look for a thing by its name".to_owned(), Act::Seek);
            }
            Page::MoreThemes(from) => {
                let more: Vec<_> = kit().iter().enumerate().skip(FIRST_THEMES).collect();
                let line = |(number, theme): &(usize, &KitTheme)| {
                    (theme.title.to_owned(), Act::Go(Page::Theme(*number)))
                };
                offers = paged(&more, *from, line, Page::MoreThemes);
            }
            Page::Found(words, from) => {
                let all = kit().iter().flat_map(KitTheme::models);
                let found: Vec<_> = all.filter(|model| words.contains(&model.word)).collect();
                let line = |model: &&KitModel| (model.about.to_owned(), Act::Hold(model.word));
                let on = |from| Page::Found(words.clone(), from);
                offers = paged(&found, *from, line, on);
            }
            Page::Theme(number) => {
                let groups = kit().get(*number).map_or(&[][..], |theme| &theme.groups);
                for (group, it) in groups.iter().enumerate() {
                    offer(it.title.to_owned(), Act::Go(Page::Group(*number, group)));
                }
            }
            Page::Group(theme, group) => {
                let group = kit().get(*theme).and_then(|theme| theme.groups.get(*group));
                for model in group.map_or(&[][..], |group| &group.models) {
                    offer(model.about.to_owned(), Act::Hold(model.word));
                }
            }
            Page::Own(from) => {
                let own = self.layout().into_iter().flat_map(Layout::own_models);
                let own: Vec<&str> = own.collect();
                let line = |word: &&str| ((*word).to_owned(), Act::HoldOwn((*word).to_owned()));
                offers = paged(&own, *from, line, Page::Own);
            }
            Page::People => {
                for does in Does::ALL {
                    offer(does_words(does).to_owned(), Act::HoldSomebody(does));
                }
                let mut own = self.layout().into_iter().flat_map(Layout::own_models);
                if own.next().is_some() {
                    offer(
                        "What came with this place".to_owned(),
                        Act::Go(Page::Own(0)),
                    );
                }
            }
            Page::Person(number) => {
                let Some(Content::Person { does, says, .. }) = self.content(*number) else {
                    return offers;
                };
                offer("Give them a name".to_owned(), Act::NamePerson(*number));
                offer("Another look".to_owned(), Act::AnotherLook(*number));
                offer(does_words(*does).to_owned(), Act::AnotherWay(*number));
                if says.len() < MOST_LINES {
                    offer("Something more they say".to_owned(), Act::AddLine(*number));
                }
                if !says.is_empty() {
                    offer("Have them say nothing".to_owned(), Act::DropLines(*number));
                }
            }
            Page::Taken(from) => {
                let puts = self.layout().map_or(&[][..], Layout::puts);
                let taken: Vec<(usize, &Put)> = (puts.iter().enumerate())
                    .filter(|(_, put)| matches!(put.content, Content::Without(_)))
                    .collect();
                let line = |(number, put): &(usize, &Put)| {
                    let name = self.layout().map(|it| thing_words(it, &put.content));
                    let mut words = format!("Put back: {}", name.unwrap_or_default());
                    if let Some(far_m) = around.here.map(|here| far_from_m(put.at_deg, here)) {
                        words.push_str(&format!(", {far_m:.0} m away"));
                    }
                    (words, Act::PutBack(Some(*number)))
                };
                // The last to go comes first.
                let taken: Vec<_> = taken.into_iter().rev().collect();
                offers = paged(&taken, *from, line, Page::Taken);
                if taken.len() > 1 {
                    offers.push(("Put back everything".to_owned(), Act::PutBack(None)));
                }
            }
            Page::Details => {
                let Some(work) = &self.work else {
                    return offers;
                };
                offer("Give it a name".to_owned(), Act::Name);
                if let Some(id) = work.kept_as.clone().filter(|_| around.has_files) {
                    offer(
                        "Make a file to send to friends".to_owned(),
                        Act::ShareFile(id),
                    );
                }
            }
            Page::Mine(from) => {
                let line = |kept: &Kept| {
                    let place = &kept.place;
                    let words = format!("{}: {}", place.title, holds_of(place));
                    (words, Act::Go(Page::One(place.id.clone())))
                };
                offers = paged(self.mine(), *from, line, Page::Mine);
            }
            Page::One(id) => {
                let Some(kept) = self.shelf.as_ref().and_then(|shelf| shelf.get(id)) else {
                    return offers;
                };
                offer("Go on building".to_owned(), Act::Change(id.clone()));
                if around.is_own {
                    let words = if kept.up {
                        "Take it out of your world"
                    } else {
                        "Put it up in your world"
                    };
                    offer(words.to_owned(), Act::PutUp(id.clone(), !kept.up));
                } else {
                    match own_up(around, id) {
                        Some(number) => {
                            offer("Take it down here".to_owned(), Act::TakeDown(number));
                        }
                        None => {
                            let words = "Put it up here for everybody".to_owned();
                            offer(words, Act::PutUp(id.clone(), true));
                        }
                    }
                }
                if around.has_files {
                    let words = "Make a file to send to friends".to_owned();
                    offer(words, Act::ShareFile(id.clone()));
                }
                offer(
                    "Throw it away".to_owned(),
                    Act::Go(Page::ThrowAway(id.clone())),
                );
            }
            Page::ThrowAway(id) => {
                offer("Yes, throw it away".to_owned(), Act::ThrowAway(id.clone()));
            }
            Page::Here(from) => {
                let line = |up: &&PlaceUp| {
                    let words = format!("{}, by {}", up.put.shown.title, up.put.by);
                    (words, Act::Go(Page::OneHere(up.put.number)))
                };
                let all: Vec<&PlaceUp> = around.up.values().collect();
                offers = paged(&all, *from, line, Page::Here);
            }
            Page::OneHere(number) => {
                let Some(up) = around.up.get(number) else {
                    return offers;
                };
                offer("Keep a copy of it".to_owned(), Act::Copy(*number));
                if up.put.own {
                    offer("Take it down here".to_owned(), Act::TakeDown(*number));
                }
            }
        }
        offers
    }

    fn content(&self, number: usize) -> Option<&Content> {
        let puts = self.layout()?.puts();
        puts.get(number).map(|put| &put.content)
    }

    /// What a page is headed by, and a line of what there is to know there.
    fn heading(&self, page: &Page, around: &Around<'_>) -> (String, String) {
        let work = self.work.as_ref();
        let title = work.map_or_else(String::new, |work| work.layout.title.clone());
        let of = |id: &str| {
            let kept = self.shelf.as_ref().and_then(|shelf| shelf.get(id));
            kept.map_or((String::new(), String::new()), |kept| {
                let mut hint = holds_of(&kept.place);
                if let Some(far) = far_words(&kept.place, around.here) {
                    hint = format!("{hint}. {far}");
                }
                (kept.place.title.clone(), hint)
            })
        };
        match page {
            Page::Main => (
                "Places".to_owned(),
                "Put up buildings, things and people, and share them".to_owned(),
            ),
            Page::Building => {
                let many = work.map_or((0, 0, 0), |work| many(&work.layout));
                (title, holds(many))
            }
            Page::Taken(_) => (
                "Taken from the map".to_owned(),
                "Only those who use this place are without it".to_owned(),
            ),
            Page::Themes => ("Things to put down".to_owned(), "Choose one".to_owned()),
            Page::MoreThemes(_) => ("More kinds of things".to_owned(), "Choose one".to_owned()),
            Page::Found(words, _) => (
                "What was found".to_owned(),
                if words.is_empty() {
                    "Nothing is called that".to_owned()
                } else {
                    "Choose one".to_owned()
                },
            ),
            Page::Theme(number) => {
                let words = kit().get(*number).map_or("", |theme| theme.title);
                (words.to_owned(), "Choose one".to_owned())
            }
            Page::Group(theme, group) => {
                let group = kit().get(*theme).and_then(|theme| theme.groups.get(*group));
                let words = group.map_or("", |group| group.title);
                (words.to_owned(), "Choose one".to_owned())
            }
            Page::Own(_) => (
                "What came with this place".to_owned(),
                "Choose one".to_owned(),
            ),
            Page::People => ("People".to_owned(), "Choose one".to_owned()),
            Page::Person(number) => match self.content(*number) {
                Some(Content::Person { name, says, .. }) => {
                    let says = if says.is_empty() {
                        "They say nothing".to_owned()
                    } else {
                        says.join(" / ")
                    };
                    (shown_name(name), says)
                }
                _ => (title, String::new()),
            },
            Page::Details => {
                let hint = if around.is_own {
                    "Friends put your file up in their own game"
                } else {
                    "Everybody on this server sees it as you build"
                };
                (title, hint.to_owned())
            }
            Page::Mine(_) => ("Your places".to_owned(), "Choose one".to_owned()),
            Page::One(id) => of(id),
            Page::ThrowAway(id) => (of(id).0, "It cannot be brought back".to_owned()),
            Page::Here(_) if around.up.is_empty() => (
                "Places on this server".to_owned(),
                "Nobody has put one up here yet".to_owned(),
            ),
            Page::Here(_) => ("Places on this server".to_owned(), "Choose one".to_owned()),
            Page::OneHere(number) => {
                around
                    .up
                    .get(number)
                    .map_or((String::new(), String::new()), |up| {
                        let things = &up.put.shown.things;
                        let hint = holds(many_of(things));
                        (format!("{}, by {}", up.put.shown.title, up.put.by), hint)
                    })
            }
        }
    }

    /// The open list: what it is of, what there is to say, and the choices, each after its
    /// number. Empty when it is closed.
    pub(crate) fn lines(&self, around: &Around<'_>) -> Vec<String> {
        let Some(page) = &self.page else {
            return Vec::new();
        };
        let (title, hint) = self.heading(page, around);
        let hint = if self.hint.is_empty() {
            hint
        } else {
            self.hint.clone()
        };
        let mut lines = vec![title, hint];
        let offers = self.offers(page, around).into_iter().enumerate();
        lines.extend(offers.map(|(place, (words, _))| format!("{} {words}", place + 1)));
        lines.push(match page {
            Page::Building if self.is_flying => "0 Back to building".to_owned(),
            Page::Main | Page::Building => "0 Back to the game".to_owned(),
            _ => "0 Back".to_owned(),
        });
        lines
    }

    /// The page before another.
    fn before(&self, page: &Page) -> Option<Page> {
        match page {
            Page::Main | Page::Building | Page::Themes | Page::Person(_) => None,
            Page::Theme(number) if *number >= FIRST_THEMES => {
                let at = number - FIRST_THEMES;
                Some(Page::MoreThemes(at - at % A_PAGE))
            }
            Page::Theme(_) | Page::MoreThemes(_) | Page::Found(..) => Some(Page::Themes),
            Page::People => Some(Page::Building),
            Page::Own(_) => Some(Page::People),
            Page::Group(theme, _) => Some(Page::Theme(*theme)),
            Page::Details | Page::Taken(_) => Some(Page::Building),
            Page::Mine(_) | Page::Here(_) => Some(Page::Main),
            Page::One(_) => Some(Page::Mine(0)),
            Page::ThrowAway(id) => Some(Page::One(id.clone())),
            Page::OneHere(_) => Some(Page::Here(0)),
        }
    }

    /// Takes a key pressed while the list is open. `looks_deg` is the way the camera looks, in
    /// degrees clockwise from north.
    pub(crate) fn press(
        &mut self,
        key: Key,
        around: &Around<'_>,
        looks_deg: f64,
        store: Store<'_>,
    ) -> Vec<Deed> {
        let Some(page) = self.page.clone() else {
            return Vec::new();
        };
        let number = match key {
            Key::Escape => 0,
            other => match digit(other) {
                Some(number) => usize::from(number),
                None => return Vec::new(),
            },
        };
        self.hint.clear();
        if number == 0 {
            self.page = self.before(&page);
            return Vec::new();
        }
        let act = self
            .offers(&page, around)
            .into_iter()
            .nth(number - 1)
            .map(|(_, act)| act);
        act.map_or(Vec::new(), |act| self.act(act, around, looks_deg, store))
    }

    fn act(
        &mut self,
        act: Act,
        around: &Around<'_>,
        looks_deg: f64,
        mut store: Store<'_>,
    ) -> Vec<Deed> {
        match act {
            Act::Go(page) => self.page = Some(page),
            Act::New => {
                self.shelf(store);
                let title = self.free_title("My place");
                self.work = Some(Work::new(Layout::new(&title, around.name), None));
                self.is_flying = true;
                self.page = Some(Page::Themes);
            }
            Act::Fly => {
                self.is_flying = true;
                self.page = None;
            }
            Act::Walk => {
                self.land();
                let words = "Walk about in it. The menu takes you back to building";
                return vec![Deed::Tell(words.to_owned())];
            }
            Act::Hold(word) => self.hold(Content::Thing(word.to_owned()), looks_deg),
            Act::HoldOwn(word) => self.hold(Content::Thing(word), looks_deg),
            Act::HoldSomebody(does) => {
                if let Some(content) = self.work.as_mut().map(|work| work.somebody(does)) {
                    self.hold(content, looks_deg);
                }
            }
            Act::LineUp => {
                if let Some(work) = &mut self.work {
                    work.lines_up = !work.lines_up;
                }
            }
            Act::Undo | Act::Redo => {
                for deed in self.step_back(act == Act::Undo, store) {
                    if let Deed::Tell(words) = deed {
                        self.hint = words;
                    }
                }
            }
            Act::PutBack(number) => {
                let Some(work) = &mut self.work else {
                    return Vec::new();
                };
                match number {
                    Some(number) => work.layout.take_away(number),
                    None => work
                        .layout
                        .take_away_all(|put| matches!(put.content, Content::Without(_))),
                }
                let is_done = many(&work.layout).2 == 0;
                self.page = Some(if is_done {
                    Page::Building
                } else {
                    Page::Taken(0)
                });
                self.changed(store);
            }
            Act::Finish => {
                if let Err(problem) = self.keep(store) {
                    self.hint = problem;
                    return Vec::new();
                }
                self.land();
                let work = self.work.take();
                let words = match work.filter(|work| work.kept_as.is_some()) {
                    Some(work) => format!("{} is with your places", work.layout.title),
                    None => "There was nothing to keep".to_owned(),
                };
                return vec![Deed::Tell(words)];
            }
            Act::Seek => return self.have_typed(TypedFor::Thing),
            Act::Name => return self.have_typed(TypedFor::Title),
            Act::NamePerson(number) => return self.have_typed(TypedFor::Name(number)),
            Act::AddLine(number) => return self.have_typed(TypedFor::Line(number)),
            Act::DropLines(number) => {
                if let Some(work) = &mut self.work {
                    work.layout.have_say(number, &[]);
                }
                self.changed(store);
            }
            Act::AnotherLook(number) | Act::AnotherWay(number) => {
                let is_look = matches!(act, Act::AnotherLook(_));
                if let Some(work) = &mut self.work {
                    work.change_person(number, |content| {
                        let Content::Person { looks, does, .. } = content else {
                            return;
                        };
                        if is_look {
                            *looks = looks.wrapping_add(1);
                        } else {
                            let now = Does::ALL.iter().position(|it| it == does);
                            let next = now.map_or(0, |now| (now + 1) % Does::ALL.len());
                            *does = Does::ALL[next];
                        }
                    });
                }
                self.changed(store);
            }
            Act::Change(id) => {
                let place = self.shelf(store).get(&id).map(|kept| kept.place.clone());
                let far_m = place.as_ref().and_then(|place| far_m(place, around.here));
                if far_m.is_some_and(|far_m| far_m > BUILT_WITHIN_M) {
                    "It is far away: go there first".clone_into(&mut self.hint);
                    return Vec::new();
                }
                match place.map(|place| Layout::of(&place)) {
                    Some(Ok(layout)) => {
                        self.work = Some(Work::new(layout, Some(id)));
                        self.is_flying = true;
                        self.page = None;
                    }
                    Some(Err(error)) => error.words().clone_into(&mut self.hint),
                    None => {}
                }
            }
            Act::PutUp(id, up) => {
                self.asked.remove(&id);
                if around.is_own {
                    self.shelf(store.as_deref_mut()).have_up(&id, up, store);
                } else {
                    let text = (self.shelf(store).get(&id)).map(|kept| kept.place.text.clone());
                    self.page = None;
                    return (text.map(|text| Deed::Ask(PlaceAsk::Put(text))))
                        .into_iter()
                        .collect();
                }
            }
            Act::TakeDown(number) => {
                self.page = None;
                return vec![Deed::Ask(PlaceAsk::TakeDown(number))];
            }
            Act::ShareFile(id) => {
                let text = (self.shelf(store).get(&id)).map(|kept| kept.place.text.clone());
                self.page = None;
                return text
                    .map(|text| Deed::Give(format!("{id}{FILE_ENDING}"), text))
                    .into_iter()
                    .collect();
            }
            Act::ThrowAway(id) => {
                self.shelf(store.as_deref_mut()).throw_away(&id, store);
                "It is gone".clone_into(&mut self.hint);
                self.page = Some(Page::Main);
            }
            Act::Copy(number) => {
                let text = around.up.get(&number).map(copy_of);
                let words = self.take_in(text.as_slice(), store);
                self.hint = words;
            }
            Act::TakeFiles => {
                self.page = None;
                self.awaits_files = true;
                return vec![Deed::TakeFiles];
            }
        }
        Vec::new()
    }

    fn hold(&mut self, content: Content, looks_deg: f64) {
        if let Some(work) = &mut self.work {
            work.hold(content, looks_deg);
            self.page = None;
        }
    }

    fn have_typed(&mut self, what: TypedFor) -> Vec<Deed> {
        self.typed_for = Some(what);
        self.page = None;
        vec![Deed::Type(match what {
            TypedFor::Title | TypedFor::Name(_) => Typing::Name,
            TypedFor::Line(_) => Typing::Line,
            TypedFor::Thing => Typing::Thing,
        })]
    }

    /// Whether what is typed is for this.
    pub(crate) fn awaits_words(&self) -> bool {
        self.typed_for.is_some()
    }

    /// Takes what the player typed.
    pub(crate) fn typed(&mut self, words: &str, language: Language, mut store: Store<'_>) {
        let Some(what) = self.typed_for.take() else {
            return;
        };
        let words = words.trim();
        self.hint.clear();
        self.page = Some(match what {
            TypedFor::Title => Page::Details,
            TypedFor::Thing if words.is_empty() => Page::Themes,
            TypedFor::Thing => Page::Found(found(words, language), 0),
            TypedFor::Name(number) | TypedFor::Line(number) => Page::Person(number),
        });
        if words.is_empty() || what == TypedFor::Thing {
            return;
        }
        // Whoever has letters without capitals begins with one.
        let mut letters = words.chars();
        let first = letters.next().into_iter().flat_map(char::to_uppercase);
        let words: String = first.chain(letters).collect();
        match what {
            TypedFor::Title => {
                let title: String = words.chars().take(ow_mods::LONGEST_TITLE).collect();
                if !Layout::takes_title(&title) {
                    "A place cannot be called that".clone_into(&mut self.hint);
                    return;
                }
                let id = Layout::new(&title, "").id();
                let kept_as = self.work.as_ref().and_then(|work| work.kept_as.clone());
                let is_taken = self.shelf(store.as_deref_mut()).get(&id).is_some();
                if is_taken && kept_as.as_ref() != Some(&id) {
                    "Another of your places has that name".clone_into(&mut self.hint);
                    return;
                }
                if let Some(work) = &mut self.work {
                    work.layout.title = title;
                }
            }
            TypedFor::Thing => {}
            TypedFor::Name(number) => {
                if let Some(work) = &mut self.work {
                    let given = work.layout.free_name(&words);
                    work.change_person(number, |content| {
                        if let Content::Person { name, .. } = content {
                            *name = given;
                        }
                    });
                }
            }
            TypedFor::Line(number) => {
                let line: String = words.chars().take(LONGEST_LINE).collect();
                let said = match self.content(number) {
                    Some(Content::Person { says, .. }) => says.clone(),
                    _ => Vec::new(),
                };
                // What everybody says at first makes room for what the player has them say.
                let mut said: Vec<String> =
                    said.into_iter().filter(|it| it != FIRST_LINE).collect();
                said.push(line);
                if let Some(work) = &mut self.work {
                    work.layout.have_say(number, &said);
                }
            }
        }
        self.changed(store);
    }

    /// Has files that come from now on be for something else.
    pub(crate) fn forget_files(&mut self) {
        self.awaits_files = false;
    }

    /// Whether files that come are for this.
    pub(crate) fn awaits_files(&self) -> bool {
        self.awaits_files
    }

    /// Takes in places that came from others, each as the text of a file. They are put up in
    /// the player's own world. Returns what to tell them.
    pub(crate) fn take_in(&mut self, texts: &[String], mut store: Store<'_>) -> String {
        let mut came = Vec::new();
        let (mut problem, mut had) = (None, false);
        for text in texts {
            let place = match place_from(text) {
                Ok(place) => place,
                Err(why) => {
                    let is_plain = why.starts_with("That mod");
                    problem = Some(if is_plain {
                        why
                    } else {
                        format!("That file holds no place that reads: {why}")
                    });
                    continue;
                }
            };
            self.shelf(store.as_deref_mut());
            let same = |kept: &Kept| {
                kept.place.title == place.title && kept.place.things_text == place.things_text
            };
            if self.mine().iter().any(same) {
                had = true;
                continue;
            }
            let title = self.free_title(&place.title);
            let named = place.text.replacen(
                &format!("mod {}\ntitle {}\n", place.id, place.title),
                &format!("mod {}\ntitle {title}\n", Layout::new(&title, "").id()),
                1,
            );
            let kept = place_from(&named).map(|place| Kept { place, up: true });
            let is_kept = kept.is_ok_and(|kept| {
                self.shelf(store.as_deref_mut())
                    .put(kept, store.as_deref_mut())
            });
            if is_kept {
                came.push(title);
            } else {
                problem = Some("You have as many places as can be kept".to_owned());
            }
        }
        match (came.as_slice(), problem) {
            ([], Some(problem)) => problem,
            ([], None) if had => "You have it already".to_owned(),
            ([], None) => "There was no place".to_owned(),
            ([title], _) => format!("{title} is with your places"),
            (several, _) => format!("{} are with your places", several.len()),
        }
    }
}

/// How far away a place may be to be built on, in metres: what is there has to be drawn.
const BUILT_WITHIN_M: f64 = 400.0;

/// How far a place in degrees north and east is from somebody, in metres.
fn far_from_m((north, east): (f64, f64), here: Geodetic) -> f64 {
    let at = Geodetic::from_degrees(north, east, here.height_m);
    at.to_ecef().distance(here.to_ecef())
}

/// How far away the nearest thing of a place is, in metres.
fn far_m(place: &Mod, here: Option<Geodetic>) -> Option<f64> {
    let here = here?;
    let things = place.things.places.iter().map(|it| it.at_deg);
    let people = place.things.people.iter().map(|it| it.at_deg);
    let map = &place.things.map;
    let taken = map.taken.iter().map(|it| it.at);
    let of_map = taken.chain(map.added.iter().map(|it| it.at));
    things
        .chain(people)
        .chain(of_map.map(|at| (at.latitude_deg, at.longitude_deg)))
        .map(|at_deg| far_from_m(at_deg, here))
        .min_by(f64::total_cmp)
}

fn far_words(place: &Mod, here: Option<Geodetic>) -> Option<String> {
    let far_m = far_m(place, here)?;
    Some(if far_m < BUILT_WITHIN_M {
        format!("{far_m:.0} m away")
    } else {
        format!("{:.1} km away", far_m / 1000.0)
    })
}

/// The number of a place of the player's own that stands on a server.
fn own_up(around: &Around<'_>, id: &str) -> Option<u32> {
    let up = around.up.values();
    let mut own = up.filter(|up| up.put.own && up.put.shown.id == id);
    own.next().map(|up| up.put.number)
}

/// A place that stands on a server, as the text of a mod.
fn copy_of(up: &PlaceUp) -> String {
    let shown = &up.put.shown;
    let by = &up.put.by;
    let by = if by.is_empty() {
        String::new()
    } else {
        format!("by {by}\n")
    };
    format!(
        "mod {}\ntitle {}\n{by}version {}\nfor {}\n{}",
        shown.id,
        shown.title,
        shown.version,
        ow_mods::INTERFACE_VERSION,
        shown.things_text
    )
}

#[cfg(test)]
mod tests;
