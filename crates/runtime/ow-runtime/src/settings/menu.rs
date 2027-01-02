//! The settings as lists to choose from, like every other list in the game.

use super::look::{self, Characters, Chosen};
use super::pads::PadProfile;
use super::{
    ACTIONS, BUTTONS, Hands, LOOK_PERCENT, NARRATOR_PERCENT, PACE_PERCENT, STICK_FULL_PERCENT,
    STICK_REST_PERCENT, Settings, TEXT_PERCENT, TILT_FULL_DEG, TRIGGER_REST_PERCENT, Tilting,
    Units, VIEW_DEG, VOLUME_PERCENT, after, button_name, percent,
};
use crate::deeds::Deeds;
use crate::devices::{InHand, Learner, Learns, Rig, Rigs};
use crate::doable::Doable;
use crate::handbook::Theme;
use crate::{DoorStands, SaveSlot, SaveWish, Spelling, StoredGame};
use ow_port_audio::Outlet;
use ow_port_platform::{GamepadButton, InputEvent, Key};
use ow_session::Guise;

/// What the line to the report of the last stop says.
const STOPPED: &str = "The game stopped by itself last time";
/// The line that leads to all the credits.
const CREDITS: &str = "Whose work the map is";
/// How many keys are on a page of them.
const KEYS_A_PAGE: usize = 5;
/// How many things that can be done are on a page.
const DOABLE_A_PAGE: usize = 6;
/// How many lines of what was said are on a page.
const SAID_A_PAGE: usize = 6;

/// A list of settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    /// The way to everything the game has.
    Game,
    /// What is seldom wanted there.
    More,
    /// The saved games.
    Saves,
    /// One of them, by its place in the list.
    Save(usize),
    /// The ways to begin, for somebody who has just come.
    Welcome,
    /// What there is to do.
    Todo,
    /// Learning to play by playing.
    Steps,
    /// So many pages into the other parts of the world.
    Parts(usize),
    /// The ways to find a place.
    Places,
    /// So many pages into places to be led to: of which lists, and which of those.
    Offers(Of, usize, usize),
    /// What the player can do just now, and the themes of the handbook.
    HowTo,
    /// One of its themes.
    Theme(usize),
    /// One topic of a theme.
    Topic(usize, usize),
    /// What the player has done so far.
    Deeds,
    /// What they can still come to.
    Milestones,
    /// How the player looks, by the page of what there is to choose.
    Look(usize),
    /// What the player can do just now, from a number on.
    Here(usize),
    /// Whose work the map is, which stands below it.
    Credits,
    /// The settings.
    Main,
    Screen,
    Sound,
    Controls,
    /// What is done for the player.
    Help,
    /// What is done for whoever drives or flies.
    Travel,
    /// What a world of the player's own is like.
    World,
    /// What becomes of them in it.
    Fate,
    /// The keys, from a number on.
    Keys(usize),
    /// What the player was told, from a line on, the last first.
    Told(usize),
    /// Steering wheels and flight sticks, and showing one to the game.
    Rigs,
    /// Waiting for the key for an action, by its place in [`ACTIONS`].
    Key(usize),
    /// How a mouse looks around.
    Mouse,
    /// How a gamepad is held.
    Gamepad,
    /// How its sticks and triggers answer.
    Sticks,
    /// How a touch screen is held.
    Touch,
    /// The buttons of a gamepad, from a number on.
    Buttons(usize),
    /// How fast the game is, and its battery.
    Speed,
    /// What is to become of the report of the last stop.
    Report,
    /// Waiting for the button for an action, by its place in [`BUTTONS`].
    Button(usize),
}

/// What a list of places to be led to is one of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Of {
    /// The kinds of things there are to do.
    Kinds,
    /// The other parts of the world.
    Parts,
    /// The kinds of places near by.
    Places,
    /// What was found by a name that was typed.
    Found,
}

/// What a key did in the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pressed {
    /// The settings are still open.
    Open,
    /// They were closed.
    Closed,
    /// They were closed for the player's challenges, or for their runs of the one they are in.
    Challenges,
    /// They were closed to open the player's places.
    Places,
    /// They were closed for the pins in the map and the heights between them.
    Pins,
    /// They were closed for the player's friends.
    Friends,
    /// They were closed for the player's pictures and films.
    Studio,
    /// They were closed to spell something out.
    Spell(Spelling),
    /// They were closed to do what a key does.
    Press(Key),
    /// They were closed to do something with the saved games.
    Save(SaveWish),
    /// They were closed to step into the world, and to be shown round if that is true.
    StepIn(bool),
    /// They were closed to be shown round from here, or not.
    ShowRound(bool),
    /// They were closed to leave out the first step the player is asked for.
    LeaveOut,
    /// They were closed to be led to one of the places that were offered, by its number.
    Outing(usize),
    /// They were closed to be led nowhere any more.
    NoWay,
    /// They were closed to go to the place to practise in, or to leave it.
    Practise(bool),
    /// They were closed to have the speed written down.
    WriteSpeed,
    /// They were closed to keep the report of the last stop in a file, or to throw it away.
    Report(bool),
    /// They were closed to leave the game.
    Leave,
}

/// Whether the player is taking their first steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Stands {
    /// They are not.
    #[default]
    Off,
    /// They are.
    On,
}

/// The line from what the player can do to what the handbook says of it.
const ABOUT_IT: &str = "More about it in the handbook";

/// What going to the place to practise in is called, and leaving it.
const PRACTISE: &str = "Practise driving, flying and tools, where nothing counts";
const PRACTISED: &str = "Leave the practice area, with all that is yours";

/// How many places to be led to, or parts of the world, are on a page.
const OFFERS_A_PAGE: usize = 8;

/// Places that belong together, to be led to one of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Offers {
    /// What they are, or where.
    pub(crate) words: String,
    /// The places: the number of each among all that is offered, and a line for it.
    pub(crate) places: Vec<(usize, String)>,
}

/// What there is to do in the world, and to find.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Todo {
    /// How the first steps stand.
    pub(crate) steps: Stands,
    /// Whether the player is at the place to practise in, or `None` where there is none.
    pub(crate) practice: Option<Stands>,
    /// What there is to do, a list for each kind of it.
    pub(crate) kinds: Vec<Offers>,
    /// What there is in other parts of the world, the nearest part first.
    pub(crate) parts: Vec<Offers>,
    /// The places near by, a list for each kind of place.
    pub(crate) places: Vec<Offers>,
    /// What was found by the name that was typed, one list.
    pub(crate) found: Vec<Offers>,
    /// The topics of the handbook found with that: the theme of each, and its place in it.
    pub(crate) topics: Vec<(usize, usize)>,
    /// Where the player is being led now.
    pub(crate) led_to: Option<String>,
}

/// What the way to everything in the game depends on, when it is opened.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Whereabouts {
    /// Whether the player is in the world, rather than looking at it from outside.
    pub(crate) plays: bool,
    /// Whether they can step into the world or out of it.
    pub(crate) door: DoorStands,
    /// Whether they leave by closing the page of a browser.
    pub(crate) in_browser: bool,
    /// What going about as they do is called, and what they can do there.
    pub(crate) doable: (&'static str, Vec<Doable>),
    /// How the player looks who has not chosen it.
    pub(crate) look: Option<Guise>,
    /// The characters of mods that there are to look like: what each is known by, and what is
    /// read.
    pub(crate) characters: Vec<(String, String)>,
    /// The keys that open things without this list, with what the player calls them.
    pub(crate) names: Vec<(Key, String)>,
    /// The saved games to go back to, with the words for each.
    pub(crate) saved: Vec<(StoredGame, String)>,
    /// What there is to do.
    pub(crate) todo: Todo,
    /// The handbook, with the controls the player has.
    pub(crate) handbook: Vec<Theme>,
    /// The topic of it about what they are at: its theme, and its place in that.
    pub(crate) about: Option<(usize, usize)>,
    /// Whether there is a report of why the game stopped by itself the last time.
    pub(crate) reported: bool,
}

/// What a line of the way to everything does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    /// Opens a page of this menu.
    Page(Page),
    /// Closes it.
    Out(Pressed),
}

/// The settings, open.
#[derive(Debug, Clone, PartialEq)]
pub struct Menu {
    page: Page,
    /// The page it was opened at, which closes it.
    root: Page,
    /// What the way to everything depends on.
    whereabouts: Whereabouts,
    /// A wheel or a stick that is being shown to the game.
    learner: Option<Learner>,
    /// What is known of what the player holds.
    in_hand: InHand,
    /// What the player was told, a line to a sentence, the last first.
    told: Vec<String>,
    /// What there is to say about the last choice.
    said: String,
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

/// How a switch reads.
fn on(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

impl Menu {
    /// The settings at their first page.
    pub fn new() -> Self {
        Self {
            page: Page::Main,
            root: Page::Main,
            whereabouts: Whereabouts::default(),
            learner: None,
            in_hand: InHand::default(),
            told: Vec::new(),
            said: String::new(),
        }
    }

    /// The settings at their first page, with what the player was told lately to read
    /// again, the oldest first.
    pub fn with_told<'a>(told: impl DoubleEndedIterator<Item = &'a String>) -> Self {
        Self {
            told: told
                .rev()
                .flat_map(|text| crate::play::prompt_lines(text))
                .collect(),
            ..Self::new()
        }
    }

    /// The same, opened at the way to everything in the game.
    pub(crate) fn at_game(self, whereabouts: Whereabouts) -> Self {
        Self {
            page: Page::Game,
            root: Page::Game,
            whereabouts,
            ..self
        }
    }

    /// The same, opened at the ways to begin.
    pub(crate) fn at_welcome(self, whereabouts: Whereabouts) -> Self {
        Self {
            page: Page::Welcome,
            root: Page::Welcome,
            whereabouts,
            ..self
        }
    }

    /// Whether it is open at the way to everything in the game.
    pub(crate) fn is_at_game(&self) -> bool {
        self.page == Page::Game
    }

    /// The same, opened at what the player can do just now.
    pub(crate) fn at_doable(self, whereabouts: Whereabouts) -> Self {
        Self {
            page: Page::Here(0),
            root: Page::Here(0),
            whereabouts,
            ..self
        }
    }

    /// The same, opened at what was found by a name that was typed.
    pub(crate) fn at_found(self, whereabouts: Whereabouts) -> Self {
        Self {
            page: Page::Offers(Of::Found, 0, 0),
            root: Page::Offers(Of::Found, 0, 0),
            whereabouts,
            ..self
        }
    }

    /// The same, opened at a topic of the handbook: its theme, and its place in that.
    pub(crate) fn at_topic(self, whereabouts: Whereabouts, (theme, place): (usize, usize)) -> Self {
        Self {
            page: Page::Topic(theme, place),
            root: Page::Topic(theme, place),
            whereabouts,
            ..self
        }
    }

    /// The same, opened at the ways to find a place.
    pub(crate) fn at_places(self, whereabouts: Whereabouts) -> Self {
        Self {
            page: Page::Places,
            root: Page::Places,
            whereabouts,
            ..self
        }
    }

    /// The lists of places of one sort.
    fn offers(&self, of: Of) -> &[Offers] {
        let todo = &self.whereabouts.todo;
        match of {
            Of::Kinds => &todo.kinds,
            Of::Parts => &todo.parts,
            Of::Places => &todo.places,
            Of::Found => &todo.found,
        }
    }

    /// The way to the pins, or in its place the one to the report of a stop until the player
    /// has kept it or thrown it away: a page has nine lines, and the map leads to the pins too.
    fn pins_or_report(reported: bool, pins: (String, Way)) -> (String, Way) {
        if reported {
            (STOPPED.to_owned(), Way::Page(Page::Report))
        } else {
            pins
        }
    }

    /// The lines of the way to everything, with what each does.
    fn ways(&self) -> Vec<(String, Way)> {
        let at = &self.whereabouts;
        // With the key that does it as well, to be learned by the way.
        let press = |words: &str, key: Key| {
            let name = at.names.iter().find(|(known, _)| *known == key);
            let words = match name {
                Some((_, name)) => format!("{words}: {name}"),
                None => words.to_owned(),
            };
            (words, Way::Out(Pressed::Press(key)))
        };
        let page = |words: &str, page: Page| (words.to_owned(), Way::Page(page));
        let out = |words: &str, pressed: Pressed| (words.to_owned(), Way::Out(pressed));
        let mut ways = Vec::new();
        match (self.page, at.plays) {
            (Page::Welcome, true) => ways.extend([
                out("Show me how to play", Pressed::ShowRound(true)),
                out("I will find out by myself", Pressed::ShowRound(false)),
                page("Settings: text, sound, controls", Page::Main),
            ]),
            (Page::Welcome, false) => {
                if let Some((game, words)) = at.saved.first() {
                    // Whoever has been here wants to go on before anything else.
                    let back = Pressed::Save(SaveWish::Back(game.slot));
                    ways.push((words.clone(), Way::Out(back)));
                }
                ways.extend([
                    out("Step in, and show me how to play", Pressed::StepIn(true)),
                    out("Step in, and leave me to it", Pressed::StepIn(false)),
                ]);
                if at.todo.practice.is_some() {
                    ways.push(out(PRACTISE, Pressed::Practise(true)));
                }
                if at.saved.len() > 1 {
                    ways.push(page("Saved games", Page::Saves));
                }
                ways.push(page("Settings: text, sound, controls", Page::Main));
                if at.reported {
                    ways.push(page(STOPPED, Page::Report));
                }
            }
            (Page::Report, _) => ways.extend([
                out("Keep the report in a file", Pressed::Report(true)),
                out("Throw the report away", Pressed::Report(false)),
            ]),
            (Page::Todo, _) => {
                ways.push(page("First steps and practice", Page::Steps));
                ways.push(press("Challenges and missions", Key::U));
                let kinds = at.todo.kinds.iter().enumerate();
                ways.extend(
                    kinds.map(|(kind, it)| page(&it.words, Page::Offers(Of::Kinds, kind, 0))),
                );
                if at.plays {
                    // Its messages have a page of it.
                    ways.push(press("What is on in town, on your phone", Key::N));
                }
                if !at.todo.parts.is_empty() {
                    ways.push(page("In other parts of the city", Page::Parts(0)));
                }
                ways.push(page("What you have done", Page::Deeds));
            }
            (Page::Steps, _) => {
                match at.todo.steps {
                    Stands::Off => {
                        ways.push(out("Take the first steps", Pressed::ShowRound(true)));
                    }
                    Stands::On => ways.extend([
                        out("Leave this first step out", Pressed::LeaveOut),
                        out("No more first steps", Pressed::ShowRound(false)),
                    ]),
                }
                match at.todo.practice {
                    Some(Stands::Off) => ways.push(out(PRACTISE, Pressed::Practise(true))),
                    Some(Stands::On) => ways.push(out(PRACTISED, Pressed::Practise(false))),
                    None => {}
                }
                ways.push(page("How to play", Page::HowTo));
            }
            (Page::Parts(turned), _) => {
                let parts = at.todo.parts.iter().enumerate();
                let shown = parts.skip(turned * OFFERS_A_PAGE).take(OFFERS_A_PAGE);
                let there = |part| Page::Offers(Of::Parts, part, 0);
                ways.extend(shown.map(|(part, it)| page(&it.words, there(part))));
                if at.todo.parts.len() > (turned + 1) * OFFERS_A_PAGE {
                    ways.push(page("Farther parts", Page::Parts(turned + 1)));
                }
            }
            (Page::Places, _) => {
                let by_name = Way::Out(Pressed::Spell(Spelling::Finding));
                let (words, _) = press("Type its name", Key::T);
                ways.push((words, by_name));
                let kinds = at.todo.places.iter().enumerate();
                ways.extend(
                    kinds.map(|(kind, it)| page(&it.words, Page::Offers(Of::Places, kind, 0))),
                );
                if let Some(name) = &at.todo.led_to {
                    ways.push(out(&format!("No way to {name} any more"), Pressed::NoWay));
                }
            }
            (Page::Offers(of, which, turned), _) => {
                let places = self.offers(of).get(which);
                let places = places.map_or(&[][..], |it| &it.places);
                let shown = places.iter().skip(turned * OFFERS_A_PAGE);
                ways.extend(
                    (shown.take(OFFERS_A_PAGE))
                        .map(|(place, words)| out(words, Pressed::Outing(*place))),
                );
                if of == Of::Found {
                    for (theme, place) in at.todo.topics.iter().copied() {
                        let it = at.handbook.get(theme);
                        if let Some(topic) = it.and_then(|it| it.topics.get(place)) {
                            let words = format!("How to play: {}", topic.title);
                            ways.push(page(&words, Page::Topic(theme, place)));
                        }
                    }
                }
                if places.len() > (turned + 1) * OFFERS_A_PAGE {
                    ways.push(page("More", Page::Offers(of, which, turned + 1)));
                }
            }
            (Page::HowTo, _) => {
                let (words, _) = press("What you can do here", Key::H);
                ways.push((words, Way::Page(Page::Here(0))));
                let themes = at.handbook.iter().enumerate();
                ways.extend(themes.map(|(theme, it)| page(&it.title, Page::Theme(theme))));
            }
            (Page::Theme(theme), _) => {
                let topics = at.handbook.get(theme).map_or(&[][..], |it| &it.topics);
                let topics = topics.iter().enumerate();
                ways.extend(topics.map(|(place, it)| page(&it.title, Page::Topic(theme, place))));
            }
            (Page::Game, true) => ways.extend([
                page("How to play", Page::HowTo),
                press("Belongings", Key::I),
                press("Phone", Key::N),
                press("Map", Key::M),
                page("Find a place", Page::Places),
                page("Things to do", Page::Todo),
                press("Friends", Key::Y),
                page("Settings", Page::Main),
                page("Building, your look, pictures and saving", Page::More),
            ]),
            (Page::Game, false) => {
                ways.extend([
                    press("How to look around", Key::H),
                    press("Find a place", Key::T),
                    press("Map", Key::M),
                ]);
                if at.door == DoorStands::Outside {
                    ways.push(press("Step into the world here", Key::Enter));
                }
                if !at.saved.is_empty() {
                    ways.push(page("Saved games", Page::Saves));
                }
                ways.push(press("Season and weather", Key::Y));
                ways.push(Self::pins_or_report(
                    at.reported,
                    press("Pins and heights", Key::P),
                ));
                ways.push(page("Settings", Page::Main));
                if !at.in_browser {
                    ways.push(out("Leave the game", Pressed::Leave));
                }
            }
            (Page::More, _) => {
                if at.plays {
                    ways.push(page("Your look", Page::Look(0)));
                }
                ways.extend([press("Photo mode", Key::P), press("Save the game", Key::F9)]);
                if at.door == DoorStands::Inside {
                    ways.push(page("Saved games", Page::Saves));
                    ways.push(press("Step out of the world", Key::Z));
                }
                if at.plays {
                    ways.push(out("Pictures and films", Pressed::Studio));
                    ways.push(out("Build a place", Pressed::Places));
                    let pins = out("Pins and heights", Pressed::Pins);
                    ways.push(Self::pins_or_report(at.reported, pins));
                } else if at.reported {
                    ways.push(page(STOPPED, Page::Report));
                }
                if !at.in_browser {
                    ways.push(out("Leave the game", Pressed::Leave));
                }
                // The settings of the screen lead there too, should the page be full.
                if ways.len() < 9 {
                    ways.push(page(CREDITS, Page::Credits));
                }
            }
            (Page::Saves, plays) => {
                if plays {
                    ways.push(out(
                        "Keep the game as it is now apart",
                        Pressed::Save(SaveWish::Apart),
                    ));
                }
                let saved = at.saved.iter().enumerate();
                ways.extend(saved.map(|(place, (_, words))| page(words, Page::Save(place))));
            }
            (Page::Save(place), plays) => {
                let Some((game, _)) = at.saved.get(place) else {
                    return ways;
                };
                ways.push(out(
                    "Go on from there",
                    Pressed::Save(SaveWish::Back(game.slot)),
                ));
                if plays && matches!(game.slot, SaveSlot::Apart(_)) {
                    ways.push(out(
                        "Save the game as it is now over it",
                        Pressed::Save(SaveWish::Over(game.slot)),
                    ));
                }
            }
            _ => {}
        }
        ways
    }

    /// The lines about what the player can do just now, from a number on, with the key that
    /// each presses, and whether there are more after them.
    fn doable(&self, from: usize) -> (&[Doable], bool) {
        let (_, all) = &self.whereabouts.doable;
        let shown = all.get(from..).unwrap_or_default();
        let shown = shown.get(..DOABLE_A_PAGE).unwrap_or(shown);
        (shown, from + shown.len() < all.len())
    }

    /// The page before the open one, or `None` when that is the first.
    fn before(&self) -> Option<Page> {
        match self.page {
            page if page == self.root => None,
            Page::Here(from) if from > 0 => Some(Page::Here(from.saturating_sub(DOABLE_A_PAGE))),
            Page::Save(_) => Some(Page::Saves),
            Page::Saves if self.whereabouts.plays => Some(Page::More),
            Page::Parts(0) => Some(Page::Todo),
            Page::Parts(turned) => Some(Page::Parts(turned - 1)),
            Page::Offers(Of::Kinds, _, 0) => Some(Page::Todo),
            Page::Offers(Of::Parts, part, 0) => Some(Page::Parts(part / OFFERS_A_PAGE)),
            Page::Offers(Of::Places, _, 0) => Some(Page::Places),
            Page::Offers(Of::Found, _, 0) => Some(self.root),
            Page::Offers(of, which, turned) => Some(Page::Offers(of, which, turned - 1)),
            Page::Steps | Page::Deeds => Some(Page::Todo),
            Page::Theme(_) => Some(Page::HowTo),
            // Whoever came from what they can do just now goes back to that.
            Page::Topic(..) if matches!(self.root, Page::Here(0) | Page::Offers(Of::Found, ..)) => {
                Some(self.root)
            }
            Page::Topic(theme, _) => Some(Page::Theme(theme)),
            Page::Here(_) if self.root == Page::Game => Some(Page::HowTo),
            Page::Milestones => Some(Page::Deeds),
            Page::Here(_)
            | Page::More
            | Page::Main
            | Page::Saves
            | Page::Todo
            | Page::HowTo
            | Page::Places => Some(self.root),
            Page::Look(_) => Some(Page::More),
            Page::Report if self.root == Page::Game && self.whereabouts.plays => Some(Page::More),
            Page::Report => Some(self.root),
            Page::Speed => Some(Page::Screen),
            Page::Credits if self.root == Page::Game => Some(Page::More),
            Page::Credits => Some(Page::Speed),
            Page::Mouse | Page::Gamepad | Page::Touch | Page::Help | Page::Rigs => {
                Some(Page::Controls)
            }
            Page::Sticks | Page::Buttons(_) => Some(Page::Gamepad),
            Page::World | Page::Travel => Some(Page::Help),
            Page::Fate => Some(Page::World),
            _ => Some(Page::Main),
        }
    }

    /// Whether the player is choosing how they look, and wants to see it.
    pub(crate) fn shows_look(&self) -> bool {
        matches!(self.page, Page::Look(_))
    }

    /// Whether the player wants to read whose work the map is.
    pub(crate) fn shows_credits(&self) -> bool {
        self.page == Page::Credits
    }

    /// How the player looks now.
    fn look(&self, settings: &Settings) -> Guise {
        let look = settings.look.or(self.whereabouts.look);
        look.unwrap_or_else(|| Guise::invented(0).of_usual_height())
    }

    /// The characters there are to look like.
    fn characters<'a>(&'a self, settings: &'a Settings) -> Characters<'a> {
        Characters {
            here: &self.whereabouts.characters,
            chosen: settings.character.as_ref(),
        }
    }

    /// Whether the next key is one the player is choosing, whatever it does.
    pub fn takes_any_key(&self) -> bool {
        matches!(self.page, Page::Key(_))
    }

    /// Whether the next button of a gamepad is one the player is choosing, whatever it does.
    pub fn takes_any_button(&self) -> bool {
        matches!(self.page, Page::Button(_))
    }

    /// The open list: a heading, what there is to say, and the choices, each
    /// after its number.
    pub fn lines(&self, settings: &Settings) -> Vec<String> {
        let hearing = &settings.hearing;
        let volumes = &hearing.volumes;
        let pad = settings.pads.of(self.in_hand.make);
        let touch = &settings.touch;
        let hint: String;
        let (heading, hint, choices): (&str, &str, Vec<String>) = match self.page {
            Page::Game | Page::More => (
                "Menu",
                "Choose by number",
                self.ways().into_iter().map(|(words, _)| words).collect(),
            ),
            Page::Welcome => (
                if self.whereabouts.saved.is_empty() {
                    "Welcome"
                } else {
                    "Welcome back"
                },
                "Choose by number",
                self.ways().into_iter().map(|(words, _)| words).collect(),
            ),
            Page::Todo | Page::Steps => (
                if self.page == Page::Todo {
                    "Things to do"
                } else {
                    "First steps and practice"
                },
                "Choose by number",
                self.ways().into_iter().map(|(words, _)| words).collect(),
            ),
            Page::Parts(_) => (
                "In other parts of the city",
                "Choose where to go",
                self.ways().into_iter().map(|(words, _)| words).collect(),
            ),
            Page::Places => (
                "Find a place",
                "By its name, or the nearest of a kind",
                self.ways().into_iter().map(|(words, _)| words).collect(),
            ),
            Page::Offers(of, which, _) => (
                match (of, self.offers(of).get(which)) {
                    // Without how far off it is, which was said before.
                    (Of::Parts, Some(part)) => {
                        part.words.rsplit_once(": ").map_or("", |(name, _)| name)
                    }
                    (_, Some(it)) => &it.words,
                    (_, None) => "Things to do",
                },
                "Choose one to be shown the way",
                self.ways().into_iter().map(|(words, _)| words).collect(),
            ),
            Page::HowTo => (
                "How to play",
                "Choose by number",
                self.ways().into_iter().map(|(words, _)| words).collect(),
            ),
            Page::Theme(theme) => (
                (self.whereabouts.handbook.get(theme)).map_or("How to play", |it| &it.title),
                "Choose by number",
                self.ways().into_iter().map(|(words, _)| words).collect(),
            ),
            Page::Topic(theme, place) => {
                let theme = self.whereabouts.handbook.get(theme);
                let mut lines = Vec::new();
                if let Some(topic) = theme.and_then(|theme| theme.topics.get(place)) {
                    // No line says what to choose, so that one stays free.
                    lines.extend([topic.title.clone(), String::new()]);
                    lines.extend(topic.lines.iter().cloned());
                }
                lines.push(self.way_back().to_owned());
                return lines;
            }
            Page::Saves => (
                "Saved games",
                if self.whereabouts.saved.is_empty() {
                    "There are none yet"
                } else {
                    "Choose one to go back to it"
                },
                self.ways().into_iter().map(|(words, _)| words).collect(),
            ),
            Page::Save(place) => (
                self.whereabouts
                    .saved
                    .get(place)
                    .map_or("Saved games", |(_, words)| words),
                if self.whereabouts.plays {
                    "The game you are in is saved by itself first"
                } else {
                    "Choose by number"
                },
                self.ways().into_iter().map(|(words, _)| words).collect(),
            ),
            Page::Report => (
                STOPPED,
                "It says where and why, and nothing of you. Nobody is sent it",
                self.ways().into_iter().map(|(words, _)| words).collect(),
            ),
            Page::Here(from) => {
                let (shown, goes_on) = self.doable(from);
                let mut lines = vec![
                    self.whereabouts.doable.0.to_owned(),
                    "Choose one to do it".to_owned(),
                ];
                let mut number = 0;
                let mut count = |words: &str| {
                    number += 1;
                    format!("{number} {words}")
                };
                lines.extend(shown.iter().map(|one| match one.press {
                    Some(_) => count(&one.words),
                    None => one.words.clone(),
                }));
                if goes_on {
                    lines.push(count("More"));
                }
                if self.whereabouts.about.is_some() {
                    lines.push(count(ABOUT_IT));
                }
                lines.push(self.way_back().to_owned());
                return lines;
            }
            Page::Look(page) => (
                "Your look",
                "Others see you like this",
                look::lines(page, &self.look(settings), self.characters(settings)),
            ),
            Page::Main => (
                "Settings",
                "Choose by number",
                vec![
                    "Screen".to_owned(),
                    "Sound".to_owned(),
                    "Controls".to_owned(),
                    "Keys".to_owned(),
                    "Set everything back".to_owned(),
                    match settings.narration_percent {
                        0 => "Read aloud: off".to_owned(),
                        100 => "Read aloud: on".to_owned(),
                        percent => format!("Read aloud: at {percent}% speed"),
                    },
                    "What you were told".to_owned(),
                    "Say something to those nearby".to_owned(),
                ],
            ),
            Page::Screen => (
                "Settings: screen",
                "Choose a line again for its next value",
                vec![
                    format!("Text size: {}%", settings.text_percent),
                    format!("Dark ground behind text: {}", on(settings.contrast)),
                    format!("View: {} degrees", settings.view_deg),
                    format!("Steady view: {}", settings.steady.words()),
                    format!(
                        "Units: {}",
                        match settings.units {
                            Units::Metric => "metres, kilometres, Celsius",
                            Units::Imperial => "feet, miles, Fahrenheit",
                        }
                    ),
                    // Said in the language itself, for whoever reads no other.
                    format!("Language: {}", settings.language.name()),
                    format!("Colours easy to tell apart: {}", on(settings.easy_colors)),
                    format!("No flashing lights: {}", on(settings.calm_lights)),
                    "More for the screen".to_owned(),
                ],
            ),
            Page::Speed => (
                "Settings: more for the screen",
                "Choose a line again for its next value",
                vec![
                    format!("Show how fast the game is: {}", on(settings.shows_speed)),
                    format!("Less detail on battery: {}", on(settings.spares_battery)),
                    "Write the speed to a file".to_owned(),
                    format!(
                        "Corners round what you can use: {}",
                        settings.framing.words()
                    ),
                    CREDITS.to_owned(),
                ],
            ),
            Page::Credits => (CREDITS, "All of it is named below", Vec::new()),
            Page::Sound => (
                "Settings: sound",
                "Choose a line again for its next value",
                vec![
                    format!("The world: {}%", percent(volumes.effects)),
                    format!("Air, sea and town: {}%", percent(volumes.ambience)),
                    format!("Music: {}%", percent(volumes.music)),
                    format!("Voices: {}%", percent(volumes.voice)),
                    format!("Captions for sounds: {}", on(hearing.captions)),
                    format!("Everything in the middle: {}", on(hearing.mono)),
                    format!("Quiet for the night: {}", on(settings.is_night())),
                    format!("Headphones: {}", on(hearing.outlet == Outlet::Headphones)),
                    format!("Music that follows what happens: {}", on(hearing.score)),
                ],
            ),
            Page::Controls => (
                "Settings: controls",
                "Choose a line again for its next value",
                vec![
                    "Mouse".to_owned(),
                    "Touch screen".to_owned(),
                    format!("Press once to run: {}", on(settings.run_toggles)),
                    "Gamepad".to_owned(),
                    format!(
                        "Press once to crouch, guard and speak: {}",
                        on(settings.holds_toggle)
                    ),
                    format!("Left and right turn you: {}", on(settings.sides_turn)),
                    format!(
                        "Keys for: {}",
                        match settings.hands() {
                            Hands::Both => "both hands",
                            Hands::Left => "the left hand alone",
                            Hands::Right => "the right hand alone",
                            Hands::Own => "your own choice",
                        }
                    ),
                    "Help with driving, climbing and aiming".to_owned(),
                    "Steering wheel or flight stick".to_owned(),
                ],
            ),
            Page::Help => (
                "Settings: help",
                "Choose a line again for its next value",
                vec![
                    "Driving and flying".to_owned(),
                    format!("Walls are climbed without jumping: {}", on(settings.climbs)),
                    format!("Throws go to who is close by: {}", on(settings.aim_help)),
                    format!("Race against: {}", settings.race.words()),
                    "Challenges and missions".to_owned(),
                    format!("Speed of a world of your own: {}%", settings.pace_percent),
                    "Friends".to_owned(),
                    "Physics of a world of your own".to_owned(),
                    format!("Hints for what is new to you: {}", on(settings.hints)),
                ],
            ),
            Page::Travel => (
                "Settings: driving and flying",
                "Choose a line again for its next value",
                vec![
                    format!(
                        "Cars keep their lane and brake in time: {}",
                        on(settings.drive_help)
                    ),
                    format!(
                        "Keys turn the wheel little by little: {}",
                        on(settings.keys_ease)
                    ),
                    format!("Aeroplanes are held steady: {}", on(settings.fly_help)),
                ],
            ),
            Page::World => (
                "Settings: physics",
                "Holds in your own world, or one you moderate",
                settings.world.lines(),
            ),
            Page::Fate => (
                "Settings: life and death",
                "Holds in your own world, or one you moderate",
                settings.world.more_lines(),
            ),
            Page::Mouse => (
                "Settings: mouse",
                "Choose a line again for its next value",
                vec![
                    format!("Looking around: {}%", settings.look_percent),
                    format!("Up looks down: {}", on(settings.inverted)),
                    format!(
                        "The mouse looks around: {}",
                        if settings.mouse_looks {
                            "after a click"
                        } else {
                            "while a button is held"
                        }
                    ),
                ],
            ),
            Page::Gamepad => (
                "Settings: gamepad",
                "Choose a line again for its next value",
                vec![
                    "What the buttons do".to_owned(),
                    format!("Gamepad shakes: {}", on(pad.rumble)),
                    "Sticks and triggers".to_owned(),
                    format!("Right stick moves you: {}", on(pad.swapped)),
                    format!("Looking around: {}%", pad.look_percent),
                    format!("Up looks down: {}", on(pad.inverted)),
                    format!(
                        "All this is for: {}",
                        match self.in_hand.make {
                            Some(make) if settings.pads.has_own(make) => "this gamepad alone",
                            _ => "every gamepad",
                        }
                    ),
                    "Put all this back as it was at first".to_owned(),
                    format!("Played with: {}", pad.hand.words()),
                ],
            ),
            Page::Sticks => {
                hint = self.sticks_now();
                (
                    "Settings: sticks and triggers",
                    &hint,
                    vec![
                        format!("Moving stick at rest within: {}%", pad.move_rest_percent),
                        format!("Looking stick at rest within: {}%", pad.look_rest_percent),
                        format!("Sticks all the way over from: {}%", pad.full_percent),
                        format!("Triggers at rest within: {}%", pad.trigger_rest_percent),
                        format!("Walking: {}", pad.walk.words()),
                        format!("Driving: {}", pad.steer.words()),
                        format!("Flying: {}", pad.fly.words()),
                        format!("Turning the view: {}", pad.look.words()),
                    ],
                )
            }
            Page::Touch => {
                hint = self.tilt_now(settings);
                let mut lines = vec![
                    format!("Looking around: {}%", touch.look_percent),
                    format!("Up looks down: {}", on(touch.inverted)),
                    format!("Touch buttons at the left: {}", on(touch.left_handed)),
                ];
                if self.in_hand.can_tilt {
                    lines.extend([
                        format!("Tilting steers: {}", touch.tilting.words()),
                        format!("Tilted all the way at: {} degrees", touch.tilt_full_deg),
                        format!("Tilting: {}", touch.tilt_curve.words()),
                    ]);
                }
                lines.push(format!(
                    "One thumb does everything: {}",
                    on(touch.one_thumb)
                ));
                ("Settings: touch screen", &hint, lines)
            }
            Page::Buttons(from) => (
                "Settings: buttons",
                "Choose what to put on another button",
                BUTTONS
                    .iter()
                    .skip(from)
                    .take(KEYS_A_PAGE)
                    .map(|(words, _, _, usual)| {
                        format!("{words}: {}", button_name(pad.buttons.button_for(*usual)))
                    })
                    .chain([
                        "More buttons".to_owned(),
                        "Put every button back".to_owned(),
                    ])
                    .collect(),
            ),
            Page::Button(action) => {
                let words = BUTTONS.get(action).map_or("", |(words, ..)| *words);
                return vec![
                    "Settings: buttons".to_owned(),
                    format!("{words}: press the button for it, or Start for none"),
                    "0 Leave it as it is".to_owned(),
                ];
            }
            Page::Rigs => {
                if let Some(learner) = &self.learner {
                    return vec![
                        "Settings: wheel and stick".to_owned(),
                        learner.asks().to_owned(),
                        "1 It has none".to_owned(),
                        "0 Leave it as it is".to_owned(),
                    ];
                }
                let known = |rig: &Rig| {
                    if rig.is_empty() {
                        "not set up"
                    } else {
                        "set up"
                    }
                };
                (
                    "Settings: wheel and stick",
                    "Plug it in, then choose it",
                    vec![
                        format!("Steering wheel and pedals: {}", known(&settings.rigs.wheel)),
                        format!("Flight stick and throttle: {}", known(&settings.rigs.stick)),
                        "Forget both".to_owned(),
                    ],
                )
            }
            Page::Keys(from) => (
                "Settings: keys",
                "Choose what to put on another key",
                ACTIONS
                    .iter()
                    .skip(from)
                    .take(KEYS_A_PAGE)
                    .map(|(words, _, usual)| {
                        format!("{words}: {}", settings.keys.key_for(*usual).words())
                    })
                    .chain(["More keys".to_owned(), "Put every key back".to_owned()])
                    .collect(),
            ),
            Page::Deeds => {
                let deeds = &settings.deeds;
                let mut lines = vec![
                    "What you have done".to_owned(),
                    format!("Challenges finished: {}", deeds.challenges),
                ];
                lines.extend(deeds.lines());
                let (reached, all) = (deeds.reached(), Deeds::MILESTONES);
                lines.push(format!("1 Milestones: {reached} of {all}"));
                lines.push("0 Back".to_owned());
                return lines;
            }
            Page::Milestones => {
                let (reached, all) = (settings.deeds.reached(), Deeds::MILESTONES);
                let mut lines = vec![
                    "Milestones".to_owned(),
                    format!("Reached: {reached} of {all}"),
                ];
                lines.extend(settings.deeds.goals());
                lines.push("0 Back".to_owned());
                return lines;
            }
            Page::Told(from) => {
                let mut lines = vec![
                    "What you were told".to_owned(),
                    if self.told.is_empty() {
                        "Nothing yet".to_owned()
                    } else {
                        "The last first".to_owned()
                    },
                ];
                lines.extend(self.told.iter().skip(from).take(SAID_A_PAGE).cloned());
                if self.told.len() > from + SAID_A_PAGE {
                    lines.push("1 Before that".to_owned());
                }
                lines.push("0 Back".to_owned());
                return lines;
            }
            Page::Key(action) => {
                let words = ACTIONS.get(action).map_or("", |(words, _, _)| *words);
                return vec![
                    "Settings: keys".to_owned(),
                    format!("{words}: press the key for it, or Escape for none"),
                    // For a gamepad or a touch screen, which have no keys.
                    "0 Leave it as it is".to_owned(),
                ];
            }
        };
        let hint = if self.said.is_empty() {
            hint
        } else {
            &self.said
        };
        let mut lines = vec![heading.to_owned(), hint.to_owned()];
        lines.extend(
            choices
                .into_iter()
                .enumerate()
                .map(|(place, words)| format!("{} {words}", place + 1)),
        );
        lines.push(self.way_back().to_owned());
        lines
    }

    fn way_back(&self) -> &'static str {
        if self.page == Page::Welcome && !self.whereabouts.plays {
            "0 Look at the world from above"
        } else if self.before().is_none() {
            "0 Back to the game"
        } else {
            "0 Back"
        }
    }

    /// Takes in what is known of what the player holds.
    pub(crate) fn know(&mut self, in_hand: InHand) {
        self.in_hand = in_hand;
    }

    /// What the sticks do just now, so that the player sees where theirs come to rest.
    fn sticks_now(&self) -> String {
        let of_100 = |share: f32| (share * 100.0).round() as u32;
        match self.in_hand.away {
            Some((moves, looks)) => {
                format!(
                    "Now {}% and {}% from the middle",
                    of_100(moves),
                    of_100(looks)
                )
            }
            None => "Choose a line again for its next value".to_owned(),
        }
    }

    /// How the device is tilted just now.
    fn tilt_now(&self, settings: &Settings) -> String {
        match (settings.touch.tilting, self.in_hand.lean_deg) {
            (Tilting::Off, _) => "Choose a line again for its next value".to_owned(),
            (_, Some(lean_deg)) => {
                format!("Tilted by {} degrees just now", lean_deg.abs().round())
            }
            (_, None) => "Touch the screen, and say yes if you are asked".to_owned(),
        }
    }

    /// Takes what was done with a wheel or a stick that is being shown to the game,
    /// `elapsed_s` seconds after the last.
    pub(crate) fn feel(&mut self, input: &[InputEvent], elapsed_s: f64, settings: &mut Settings) {
        let pressed = input.iter().find_map(|event| match event {
            InputEvent::GamepadButton {
                button,
                pressed: true,
                ..
            } => Some(*button),
            _ => None,
        });
        if let (Page::Button(action), Some(button)) = (self.page, pressed) {
            self.take_button(action, button, settings);
        }
        let learned = self.learner.as_mut().and_then(|learner| {
            let rig = learner.take(input, elapsed_s)?;
            Some((learner.learns, rig))
        });
        if let Some((learns, rig)) = learned {
            self.learned(learns, rig, settings);
        }
    }

    fn learned(&mut self, learns: Learns, rig: Rig, settings: &mut Settings) {
        self.learner = None;
        self.said = if rig.is_empty() {
            "Nothing was set up".to_owned()
        } else {
            "It is set up".to_owned()
        };
        match learns {
            Learns::Wheel => settings.rigs.wheel = rig,
            Learns::Stick => settings.rigs.stick = rig,
        }
    }

    /// Takes a key that was pressed. While [`Menu::takes_any_key`] it is the
    /// key itself, and otherwise what it means.
    pub fn press(&mut self, key: Key, settings: &mut Settings) -> Pressed {
        self.said.clear();
        if let Page::Key(action) = self.page {
            self.take_key(action, key, settings);
            return Pressed::Open;
        }
        let number = match key {
            Key::O => return Pressed::Closed,
            Key::Escape => 0,
            other => match crate::play::digit(other) {
                Some(number) => usize::from(number),
                None => return Pressed::Open,
            },
        };
        if let Page::Button(action) = self.page {
            if number == 0 {
                self.page = Page::Buttons(action / KEYS_A_PAGE * KEYS_A_PAGE);
            }
            return Pressed::Open;
        }
        if let Some(learner) = &mut self.learner {
            match number {
                0 => self.learner = None,
                1 => {
                    let learns = learner.learns;
                    if let Some(rig) = learner.skip() {
                        self.learned(learns, rig, settings);
                    }
                }
                _ => {}
            }
            return Pressed::Open;
        }
        if number == 0 {
            let Some(before) = self.before() else {
                return Pressed::Closed;
            };
            self.page = before;
            return Pressed::Open;
        }
        match self.page {
            Page::Welcome
            | Page::Todo
            | Page::Steps
            | Page::Parts(_)
            | Page::Places
            | Page::Offers(..)
            | Page::HowTo
            | Page::Theme(_)
            | Page::Game
            | Page::More
            | Page::Saves
            | Page::Report
            | Page::Save(_) => {
                return match self.ways().get(number - 1) {
                    Some((_, Way::Out(pressed))) => *pressed,
                    Some((_, Way::Page(page))) => {
                        self.page = *page;
                        Pressed::Open
                    }
                    None => Pressed::Open,
                };
            }
            Page::Here(from) => {
                let (shown, goes_on) = self.doable(from);
                let mut keys = shown.iter().filter_map(|one| one.press);
                let count = keys.clone().count();
                return match keys.nth(number - 1) {
                    Some(key) => Pressed::Press(key),
                    None => {
                        let about = self.whereabouts.about;
                        if goes_on && number == count + 1 {
                            self.page = Page::Here(from + DOABLE_A_PAGE);
                        } else if let Some((theme, place)) = about
                            && number == count + 1 + usize::from(goes_on)
                        {
                            self.page = Page::Topic(theme, place);
                        }
                        Pressed::Open
                    }
                };
            }
            _ => {}
        }
        match (self.page, number) {
            (Page::Main, 8) => return Pressed::Spell(Spelling::Saying),
            (Page::Help, 5) => return Pressed::Challenges,
            (Page::Help, 7) => return Pressed::Friends,
            (Page::Speed, 3) => return Pressed::WriteSpeed,
            _ => self.choose(number, settings),
        }
        Pressed::Open
    }

    fn take_key(&mut self, action: usize, key: Key, settings: &mut Settings) {
        self.page = Page::Keys(action / KEYS_A_PAGE * KEYS_A_PAGE);
        let Some((words, _, usual)) = ACTIONS.get(action) else {
            return;
        };
        if matches!(key, Key::Escape | Key::Digit0) {
            return;
        }
        self.said = if settings.keys.bind(*usual, key) {
            format!("{words}: on {} now", key.words())
        } else {
            format!("{} keeps its meaning", key.words())
        };
    }

    fn take_button(&mut self, action: usize, button: GamepadButton, settings: &mut Settings) {
        self.page = Page::Buttons(action / KEYS_A_PAGE * KEYS_A_PAGE);
        let Some((words, _, _, usual)) = BUTTONS.get(action) else {
            return;
        };
        self.said.clear();
        if settings
            .pads
            .of_mut(self.in_hand.make)
            .buttons
            .bind(*usual, button)
        {
            self.said = format!("{words}: on {} now", button_name(button));
        }
    }

    fn choose_for_pad(&mut self, number: usize, settings: &mut Settings) {
        let pad = settings.pads.of_mut(self.in_hand.make);
        match (self.page, number) {
            (Page::Gamepad, 2) => pad.rumble = !pad.rumble,
            (Page::Gamepad, 4) => pad.swapped = !pad.swapped,
            (Page::Gamepad, 5) => pad.look_percent = after(&LOOK_PERCENT, pad.look_percent),
            (Page::Gamepad, 6) => pad.inverted = !pad.inverted,
            (Page::Gamepad, 9) => pad.hand = pad.hand.next(),
            (Page::Gamepad, 8) => {
                *pad = PadProfile::default();
                "Everything is as it was at first".clone_into(&mut self.said);
            }
            (Page::Sticks, 1) => {
                pad.move_rest_percent = after(&STICK_REST_PERCENT, pad.move_rest_percent);
            }
            (Page::Sticks, 2) => {
                pad.look_rest_percent = after(&STICK_REST_PERCENT, pad.look_rest_percent);
            }
            (Page::Sticks, 3) => pad.full_percent = after(&STICK_FULL_PERCENT, pad.full_percent),
            (Page::Sticks, 4) => {
                pad.trigger_rest_percent = after(&TRIGGER_REST_PERCENT, pad.trigger_rest_percent);
            }
            (Page::Sticks, 5) => pad.walk = pad.walk.next(),
            (Page::Sticks, 6) => pad.steer = pad.steer.next(),
            (Page::Sticks, 7) => pad.fly = pad.fly.next(),
            (Page::Sticks, 8) => pad.look = pad.look.next(),
            _ => {}
        }
    }

    fn choose_for_touch(&mut self, number: usize, settings: &mut Settings) {
        let touch = &mut settings.touch;
        match number {
            1 => touch.look_percent = after(&LOOK_PERCENT, touch.look_percent),
            2 => touch.inverted = !touch.inverted,
            3 => touch.left_handed = !touch.left_handed,
            4 if self.in_hand.can_tilt => touch.tilting = touch.tilting.next(),
            5 if self.in_hand.can_tilt => {
                touch.tilt_full_deg = after(&TILT_FULL_DEG, touch.tilt_full_deg);
            }
            6 if self.in_hand.can_tilt => touch.tilt_curve = touch.tilt_curve.next(),
            number if number == if self.in_hand.can_tilt { 7 } else { 4 } => {
                touch.one_thumb = !touch.one_thumb;
            }
            _ => {}
        }
    }

    fn choose(&mut self, number: usize, settings: &mut Settings) {
        let volumes = &mut settings.hearing.volumes;
        let louder = |gain: &mut f32| *gain = after(&VOLUME_PERCENT, percent(*gain)) as f32 / 100.0;
        match (self.page, number) {
            (Page::Main, 1) => self.page = Page::Screen,
            (Page::Main, 2) => self.page = Page::Sound,
            (Page::Main, 3) => self.page = Page::Controls,
            (Page::Main, 4) => self.page = Page::Keys(0),
            (Page::Main, 5) => {
                // How they look, how far they came with their first steps and what they have
                // done is not something to be put right.
                *settings = Settings {
                    look: settings.look,
                    character: settings.character.take(),
                    books: settings.books.clone(),
                    first_steps: std::mem::take(&mut settings.first_steps),
                    deeds: std::mem::take(&mut settings.deeds),
                    ..Settings::default()
                };
                "Everything is as it was at first".clone_into(&mut self.said);
            }
            (Page::Main, 6) => {
                settings.narration_percent = after(&NARRATOR_PERCENT, settings.narration_percent);
            }
            (Page::Main, 7) => self.page = Page::Told(0),
            (Page::Deeds, 1) => self.page = Page::Milestones,
            (Page::Look(page), number) => {
                let (look, characters) = (self.look(settings), self.characters(settings));
                match look::choose(page, number, &look, characters) {
                    Chosen::Look(look) => settings.look = Some(look),
                    Chosen::Character(character) => settings.character = character,
                    Chosen::Page(page) => self.page = Page::Look(page),
                    Chosen::Nothing => {}
                }
            }
            (Page::Told(from), 1) if self.told.len() > from + SAID_A_PAGE => {
                self.page = Page::Told(from + SAID_A_PAGE);
            }
            (Page::Screen, 1) => {
                settings.text_percent = after(&TEXT_PERCENT, settings.text_percent);
            }
            (Page::Screen, 2) => settings.contrast = !settings.contrast,
            (Page::Screen, 3) => settings.view_deg = after(&VIEW_DEG, settings.view_deg),
            (Page::Screen, 4) => settings.steady = settings.steady.next(),
            (Page::Screen, 5) => {
                settings.units = match settings.units {
                    Units::Metric => Units::Imperial,
                    Units::Imperial => Units::Metric,
                };
            }
            (Page::Screen, 6) => settings.language = settings.language.next(),
            (Page::Screen, 7) => settings.easy_colors = !settings.easy_colors,
            (Page::Screen, 8) => settings.calm_lights = !settings.calm_lights,
            (Page::Screen, 9) => self.page = Page::Speed,
            (Page::Speed, 1) => settings.shows_speed = !settings.shows_speed,
            (Page::Speed, 4) => settings.framing = settings.framing.next(),
            (Page::Speed, 5) => self.page = Page::Credits,
            (Page::Speed, 2) => settings.spares_battery = !settings.spares_battery,
            (Page::Sound, 1) => louder(&mut volumes.effects),
            (Page::Sound, 2) => louder(&mut volumes.ambience),
            (Page::Sound, 3) => louder(&mut volumes.music),
            (Page::Sound, 4) => louder(&mut volumes.voice),
            (Page::Sound, 5) => settings.hearing.captions = !settings.hearing.captions,
            (Page::Sound, 6) => settings.hearing.mono = !settings.hearing.mono,
            (Page::Sound, 7) => settings.set_night(!settings.is_night()),
            (Page::Sound, 8) => {
                settings.hearing.outlet = match settings.hearing.outlet {
                    Outlet::Speakers => Outlet::Headphones,
                    Outlet::Headphones => Outlet::Speakers,
                };
            }
            (Page::Sound, 9) => settings.hearing.score = !settings.hearing.score,
            (Page::Controls, 1) => self.page = Page::Mouse,
            (Page::Controls, 2) => self.page = Page::Touch,
            (Page::Controls, 3) => settings.run_toggles = !settings.run_toggles,
            (Page::Controls, 4) => self.page = Page::Gamepad,
            (Page::Controls, 5) => settings.holds_toggle = !settings.holds_toggle,
            (Page::Controls, 6) => settings.sides_turn = !settings.sides_turn,
            (Page::Controls, 8) => self.page = Page::Help,
            (Page::Controls, 9) => self.page = Page::Rigs,
            (Page::Rigs, 1) => self.learner = Some(Learner::new(Learns::Wheel)),
            (Page::Rigs, 2) => self.learner = Some(Learner::new(Learns::Stick)),
            (Page::Rigs, 3) => settings.rigs = Rigs::default(),
            (Page::Help, 1) => self.page = Page::Travel,
            (Page::Travel, 1) => settings.drive_help = !settings.drive_help,
            (Page::Travel, 2) => settings.keys_ease = !settings.keys_ease,
            (Page::Travel, 3) => settings.fly_help = !settings.fly_help,
            (Page::Help, 2) => settings.climbs = !settings.climbs,
            (Page::Help, 3) => settings.aim_help = !settings.aim_help,
            (Page::Help, 4) => settings.race = settings.race.next(),
            (Page::Help, 6) => settings.pace_percent = after(&PACE_PERCENT, settings.pace_percent),
            (Page::Help, 8) => self.page = Page::World,
            (Page::World, 9) => self.page = Page::Fate,
            (Page::Fate, number) => settings.world.choose_more(number),
            (Page::World, number) => settings.world.choose(number),
            (Page::Help, 9) => {
                settings.hints = !settings.hints;
                // Whoever wants them again gets all of them.
                settings.hints_seen.clear();
            }
            (Page::Mouse, 1) => {
                settings.look_percent = after(&LOOK_PERCENT, settings.look_percent);
            }
            (Page::Mouse, 2) => settings.inverted = !settings.inverted,
            (Page::Mouse, 3) => settings.mouse_looks = !settings.mouse_looks,
            (Page::Gamepad, 1) => self.page = Page::Buttons(0),
            (Page::Gamepad, 3) => self.page = Page::Sticks,
            (Page::Gamepad, 7) => match self.in_hand.make {
                Some(make) => {
                    let own = settings.pads.has_own(make);
                    settings.pads.set_own(make, !own);
                }
                None => {
                    "Use the gamepad first, so that it is known".clone_into(&mut self.said);
                }
            },
            (Page::Gamepad | Page::Sticks, number) => self.choose_for_pad(number, settings),
            (Page::Touch, number) => self.choose_for_touch(number, settings),
            (Page::Controls, 7) => settings.set_hands(match settings.hands() {
                Hands::Both => Hands::Left,
                Hands::Left => Hands::Right,
                Hands::Right | Hands::Own => Hands::Both,
            }),
            (Page::Buttons(from), number) => {
                let shown = BUTTONS.len().saturating_sub(from).min(KEYS_A_PAGE);
                if number <= shown {
                    self.page = Page::Button(from + number - 1);
                } else if number == shown + 1 {
                    let next = from + KEYS_A_PAGE;
                    self.page = Page::Buttons(if next < BUTTONS.len() { next } else { 0 });
                } else if number == shown + 2 {
                    settings.pads.of_mut(self.in_hand.make).buttons.reset();
                    "Every button is back where it was".clone_into(&mut self.said);
                }
            }
            (Page::Keys(from), number) => {
                let shown = ACTIONS.len().saturating_sub(from).min(KEYS_A_PAGE);
                if number <= shown {
                    self.page = Page::Key(from + number - 1);
                } else if number == shown + 1 {
                    let next = from + KEYS_A_PAGE;
                    self.page = Page::Keys(if next < ACTIONS.len() { next } else { 0 });
                } else if number == shown + 2 {
                    settings.keys.reset();
                    "Every key is back where it was".clone_into(&mut self.said);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_session::Feature;

    fn press(menu: &mut Menu, settings: &mut Settings, keys: &[Key]) -> Pressed {
        let mut pressed = Pressed::Open;
        for key in keys {
            pressed = menu.press(*key, settings);
        }
        pressed
    }

    #[test]
    fn a_place_can_be_looked_for_without_a_keyboard() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        let pressed = press(&mut menu, &mut settings, &[Key::Digit8]);
        assert_eq!(pressed, Pressed::Spell(Spelling::Saying));
        let mut menu = Menu::new().at_game(whereabouts(true, DoorStands::Shut, false));
        let pressed = press(&mut menu, &mut settings, &[Key::Digit5, Key::Digit1]);
        assert_eq!(pressed, Pressed::Spell(Spelling::Finding));
    }

    #[test]
    fn a_wheel_is_shown_to_the_game_and_forgotten() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        let keys = [Key::Digit3, Key::Digit9, Key::Digit1];
        press(&mut menu, &mut settings, &keys);
        assert!(menu.lines(&settings)[1].starts_with("Turn the wheel"));
        let turned = |value: f32| InputEvent::DeviceAxis {
            gamepad: 0,
            make: 7,
            axis: 0,
            value,
        };
        menu.feel(&[turned(0.0), turned(1.0)], 0.1, &mut settings);
        for _ in 0..10 {
            menu.feel(&[], 0.1, &mut settings);
        }
        assert!(menu.lines(&settings)[1].starts_with("Press the pedal"));
        // It has no pedals.
        press(&mut menu, &mut settings, &[Key::Digit1, Key::Digit1]);
        let lines = menu.lines(&settings);
        assert_eq!(lines[1], "It is set up");
        assert_eq!(lines[2], "1 Steering wheel and pedals: set up");
        press(&mut menu, &mut settings, &[Key::Digit3]);
        assert_eq!(settings.rigs, Rigs::default());
    }

    #[test]
    fn whose_work_the_map_is_can_be_read_again() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        let to_credits = [Key::Digit1, Key::Digit9, Key::Digit5];
        press(&mut menu, &mut settings, &to_credits);
        assert!(menu.shows_credits());
        assert_eq!(menu.lines(&settings)[0], "Whose work the map is");
        press(&mut menu, &mut settings, &[Key::Digit0]);
        assert!(!menu.shows_credits());
        assert_eq!(menu.lines(&settings)[0], "Settings: more for the screen");
    }

    #[test]
    fn a_line_goes_round_its_values() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        press(&mut menu, &mut settings, &[Key::Digit1, Key::Digit1]);
        assert_eq!(settings.text_percent, 120);
        assert_eq!(menu.lines(&settings)[2], "1 Text size: 120%");
        press(&mut menu, &mut settings, &[Key::Digit1; 5]);
        assert_eq!(settings.text_percent, 100);
        press(
            &mut menu,
            &mut settings,
            &[Key::Digit0, Key::Digit2, Key::Digit3],
        );
        assert_eq!(settings.hearing.volumes.music, 0.0);
        press(&mut menu, &mut settings, &[Key::Digit3; 2]);
        assert_eq!(settings.hearing.volumes.music, 0.4);
        press(&mut menu, &mut settings, &[Key::Digit8, Key::Digit9]);
        assert_eq!(settings.hearing.outlet, Outlet::Headphones);
        assert!(!settings.hearing.score);
        assert_eq!(menu.lines(&settings)[9], "8 Headphones: on");
        press(&mut menu, &mut settings, &[Key::Digit8]);
        assert_eq!(settings.hearing.outlet, Outlet::Speakers);
        let closed = press(&mut menu, &mut settings, &[Key::Digit0, Key::Escape]);
        assert_eq!(closed, Pressed::Closed);
    }

    #[test]
    fn a_key_is_chosen_by_pressing_it() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        // The keys, the second page, its third line: "Use".
        press(
            &mut menu,
            &mut settings,
            &[Key::Digit4, Key::Digit6, Key::Digit3],
        );
        assert!(menu.takes_any_key());
        press(&mut menu, &mut settings, &[Key::J]);
        assert!(!menu.takes_any_key());
        assert_eq!(settings.keys.key_for(Key::E), Key::J);
        let lines = menu.lines(&settings);
        assert_eq!(lines[1], "Use: on J now");
        assert_eq!(lines[4], "3 Use: J");
        press(&mut menu, &mut settings, &[Key::Digit3, Key::Escape]);
        assert_eq!(settings.keys.key_for(Key::E), Key::J);
        press(&mut menu, &mut settings, &[Key::Digit7]);
        assert!(settings.keys.is_usual());
    }

    #[test]
    fn the_keys_go_from_hand_to_hand_and_back_and_are_kept() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        press(&mut menu, &mut settings, &[Key::Digit3]);
        for hands in [Hands::Left, Hands::Right, Hands::Both] {
            press(&mut menu, &mut settings, &[Key::Digit7]);
            assert_eq!(settings.hands(), hands);
            let mut kept = Settings::default();
            kept.read(&settings.to_text());
            assert_eq!(kept, settings);
        }
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn what_was_told_is_read_again_the_last_first() {
        let told: Vec<String> = (1..=8).map(|n| format!("News {n}")).collect();
        let (mut menu, mut settings) = (Menu::with_told(told.iter()), Settings::default());
        press(&mut menu, &mut settings, &[Key::Digit7]);
        let lines = menu.lines(&settings);
        assert_eq!((lines[2].as_str(), lines.len()), ("News 8", 10));
        press(&mut menu, &mut settings, &[Key::Digit1]);
        assert_eq!(
            menu.lines(&settings)[2..],
            ["News 2", "News 1", "0 Back"].map(str::to_owned)
        );
        press(&mut menu, &mut settings, &[Key::Digit1, Key::Digit0]);
        assert_eq!(menu.lines(&settings)[0], "Settings");
    }

    #[test]
    fn every_page_fits_a_list_and_every_action_is_on_one() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        press(&mut menu, &mut settings, &[Key::Digit4]);
        let mut seen = 0;
        for _ in 0..ACTIONS.len().div_ceil(KEYS_A_PAGE) {
            let lines = menu.lines(&settings);
            // What a phone's screen has room for.
            assert!(lines.len() <= 10, "{lines:?}");
            seen += lines.len() - 5;
            press(&mut menu, &mut settings, &[Key::Digit6]);
        }
        assert_eq!(seen, ACTIONS.len());
    }

    #[test]
    fn a_gamepad_gets_its_own_settings_and_shows_where_its_sticks_are() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        press(&mut menu, &mut settings, &[Key::Digit3, Key::Digit4]);
        press(&mut menu, &mut settings, &[Key::Digit7]);
        assert!(menu.lines(&settings)[1].starts_with("Use the gamepad first"));
        menu.know(InHand {
            make: Some(7),
            away: Some((0.04, 0.0)),
            ..InHand::default()
        });
        let line = |menu: &Menu, settings: &Settings, at: usize| menu.lines(settings)[at].clone();
        assert!(line(&menu, &settings, 8).ends_with("every gamepad"));
        press(&mut menu, &mut settings, &[Key::Digit7, Key::Digit3]);
        assert_eq!(line(&menu, &settings, 1), "Now 4% and 0% from the middle");
        press(&mut menu, &mut settings, &[Key::Digit1, Key::Digit6]);
        assert_eq!(settings.pads.of(Some(7)).move_rest_percent, 20);
        assert_eq!(settings.pads.every, PadProfile::default());
        assert!(line(&menu, &settings, 7).ends_with("Driving: a little finer in the middle"));
        press(&mut menu, &mut settings, &[Key::Digit0]);
        assert!(line(&menu, &settings, 8).ends_with("this gamepad alone"));
        // Put back, it still has settings of its own, until those are taken away.
        press(&mut menu, &mut settings, &[Key::Digit8]);
        assert_eq!(settings.pads.of(Some(7)), &PadProfile::default());
        assert!(settings.pads.has_own(7));
        press(&mut menu, &mut settings, &[Key::Digit7]);
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn tilting_is_offered_only_where_something_feels_it() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        press(&mut menu, &mut settings, &[Key::Digit3, Key::Digit2]);
        assert_eq!(menu.lines(&settings).len(), 7);
        press(&mut menu, &mut settings, &[Key::Digit5]);
        assert_eq!(settings, Settings::default());
        let mut in_hand = InHand {
            can_tilt: true,
            ..InHand::default()
        };
        menu.know(in_hand);
        press(&mut menu, &mut settings, &[Key::Digit4, Key::Digit5]);
        assert_eq!(settings.touch.tilting, Tilting::Ground);
        let lines = menu.lines(&settings);
        assert!(lines[1].starts_with("Touch the screen"));
        assert_eq!(lines[5], "4 Tilting steers: on roads and water");
        assert_eq!(lines[6], "5 Tilted all the way at: 40 degrees");
        in_hand.lean_deg = Some(-12.4);
        menu.know(in_hand);
        assert_eq!(menu.lines(&settings)[1], "Tilted by 12 degrees just now");
    }

    #[test]
    fn a_button_is_chosen_by_pressing_it_and_start_leaves_it() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        let keys = [Key::Digit3, Key::Digit4, Key::Digit1, Key::Digit3];
        press(&mut menu, &mut settings, &keys);
        assert!(menu.takes_any_button());
        let down = |button| InputEvent::GamepadButton {
            gamepad: 0,
            button,
            pressed: true,
        };
        menu.feel(&[down(GamepadButton::RightTrigger)], 0.1, &mut settings);
        assert!(!menu.takes_any_button());
        let lines = menu.lines(&settings);
        assert_eq!(lines[1], "Use: on RT now");
        assert_eq!(lines[4], "3 Use: RT");
        press(&mut menu, &mut settings, &[Key::Digit3]);
        menu.feel(&[down(GamepadButton::Start)], 0.1, &mut settings);
        assert!(!menu.takes_any_button());
        let now = settings.pads.every.buttons.button_for(GamepadButton::West);
        assert_eq!(now, GamepadButton::RightTrigger);
        press(&mut menu, &mut settings, &[Key::Digit3, Key::Digit0]);
        press(&mut menu, &mut settings, &[Key::Digit7]);
        assert!(settings.pads.every.buttons.is_usual());
    }

    #[test]
    fn whom_to_race_is_chosen_and_the_runs_are_opened_without_a_keyboard() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        let keys = [Key::Digit3, Key::Digit8, Key::Digit4];
        press(&mut menu, &mut settings, &keys);
        assert_eq!(settings.race, crate::play::runs::Race::Last);
        assert_eq!(menu.lines(&settings)[5], "4 Race against: your last run");
        let pressed = press(&mut menu, &mut settings, &[Key::Digit5]);
        assert_eq!(pressed, Pressed::Challenges);
    }

    #[test]
    fn friends_are_found_without_a_keyboard() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        press(&mut menu, &mut settings, &[Key::Digit3, Key::Digit8]);
        assert_eq!(menu.lines(&settings)[8], "7 Friends");
        let pressed = press(&mut menu, &mut settings, &[Key::Digit7]);
        assert_eq!(pressed, Pressed::Friends);
    }

    fn whereabouts(plays: bool, door: DoorStands, in_browser: bool) -> Whereabouts {
        let name = |key: Key| Some(key.words().to_owned());
        Whereabouts {
            plays,
            door,
            in_browser,
            look: None,
            characters: Vec::new(),
            doable: crate::doable::doable(ow_session::PlayerActivity::OnFoot, &name),
            names: vec![(Key::M, "M".to_owned())],
            saved: Vec::new(),
            todo: Todo::default(),
            handbook: crate::handbook::handbook(ow_session::PlayerActivity::OnFoot, &|_, key| {
                name(key)
            }),
            about: Some((0, 0)),
            reported: false,
        }
    }

    #[test]
    fn the_speed_is_shown_and_written_down() {
        let (mut menu, mut settings) = (Menu::new(), Settings::default());
        press(&mut menu, &mut settings, &[Key::Digit1, Key::Digit9]);
        assert_eq!(menu.lines(&settings)[2], "1 Show how fast the game is: off");
        press(&mut menu, &mut settings, &[Key::Digit1, Key::Digit2]);
        assert!(settings.shows_speed && !settings.spares_battery);
        let pressed = press(&mut menu, &mut settings, &[Key::Digit3]);
        assert_eq!(pressed, Pressed::WriteSpeed);
        press(&mut menu, &mut settings, &[Key::Digit0]);
        assert_eq!(menu.lines(&settings)[0], "Settings: screen");
    }

    #[test]
    fn a_report_of_a_stop_is_kept_or_thrown_away() {
        for plays in [true, false] {
            let mut settings = Settings::default();
            let door = if plays {
                DoorStands::Inside
            } else {
                DoorStands::Outside
            };
            let mut at = whereabouts(plays, door, true);
            let mut menu = Menu::new().at_game(at.clone());
            let without = [menu.lines(&settings), {
                press(&mut menu, &mut settings, &[Key::Digit9]);
                menu.lines(&settings)
            }];
            assert!(!without.concat().iter().any(|line| line.contains(STOPPED)));
            at.reported = true;
            let mut menu = Menu::new().at_game(at);
            let is_there = |menu: &Menu| {
                let lines = menu.lines(&Settings::default());
                let line = lines.iter().find(|line| line.ends_with(STOPPED));
                line.map(|line| line.as_bytes()[0] - b'0')
            };
            if is_there(&menu).is_none() {
                press(&mut menu, &mut settings, &[Key::Digit9]);
            }
            let number = is_there(&menu).unwrap();
            let key = [Key::Digit1, Key::Digit2, Key::Digit3, Key::Digit4]
                .into_iter()
                .chain([Key::Digit5, Key::Digit6, Key::Digit7, Key::Digit8])
                .nth(usize::from(number) - 1);
            press(&mut menu, &mut settings, &[key.unwrap()]);
            assert_eq!(menu.lines(&settings)[0], STOPPED);
            let kept = press(&mut menu.clone(), &mut settings, &[Key::Digit1]);
            assert_eq!(kept, Pressed::Report(true));
            let gone = press(&mut menu, &mut settings, &[Key::Digit2]);
            assert_eq!(gone, Pressed::Report(false));
        }
    }

    #[test]
    fn the_menu_leads_to_everything_and_back() {
        let mut settings = Settings::default();
        let open = |door, in_browser| Menu::new().at_game(whereabouts(true, door, in_browser));
        let mut menu = open(DoorStands::Inside, false);
        let lines = menu.lines(&settings);
        assert_eq!((lines[0].as_str(), lines.len()), ("Menu", 12));
        assert_eq!(lines[5], "4 Map: M");
        assert_eq!(lines[11], "0 Back to the game");
        let map = press(&mut menu, &mut settings, &[Key::Digit4]);
        assert_eq!(map, Pressed::Press(Key::M));
        // The settings are a step further in.
        press(&mut menu, &mut settings, &[Key::Digit8, Key::Digit2]);
        assert_eq!(menu.lines(&settings)[0], "Settings: sound");
        let back = [Key::Escape, Key::Escape];
        assert_eq!(press(&mut menu, &mut settings, &back), Pressed::Open);
        assert_eq!(menu.lines(&settings)[0], "Menu");
        press(&mut menu, &mut settings, &[Key::Digit9]);
        let lines = menu.lines(&settings);
        assert_eq!(
            lines[4..],
            [
                "3 Save the game",
                "4 Saved games",
                "5 Step out of the world",
                "6 Pictures and films",
                "7 Build a place",
                "8 Pins and heights",
                "9 Leave the game",
                "0 Back"
            ]
        );
        let left = press(&mut menu, &mut settings, &[Key::Digit9]);
        assert_eq!(left, Pressed::Leave);
        let closed = press(&mut menu, &mut settings, &[Key::Escape, Key::Escape]);
        assert_eq!(closed, Pressed::Closed);
        // Whoever plays in a page closes the page.
        let mut menu = open(DoorStands::Shut, true);
        press(&mut menu, &mut settings, &[Key::Digit9]);
        let nothing = press(&mut menu, &mut settings, &[Key::Digit6, Key::Digit8]);
        assert_eq!((nothing, menu.lines(&settings).len()), (Pressed::Open, 10));
        // There the page has room for the way to the credits.
        press(&mut menu, &mut settings, &[Key::Digit7]);
        assert!(menu.shows_credits());
        press(&mut menu, &mut settings, &[Key::Digit0]);
        assert_eq!(menu.lines(&settings).len(), 10);
        // Opened by themselves the settings close at once.
        let closed = press(&mut Menu::new(), &mut settings, &[Key::Escape]);
        assert_eq!(closed, Pressed::Closed);
    }

    #[test]
    fn a_saved_game_is_gone_back_to_from_the_list() {
        let mut settings = Settings::default();
        let game = |slot| StoredGame {
            slot,
            world_seconds: 0.0,
            at_rad: (0.6, -2.0),
            money_cents: 0,
        };
        let saved = vec![
            (game(SaveSlot::Asked), "Saved by you".to_owned()),
            (game(SaveSlot::Apart(2)), "Kept apart".to_owned()),
        ];
        let open = |plays| {
            let door = if plays {
                DoorStands::Inside
            } else {
                DoorStands::Outside
            };
            let at = Whereabouts {
                saved: saved.clone(),
                ..whereabouts(plays, door, false)
            };
            Menu::new().at_game(at)
        };
        let mut menu = open(true);
        press(&mut menu, &mut settings, &[Key::Digit9, Key::Digit4]);
        let lines = menu.lines(&settings);
        assert_eq!(lines[0], "Saved games");
        assert_eq!(lines[3..], ["2 Saved by you", "3 Kept apart", "0 Back"]);
        // The one that was asked for is written over by itself.
        press(&mut menu, &mut settings, &[Key::Digit2]);
        assert_eq!(menu.lines(&settings)[2..], ["1 Go on from there", "0 Back"]);
        press(&mut menu, &mut settings, &[Key::Digit0, Key::Digit3]);
        assert_eq!(menu.lines(&settings).len(), 5);
        let over = press(&mut menu, &mut settings, &[Key::Digit2]);
        assert_eq!(over, Pressed::Save(SaveWish::Over(SaveSlot::Apart(2))));
        let back = press(&mut menu, &mut settings, &[Key::Digit1]);
        assert_eq!(back, Pressed::Save(SaveWish::Back(SaveSlot::Apart(2))));
        press(&mut menu, &mut settings, &[Key::Digit0]);
        let apart = press(&mut menu, &mut settings, &[Key::Digit1]);
        assert_eq!(apart, Pressed::Save(SaveWish::Apart));
        // From outside the world nothing is there to be kept.
        let mut menu = open(false);
        let to_them = menu.lines(&settings);
        assert_eq!(to_them[6], "5 Saved games");
        press(&mut menu, &mut settings, &[Key::Digit5]);
        assert_eq!(menu.lines(&settings)[2], "1 Saved by you");
        press(&mut menu, &mut settings, &[Key::Digit0]);
        assert_eq!(menu.lines(&settings)[0], "Menu");
    }

    #[test]
    fn a_character_of_a_mod_is_chosen_and_kept() {
        let mut settings = Settings::default();
        let mut menu = Menu::new().at_game(Whereabouts {
            characters: vec![("zoo/cat".to_owned(), "Cat (Zoo)".to_owned())],
            ..whereabouts(true, DoorStands::Shut, false)
        });
        // To the last page of it.
        let keys = [
            Key::Digit9,
            Key::Digit1,
            Key::Digit7,
            Key::Digit8,
            Key::Digit6,
        ];
        press(&mut menu, &mut settings, &keys);
        assert_eq!(menu.lines(&settings)[5], "4 Character: none");
        press(&mut menu, &mut settings, &[Key::Digit4]);
        assert_eq!(menu.lines(&settings)[5], "4 Character: Cat (Zoo)");
        let mut again = Settings::default();
        again.read(&settings.to_text());
        assert_eq!(again.character.as_deref(), Some("zoo/cat"));
        press(&mut menu, &mut settings, &[Key::Digit4]);
        assert_eq!(settings.character, None);
    }

    #[test]
    fn a_player_chooses_how_they_look_and_keeps_it() {
        let mut settings = Settings::default();
        let own = Guise::invented(77).of_usual_height();
        let mut menu = Menu::new().at_game(Whereabouts {
            look: Some(own),
            ..whereabouts(true, DoorStands::Shut, false)
        });
        assert!(!menu.shows_look());
        press(&mut menu, &mut settings, &[Key::Digit9, Key::Digit1]);
        assert!(menu.shows_look());
        assert_eq!(menu.lines(&settings)[0], "Your look");
        assert_eq!(settings.look, None, "only looked at so far");
        press(&mut menu, &mut settings, &[Key::Digit4]);
        let chosen = settings.look.unwrap();
        assert_ne!(chosen, own, "other hair");
        let hair = Feature::Hair;
        assert_eq!(chosen.with(hair, own.kind(hair)), own, "and nothing else");
        // It is still theirs after everything else is put back.
        let keys = [Key::Escape, Key::Escape, Key::Digit8, Key::Digit5];
        press(&mut menu, &mut settings, &keys);
        assert_eq!(settings.look, Some(chosen));
        let mut again = Settings::default();
        again.read(&settings.to_text());
        assert_eq!(again.look, Some(chosen));
    }

    #[test]
    fn what_can_be_done_is_done_from_the_list() {
        let mut settings = Settings::default();
        let mut menu = Menu::new().at_doable(whereabouts(true, DoorStands::Shut, false));
        let lines = menu.lines(&settings);
        assert_eq!(lines[0], "On foot");
        assert_eq!(lines[2], "Walk: W A S D", "that is for the hands");
        assert_eq!(lines[5], "1 Use what is near: E");
        let used = press(&mut menu, &mut settings, &[Key::Digit1]);
        assert_eq!(used, Pressed::Press(Key::E));
        // Every page fits a low screen and every line of the last can be left again.
        let mut pages = 1;
        while let Some(more) = menu
            .lines(&settings)
            .iter()
            .find_map(|line| line.strip_suffix(" More")?.parse::<usize>().ok())
        {
            let digits = [Key::Digit1, Key::Digit2, Key::Digit3, Key::Digit4];
            let digits = [&digits[..], &[Key::Digit5, Key::Digit6, Key::Digit7]].concat();
            press(&mut menu, &mut settings, &[digits[more - 1]]);
            assert!(menu.lines(&settings).len() <= 11);
            pages += 1;
        }
        assert!(pages > 1);
        for _ in 1..pages {
            let back = press(&mut menu, &mut settings, &[Key::Digit0]);
            assert_eq!(back, Pressed::Open);
        }
        let closed = press(&mut menu, &mut settings, &[Key::Digit0]);
        assert_eq!(closed, Pressed::Closed);
    }

    #[test]
    fn whoever_has_just_come_chooses_how_to_begin() {
        let mut settings = Settings::default();
        let new = whereabouts(false, DoorStands::Outside, false);
        let mut menu = Menu::new().at_welcome(new.clone());
        assert_eq!(
            menu.lines(&settings),
            [
                "Welcome",
                "Choose by number",
                "1 Step in, and show me how to play",
                "2 Step in, and leave me to it",
                "3 Settings: text, sound, controls",
                "0 Look at the world from above"
            ]
        );
        press(&mut menu, &mut settings, &[Key::Digit3, Key::Digit2]);
        assert_eq!(menu.lines(&settings)[0], "Settings: sound");
        press(&mut menu, &mut settings, &[Key::Digit0, Key::Digit0]);
        assert_eq!(menu.lines(&settings)[0], "Welcome");
        let shown = press(&mut menu, &mut settings, &[Key::Digit1]);
        assert_eq!(shown, Pressed::StepIn(true));
        let closed = press(&mut menu, &mut settings, &[Key::Escape]);
        assert_eq!(closed, Pressed::Closed);
        // Whoever was here before goes on where they were.
        let game = StoredGame {
            slot: SaveSlot::Asked,
            world_seconds: 0.0,
            at_rad: (0.6, -2.0),
            money_cents: 0,
        };
        let mut menu = Menu::new().at_welcome(Whereabouts {
            saved: vec![(game, "Saved by you".to_owned())],
            ..new
        });
        let lines = menu.lines(&settings);
        assert_eq!((&*lines[0], &*lines[2]), ("Welcome back", "1 Saved by you"));
        let back = press(&mut menu, &mut settings, &[Key::Digit1]);
        assert_eq!(back, Pressed::Save(SaveWish::Back(SaveSlot::Asked)));
        // In a world of others there is nothing to step into.
        let joined = whereabouts(true, DoorStands::Shut, false);
        let mut menu = Menu::new().at_welcome(joined);
        assert_eq!(menu.lines(&settings)[5], "0 Back to the game");
        let shown = press(&mut menu, &mut settings, &[Key::Digit1]);
        assert_eq!(shown, Pressed::ShowRound(true));
    }

    fn offers(words: &str, from: usize, count: usize) -> Offers {
        Offers {
            words: words.to_owned(),
            places: (from..from + count)
                .map(|n| (n, format!("Thing {n}: 210 m")))
                .collect(),
        }
    }

    #[test]
    fn what_there_is_to_do_is_in_the_menu() {
        let mut settings = Settings::default();
        let kinds = ["People", "Vehicles", "Sea", "Sights"]
            .into_iter()
            .enumerate();
        let kinds: Vec<Offers> = (kinds.map(|(n, words)| offers(words, n * 20, 10))).collect();
        let open = |steps| {
            Menu::new().at_game(Whereabouts {
                todo: Todo {
                    steps,
                    practice: Some(Stands::Off),
                    kinds: kinds.clone(),
                    parts: vec![offers("Hills: 9.0 km", 100, 2)],
                    ..Todo::default()
                },
                ..whereabouts(true, DoorStands::Inside, false)
            })
        };
        let mut menu = open(Stands::Off);
        assert!(menu.is_at_game());
        press(&mut menu, &mut settings, &[Key::Digit6]);
        let lines = menu.lines(&settings);
        // The most there can be, which still fits.
        assert_eq!(lines.len(), 12);
        assert_eq!(lines[2], "1 First steps and practice");
        assert_eq!(lines[4], "3 People");
        assert_eq!(lines[8], "7 What is on in town, on your phone");
        assert_eq!(lines[9], "8 In other parts of the city");
        // A kind has pages of its own, and 0 goes back a page.
        press(&mut menu, &mut settings, &[Key::Digit4]);
        let lines = menu.lines(&settings);
        assert_eq!((&*lines[0], &*lines[2]), ("Vehicles", "1 Thing 20: 210 m"));
        press(&mut menu, &mut settings, &[Key::Digit9]);
        let last = press(&mut menu, &mut settings, &[Key::Digit2]);
        assert_eq!(last, Pressed::Outing(29));
        press(&mut menu, &mut settings, &[Key::Digit0, Key::Digit0]);
        assert_eq!(menu.lines(&settings)[0], "Things to do");
        let challenges = press(&mut menu, &mut settings, &[Key::Digit2]);
        assert_eq!(challenges, Pressed::Press(Key::U));
        let phone = press(&mut menu, &mut settings, &[Key::Digit7]);
        assert_eq!(phone, Pressed::Press(Key::N));
        let steps = [Key::Digit1, Key::Digit1];
        let taken = press(&mut menu, &mut settings, &steps);
        assert_eq!(taken, Pressed::ShowRound(true));
        let mut menu = open(Stands::On);
        press(&mut menu, &mut settings, &[Key::Digit6]);
        let left_out = press(&mut menu, &mut settings, &steps);
        assert_eq!(left_out, Pressed::LeaveOut);
        let practise = press(&mut menu, &mut settings, &[Key::Digit3]);
        assert_eq!(practise, Pressed::Practise(true));
        // How far somebody came stays when everything is set back.
        settings.first_steps.begin();
        settings.deeds.on_foot_m = 6_000;
        press(&mut Menu::new(), &mut settings, &[Key::Digit5]);
        assert!(settings.first_steps.is_on());
        assert_eq!(settings.deeds.on_foot_m, 6_000);
    }

    #[test]
    fn what_there_is_to_do_in_other_parts_has_pages_of_its_own() {
        let mut settings = Settings::default();
        let part = |part: usize| offers(&format!("Part {part}: 9.0 km"), 100 + part * 10, 10);
        let at = Whereabouts {
            todo: Todo {
                parts: (0..11).map(part).collect(),
                ..Todo::default()
            },
            ..whereabouts(true, DoorStands::Inside, false)
        };
        let mut menu = Menu::new().at_game(at);
        press(&mut menu, &mut settings, &[Key::Digit6, Key::Digit4]);
        let lines = menu.lines(&settings);
        assert_eq!((lines[2].as_str(), lines.len()), ("1 Part 0: 9.0 km", 12));
        // The tenth part is on the second page of them, and so is its ninth thing.
        press(&mut menu, &mut settings, &[Key::Digit9]);
        assert_eq!(menu.lines(&settings)[3], "2 Part 9: 9.0 km");
        press(&mut menu, &mut settings, &[Key::Digit2]);
        assert_eq!(menu.lines(&settings)[0], "Part 9");
        press(&mut menu, &mut settings, &[Key::Digit9]);
        let there = press(&mut menu, &mut settings, &[Key::Digit1]);
        assert_eq!(there, Pressed::Outing(198));
        // And back the same way.
        press(&mut menu, &mut settings, &[Key::Digit0, Key::Digit0]);
        assert_eq!(menu.lines(&settings)[3], "2 Part 9: 9.0 km");
        press(&mut menu, &mut settings, &[Key::Digit0, Key::Digit0]);
        assert_eq!(menu.lines(&settings)[0], "Things to do");
    }

    #[test]
    fn places_are_found_by_their_kind_and_the_way_is_given_up() {
        let mut settings = Settings::default();
        let kinds = (0..7).map(|n| offers(&format!("Kind {n}"), n * 10, 3));
        let at = Whereabouts {
            todo: Todo {
                places: kinds.collect(),
                found: vec![offers("Found", 90, 2)],
                led_to: Some("the pier".to_owned()),
                ..Todo::default()
            },
            ..whereabouts(true, DoorStands::Inside, false)
        };
        let mut menu = Menu::new().at_game(at.clone());
        press(&mut menu, &mut settings, &[Key::Digit5]);
        let lines = menu.lines(&settings);
        assert_eq!((lines[2].as_str(), lines.len()), ("1 Type its name", 12));
        assert_eq!(lines[10], "9 No way to the pier any more");
        let way = press(&mut menu, &mut settings, &[Key::Digit9]);
        assert_eq!(way, Pressed::NoWay);
        let way = press(&mut menu, &mut settings, &[Key::Digit8, Key::Digit2]);
        assert_eq!(way, Pressed::Outing(61));
        // What was found by its name closes at once.
        let mut menu = Menu::new().at_found(at);
        assert_eq!(menu.lines(&settings)[2], "1 Thing 90: 210 m");
        let way = press(&mut menu.clone(), &mut settings, &[Key::Digit2]);
        assert_eq!(way, Pressed::Outing(91));
        let closed = press(&mut menu, &mut settings, &[Key::Escape]);
        assert_eq!(closed, Pressed::Closed);
    }

    #[test]
    fn the_handbook_is_read_in_the_menu() {
        let mut settings = Settings::default();
        let at = whereabouts(true, DoorStands::Inside, false);
        let mut menu = Menu::new().at_game(at.clone());
        press(&mut menu, &mut settings, &[Key::Digit1]);
        for theme in 0..at.handbook.len() {
            let digits = [
                Key::Digit1,
                Key::Digit2,
                Key::Digit3,
                Key::Digit4,
                Key::Digit5,
                Key::Digit6,
                Key::Digit7,
                Key::Digit8,
                Key::Digit9,
            ];
            press(&mut menu, &mut settings, &[digits[theme + 1]]);
            let lines = menu.lines(&settings);
            assert!(lines.len() <= 12 && lines[0] == at.handbook[theme].title);
            for topic in 0..at.handbook[theme].topics.len() {
                press(&mut menu, &mut settings, &[digits[topic]]);
                let lines = menu.lines(&settings);
                assert_eq!(lines[0], at.handbook[theme].topics[topic].title);
                assert!((4..=9).contains(&lines.len()), "{lines:?}");
                press(&mut menu, &mut settings, &[Key::Escape]);
            }
            press(&mut menu, &mut settings, &[Key::Escape]);
            assert_eq!(menu.lines(&settings)[0], "How to play");
        }
        // What can be done just now leads to what the handbook says of it, and back.
        let mut menu = Menu::new().at_doable(at);
        let lines = menu.lines(&settings);
        let number = lines
            .iter()
            .position(|line| line.ends_with(ABOUT_IT))
            .unwrap();
        let key = match lines[number].as_bytes()[0] {
            b'2' => Key::Digit2,
            b'3' => Key::Digit3,
            _ => Key::Digit4,
        };
        press(&mut menu, &mut settings, &[key]);
        assert_eq!(menu.lines(&settings)[0], "Walk, run and jump");
        press(&mut menu, &mut settings, &[Key::Escape]);
        assert_eq!(menu.lines(&settings)[0], "On foot");
    }

    #[test]
    fn what_was_done_is_read_in_the_menu() {
        let mut settings = Settings::default();
        settings.deeds.on_foot_m = 6_300;
        settings.deeds.played_s = 7_500;
        let mut menu = Menu::new().at_game(whereabouts(true, DoorStands::Inside, false));
        press(&mut menu, &mut settings, &[Key::Digit6, Key::Digit4]);
        let lines = menu.lines(&settings);
        assert_eq!((lines[0].as_str(), lines.len()), ("What you have done", 12));
        assert_eq!(lines[2], "Played: 2 h 5 min");
        assert_eq!(lines[3], "On foot: 6.3 km");
        assert_eq!(lines[10], "1 Milestones: 1 of 27");
        press(&mut menu, &mut settings, &[Key::Digit1]);
        let lines = menu.lines(&settings);
        assert_eq!((lines[0].as_str(), lines.len()), ("Milestones", 12));
        assert_eq!(lines[2], "Go 42 km on foot: 15%");
        press(&mut menu, &mut settings, &[Key::Digit0, Key::Digit0]);
        assert_eq!(menu.lines(&settings)[0], "Things to do");
    }
}
