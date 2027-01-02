//! Making a mission in the game: its scenes, its people, what goes on meanwhile and how it
//! ends.
//!
//! Whoever makes one stands where somebody or something is to be and puts it there. What
//! there is to choose lies on [`Sheet`]s, one over the other, as one leads to the next. The
//! mission itself is a [`MissionDraft`], which sees to it that it hangs together.

mod pages;
mod words;

use super::{Here, M_PER_DEG};
use ow_scenario::{
    Activity, Effect, Goal, MissionDraft, Need, Next, Part, PropKind, Refused, Scenario, Spot,
    Subject,
};

pub(super) use words::{Earlier, earlier_of};

/// What something is chosen for: a scene, a way or a happening that is new with it, or a part
/// that is there.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Target {
    NewScene,
    NewWay(usize),
    NewTask(usize),
    NewWhen,
    On(Part),
}

/// What a scene or a happening has to do with somebody.
#[derive(Debug, Clone, Copy, PartialEq)]
enum About {
    Talk,
    Bring,
    /// Bring them somewhere safely.
    Guard,
    /// It is too much for them.
    TooMuch,
    Near,
    Away,
    Push,
    /// Followed unseen, as a scene.
    Follow,
    /// Seeing whoever plays it.
    Seen,
    /// Having their picture taken.
    Picture,
}

/// What somebody is chosen for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Asks {
    Goal(Target, About),
    Does(Target),
    /// Whom this other one goes after.
    Menace(Target, usize),
}

/// What an item is chosen for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum ItemFor {
    /// How something new looks that lies about, and what it is then chosen for.
    Thing(Option<Target>),
    Have(Target),
    Give(Target),
    Take(Target),
    Need(Part),
    /// What it takes to mend an object.
    Mend(usize),
}

/// What an object is chosen for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum ObjectFor {
    Picture(Target),
    Mend(Target),
    Keep(Target),
    Broken(Target),
    /// Somebody goes to break it.
    Raid(Target, usize),
    /// It breaks by itself.
    Breaks(Target),
}

/// What a note is chosen for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum NoteFor {
    Write(Target),
    Is(Part),
    IsNot(Part),
}

/// A sheet of things to choose from. A number at its end is where a longer list goes on.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Sheet {
    Root,
    Scenes(usize),
    Scene(usize),
    SceneMore(usize),
    Goal(Part),
    Talk(usize),
    Line(usize, usize),
    Answers(usize),
    Answer(usize, usize),
    Effects(Part, usize),
    Effect(Part, usize),
    Needs(Part),
    Ways(usize),
    Way(usize, usize),
    Whens(usize),
    When(usize),
    Cast,
    People(usize),
    Person(usize),
    Things(usize),
    Thing(usize),
    Vehicles,
    Vehicle(usize),
    Sights(usize),
    Sight(usize),
    Objects(usize),
    Object(usize),
    Tasks(usize, usize),
    Task(usize, usize),
    Endings(usize),
    Ending(usize),
    Failure(usize),
    Passing,
    // What follows is gone once something is chosen from it.
    GoalKinds(Target, usize),
    Who(Asks, usize),
    WhatThing(Target, usize),
    WhatItem(ItemFor, usize),
    EffectKinds(Target),
    Does(Target, usize, usize),
    Money(Target),
    Items(Target),
    Sky(Target),
    Weathers(Target, usize),
    Events(Target, usize),
    Notes(NoteFor, usize),
    /// What an earlier mission left behind, for something to need, or to need not to be.
    Before(Part, bool, usize),
    After(usize),
    NeedKinds(Part),
    Sums(Part),
    Leads(Part, usize),
    VehicleKinds(usize),
    Picture(Target),
    WhatSight(Target, usize),
    WhatObject(ObjectFor, usize),
    ObjectKinds(Option<ObjectFor>, usize),
    WhatTeam(Target),
}

impl Sheet {
    fn is_gone_once_chosen_from(self) -> bool {
        matches!(
            self,
            Self::GoalKinds(..)
                | Self::Who(..)
                | Self::WhatThing(..)
                | Self::WhatItem(..)
                | Self::EffectKinds(_)
                | Self::Does(..)
                | Self::Money(_)
                | Self::Items(_)
                | Self::Sky(_)
                | Self::Weathers(..)
                | Self::Events(..)
                | Self::Notes(..)
                | Self::Before(..)
                | Self::After(_)
                | Self::NeedKinds(_)
                | Self::Sums(_)
                | Self::Leads(..)
                | Self::VehicleKinds(_)
                | Self::Picture(_)
                | Self::WhatSight(..)
                | Self::WhatObject(..)
                | Self::ObjectKinds(..)
                | Self::WhatTeam(_)
        )
    }
}

/// What is being typed.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Typed {
    Title,
    Scene(usize),
    NewLine(usize),
    Line(usize, usize),
    NewAnswer(usize),
    Answer(usize, usize),
    Person(usize),
    NewPerson(Option<Asks>),
    Thing(usize),
    /// A sight where the player is, and what it is then chosen for.
    NewSight(Option<Target>),
    Sight(usize),
    Object(usize),
    Task(usize, usize),
    NewEnding,
    Ending(usize),
    NewFailure,
    Failure(usize),
    Tell(Target),
    /// What somebody writes to the player.
    Message(Target, usize),
    Note(NoteFor),
}

impl Typed {
    /// What the player is asked while they type this.
    fn question(self) -> &'static str {
        match self {
            Self::Title | Self::NewSight(_) | Self::Sight(_) | Self::Object(_) => {
                "What is it called?"
            }
            Self::Scene(_) | Self::Task(..) => "What is the player told to do?",
            Self::NewLine(_) | Self::Line(..) => "What do they say?",
            Self::NewAnswer(_) | Self::Answer(..) => "What can the player answer?",
            Self::Person(_) | Self::NewPerson(_) => "What is their name?",
            Self::Thing(_) => "What is the thing called?",
            Self::NewEnding | Self::Ending(_) => "How does it end?",
            Self::NewFailure | Self::Failure(_) => "What went wrong?",
            Self::Tell(_) => "What is the player told?",
            Self::Message(..) => "What do they write?",
            Self::Note(_) => "What is to be remembered?",
        }
    }
}

/// What stands or lies somewhere.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Placed {
    Start,
    Goal(Part),
    Person(usize),
    Thing(usize),
    Vehicle(usize),
    Sight(usize),
    Object(usize),
}

/// What can be taken out.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Gone {
    Scene(usize),
    Line(usize, usize),
    Answer(usize, usize),
    Way(usize, usize),
    When(usize),
    Effect(Part, usize),
    Needs(Part),
    Person(usize),
    Thing(usize),
    Vehicle(usize),
    Sight(usize),
    Object(usize),
    Task(usize, usize),
    Ending(usize),
    Failure(usize),
}

/// What a line does.
#[derive(Debug, Clone, PartialEq)]
enum Act {
    Go(Sheet),
    /// The same list further on.
    Turn(Sheet),
    Type(Typed),
    Here(Placed),
    Out(Gone),
    MoreGoal(Part, bool),
    MoreEffect(Part, usize, bool),
    OnFoot(Part),
    Later(usize),
    /// A talk is on the phone, or no more.
    ByPhone(usize),
    /// What it comes after, by its number among what earlier missions leave behind.
    After(Option<usize>),
    Move(usize, bool),
    Goal(Target, Goal, String),
    /// Coming to where the player is.
    ComeHere(Target),
    /// Somebody, for what was asked.
    With(Asks, usize),
    /// Somebody walks to where the player is.
    SendHere(Target, usize),
    Effect(Target, Effect),
    Need(Part, Need),
    Lead(Part, Option<Next>),
    /// Something that looks like this item, or like nothing of its own.
    Thing(Option<Target>, Option<&'static str>),
    Vehicle(PropKind),
    /// An object that looks like this model, and what it is then chosen for.
    Object(Option<ObjectFor>, &'static str),
    /// An object, for what was asked.
    WithObject(ObjectFor, usize),
    /// Directing the traffic where the player is.
    DirectHere(Target),
    /// Somebody walks to where the player is, and is followed there.
    FollowHere(usize),
    /// A sight that is larger, or smaller.
    MoreSight(usize, bool),
    Broken(usize),
    /// What it takes to mend an object.
    MendWith(usize, Option<&'static str>),
    Teams,
    /// Try it, from a scene on.
    Try(usize),
    Leave,
    Share,
    Finish,
}

/// What came of a choice, for whoever asks others.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Wants {
    Nothing,
    /// The list is closed.
    Close,
    /// The player types a name, or a line in their own language.
    Type {
        is_name: bool,
    },
    Try(Box<Scenario>),
    Leave,
    Share,
    Finish,
}

/// What is shown at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MarkKind {
    Start,
    Place,
    Person,
    Thing,
    Vehicle,
}

/// Something of what is being made that is shown where it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Mark {
    /// Latitude and longitude in degrees.
    pub(crate) at_deg: (f64, f64),
    /// How high it stands, in metres, if that is known.
    pub(crate) height_m: Option<f64>,
    /// Which way it faces, in degrees clockwise from north.
    pub(crate) heading_deg: f64,
    pub(crate) kind: MarkKind,
}

/// A mission that is being made, and the sheets that are open.
#[derive(Debug)]
pub(super) struct Desk {
    pub(super) draft: MissionDraft,
    /// What the player's other missions can leave behind for this one.
    pub(super) earlier: Vec<Earlier>,
    sheets: Vec<Sheet>,
    awaits: Option<Typed>,
    pub(super) hint: String,
    /// Whether it is being tried as it is now, from its beginning.
    is_tried_whole: bool,
}

fn spot_of(here: &Here) -> Spot {
    Spot {
        latitude_deg: here.place.latitude_deg,
        longitude_deg: here.place.longitude_deg,
        heading_deg: here.place.heading_deg,
        height_m: here.place.height_m,
    }
}

/// Where a player begins who begins here, in the air if they are.
fn start_of(here: &Here) -> ow_scenario::Start {
    let mut start = spot_of(here).start();
    if here.place.activity == Activity::Airborne && here.vehicle.is_none() {
        start.aloft_m = Some(here.above_m).filter(|above_m| *above_m > 0.0);
        start.deck_m = None;
    }
    start
}

/// How far before whoever puts somebody or something down it is put, in metres, for them not
/// to stand in it.
const BEFORE_M: f64 = 1.5;
const VEHICLE_BEFORE_M: f64 = 4.0;
const OBJECT_BEFORE_M: f64 = 2.5;
/// How many cars there are to be seen through a junction, and how long an object is to be kept
/// whole, in seconds, to begin with.
const CARS: f64 = 10.0;
const KEEP_S: f64 = 60.0;

/// The place so far before somebody, with what stands there looking back at them or the same
/// way.
fn before(here: &Here, far_m: f64, looks_back: bool) -> Spot {
    let spot = spot_of(here);
    let (east, north) = spot.heading_deg.to_radians().sin_cos();
    let m_per_deg_east = (M_PER_DEG * spot.latitude_deg.to_radians().cos()).max(1.0);
    let turned_deg = if looks_back { 180.0 } else { 0.0 };
    Spot {
        latitude_deg: spot.latitude_deg + north * far_m / M_PER_DEG,
        longitude_deg: spot.longitude_deg + east * far_m / m_per_deg_east,
        heading_deg: (spot.heading_deg + turned_deg).rem_euclid(360.0),
        height_m: spot.height_m,
    }
}

/// With a large first letter.
fn sentence(text: &str) -> String {
    let mut letters = text.trim().chars();
    letters.next().map_or(String::new(), |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// A name that stands in the middle of a line, such as "the parcel".
fn within_a_line(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(char::to_lowercase);
    first.into_iter().flatten().chain(letters).collect()
}

/// What a sight is called: one with a name of its own keeps its large letter.
fn name_of_a_sight(text: &str) -> String {
    const ARTICLES: [&str; 3] = ["The ", "A ", "An "];
    if ARTICLES.iter().any(|article| text.starts_with(article)) {
        within_a_line(text)
    } else {
        text.to_owned()
    }
}

const NOWHERE: Refused = "Wait until you are somewhere";

impl Desk {
    /// A new mission that begins where the player is.
    pub(super) fn new(title: &str, author: &str, here: &Here) -> Self {
        Self::on(MissionDraft::new(title, author, start_of(here)))
    }

    /// Goes on with a mission.
    pub(super) fn on(draft: MissionDraft) -> Self {
        Self {
            draft,
            sheets: vec![Sheet::Root],
            awaits: None,
            hint: String::new(),
            earlier: Vec::new(),
            is_tried_whole: false,
        }
    }

    /// Notes that the player came to an ending of what they are trying. Returns whether it
    /// counts: as it is now, and from its beginning.
    pub(super) fn ended(&mut self, seconds: f64) -> bool {
        if self.is_tried_whole {
            self.draft.tried(seconds);
        }
        self.is_tried_whole
    }

    /// Everything of it that is somewhere.
    pub(super) fn marks(&self) -> Vec<Mark> {
        let draft = &self.draft;
        let mark = |at_deg, height_m, kind| Mark {
            at_deg,
            height_m,
            heading_deg: 0.0,
            kind,
        };
        let start = (draft.start()).map(|it| {
            mark(
                (it.latitude_deg, it.longitude_deg),
                it.deck_m,
                MarkKind::Start,
            )
        });
        let people = (draft.people().iter()).map(|it| Mark {
            at_deg: (it.latitude_deg, it.longitude_deg),
            height_m: it.deck_m,
            heading_deg: it.heading_deg,
            kind: MarkKind::Person,
        });
        let things = (draft.things().iter()).map(|it| {
            mark(
                (it.latitude_deg, it.longitude_deg),
                it.deck_m,
                MarkKind::Thing,
            )
        });
        let vehicles = (draft.vehicles().iter()).map(|it| {
            mark(
                (it.latitude_deg, it.longitude_deg),
                it.deck_m,
                MarkKind::Vehicle,
            )
        });
        let sights = (draft.sights().iter())
            .map(|it| mark((it.latitude_deg, it.longitude_deg), None, MarkKind::Place));
        let objects = (draft.objects().iter()).map(|it| {
            mark(
                (it.latitude_deg, it.longitude_deg),
                it.deck_m,
                MarkKind::Vehicle,
            )
        });
        let ways = (draft.scenes().iter()).flat_map(|it| it.ways.iter().map(|way| way.goal));
        let tasks = (draft.scenes().iter()).flat_map(|it| it.tasks.iter().map(|task| task.goal));
        let goals = (draft.scenes().iter().map(|it| it.goal)).chain(ways);
        let goals = goals.chain(tasks);
        let goals = goals.chain(draft.whens().iter().map(|it| it.goal));
        let places = goals.filter_map(|goal| match goal {
            Goal::Reach {
                latitude_deg,
                longitude_deg,
                ..
            }
            | Goal::Arrive {
                latitude_deg,
                longitude_deg,
                ..
            }
            | Goal::Escort {
                latitude_deg,
                longitude_deg,
                ..
            }
            | Goal::Direct {
                latitude_deg,
                longitude_deg,
                ..
            } => Some(mark((latitude_deg, longitude_deg), None, MarkKind::Place)),
            _ => None,
        });
        (start.into_iter().chain(people))
            .chain(things)
            .chain(vehicles)
            .chain(sights)
            .chain(objects)
            .chain(places)
            .collect()
    }

    fn top(&self) -> Sheet {
        self.sheets.last().copied().unwrap_or(Sheet::Root)
    }

    /// Opens it where it was left, but at no list of what to add.
    pub(super) fn open(&mut self) {
        self.hint.clear();
        self.leave_choices();
    }

    fn leave_choices(&mut self) {
        while self.top().is_gone_once_chosen_from() {
            self.sheets.pop();
        }
        if self.sheets.is_empty() {
            self.sheets.push(Sheet::Root);
        }
    }

    /// Its list: what it is of, what there is to say, and the choices after their numbers.
    pub(super) fn lines(&self, is_on: bool) -> Vec<String> {
        let (title, hint) = self.heading(self.top());
        let hint = if self.hint.is_empty() {
            hint
        } else {
            self.hint.clone()
        };
        let offers = self.offers(self.top(), is_on);
        let mut lines = vec![title, hint];
        lines.extend(
            (1..)
                .zip(&offers)
                .map(|(number, (words, _))| format!("{number} {words}")),
        );
        lines.push(if self.top() == Sheet::Root {
            "0 Back to the game".to_owned()
        } else {
            "0 Back".to_owned()
        });
        lines
    }

    /// Takes a number. `is_on` is whether the player is on a mission.
    pub(super) fn press(&mut self, number: usize, is_on: bool, here: Option<&Here>) -> Wants {
        self.hint.clear();
        if number == 0 {
            self.sheets.pop();
            if self.sheets.is_empty() {
                self.sheets.push(Sheet::Root);
                return Wants::Close;
            }
            return Wants::Nothing;
        }
        let offers = self.offers(self.top(), is_on);
        let Some((_, act)) = offers.into_iter().nth(number - 1) else {
            return Wants::Nothing;
        };
        self.act(act, here).unwrap_or_else(|problem| {
            problem.clone_into(&mut self.hint);
            Wants::Nothing
        })
    }

    fn act(&mut self, act: Act, here: Option<&Here>) -> Result<Wants, Refused> {
        // What is changed is not what is being tried any more.
        let before = self.draft.scenario();
        let wants = self.do_act(act, here);
        if self.draft.scenario() != before {
            self.is_tried_whole = false;
        }
        wants
    }

    fn do_act(&mut self, act: Act, here: Option<&Here>) -> Result<Wants, Refused> {
        match act {
            Act::Go(sheet) => self.sheets.push(sheet),
            Act::Turn(sheet) => {
                self.sheets.pop();
                self.sheets.push(sheet);
            }
            Act::Type(typed) => {
                self.awaits = Some(typed);
                return Ok(Wants::Type {
                    is_name: typed == Typed::Title,
                });
            }
            Act::Here(placed) => {
                self.put_here(placed, here.ok_or(NOWHERE)?)?;
                "It is here now".clone_into(&mut self.hint);
            }
            Act::Out(gone) => {
                self.take_out(gone)?;
                if !matches!(gone, Gone::Needs(_)) {
                    self.sheets.pop();
                }
            }
            Act::MoreGoal(part, more) => {
                if !self.draft.step_goal(part, more) {
                    return Err("There is no more or less of that");
                }
            }
            Act::MoreEffect(part, number, more) => {
                if !self.draft.step_effect(part, number, more) {
                    return Err("There is no more or less of that");
                }
            }
            Act::OnFoot(part) => {
                if let Some((goal, item)) = self.draft.goal(part) {
                    let (mut goal, item) = (goal, item.to_owned());
                    if let Goal::Reach { on_foot, .. } = &mut goal {
                        *on_foot = !*on_foot;
                    }
                    self.draft.set_goal(part, goal, &item)?;
                }
            }
            Act::Later(person) => self.draft.toggle_later(person)?,
            Act::ByPhone(scene) => {
                let by_phone = self.is_by_phone(scene);
                self.draft.by_phone(scene, !by_phone);
            }
            Act::After(number) => {
                let earlier = number.and_then(|number| self.earlier.get(number));
                let (fact, story) = earlier.map_or((None, ""), |it| (Some(&it.fact), &it.story));
                self.draft.comes_after(fact.map(String::as_str), story);
                self.leave_choices();
            }
            Act::Move(scene, later) => {
                let scene = self.draft.move_scene(scene, later);
                // The sheets under this one are of the scene where it was.
                self.sheets.truncate(self.sheets.len().saturating_sub(2));
                self.sheets.push(Sheet::Scene(scene));
                self.sheets.push(Sheet::SceneMore(scene));
            }
            Act::ComeHere(target) => {
                let goal = spot_of(here.ok_or(NOWHERE)?).reach(false);
                self.set_goal(target, goal, "")?;
            }
            Act::With(asks, person) => {
                let act = self.with_person(asks, person, here)?;
                return self.do_act(act, here);
            }
            Act::SendHere(target, person) => {
                let at = spot_of(here.ok_or(NOWHERE)?);
                let effect = Effect::Send(person, at.latitude_deg, at.longitude_deg);
                self.add_effect(target, effect)?;
            }
            Act::Goal(target, goal, item) => self.set_goal(target, goal, &item)?,
            Act::Effect(target, effect) => self.add_effect(target, effect)?,
            Act::Need(part, need) => {
                self.draft.add_need(part, need)?;
                self.leave_choices();
            }
            Act::Lead(part, next) => {
                self.draft.lead(part, next);
                self.leave_choices();
            }
            Act::Thing(target, like) => {
                let at = before(here.ok_or(NOWHERE)?, BEFORE_M, false);
                let name = like.map_or("something".to_owned(), |like| {
                    format!("the {}", words::item_words(like).to_lowercase())
                });
                let thing = self.draft.add_thing(&name, like, at)?;
                match target {
                    Some(target) => self.set_goal(target, Goal::Take(thing), "")?,
                    None => {
                        self.leave_choices();
                        self.sheets.push(Sheet::Thing(thing));
                    }
                }
            }
            Act::Vehicle(kind) => {
                let at = before(here.ok_or(NOWHERE)?, VEHICLE_BEFORE_M, false);
                let vehicle = self.draft.add_vehicle(kind, at)?;
                self.leave_choices();
                self.sheets.push(Sheet::Vehicle(vehicle));
            }
            Act::Object(purpose, model) => {
                let at = before(here.ok_or(NOWHERE)?, OBJECT_BEFORE_M, true);
                let name = format!("the {}", words::model_words(model).to_lowercase());
                let object = self.draft.add_object(&name, model, at)?;
                if let Some(purpose) = purpose {
                    return self.do_act(Act::WithObject(purpose, object), here);
                }
                self.leave_choices();
                self.sheets.push(Sheet::Object(object));
            }
            Act::WithObject(purpose, object) => self.with_object(purpose, object)?,
            Act::DirectHere(target) => {
                let at = spot_of(here.ok_or(NOWHERE)?).rounded();
                let goal = Goal::Direct {
                    latitude_deg: at.latitude_deg,
                    longitude_deg: at.longitude_deg,
                    cars: CARS,
                };
                self.set_goal(target, goal, "")?;
            }
            Act::FollowHere(person) => {
                let scene = (self.draft).add_following(person, spot_of(here.ok_or(NOWHERE)?))?;
                self.leave_choices();
                self.sheets.push(Sheet::Scene(scene));
            }
            Act::MoreSight(sight, more) => self.draft.step_sight(sight, more),
            Act::Broken(object) => self.draft.toggle_broken(object),
            Act::MendWith(object, item) => {
                self.draft.mend_with(object, item);
                self.leave_choices();
            }
            Act::Teams => self.draft.toggle_teams()?,
            Act::Try(scene) => return self.try_it(scene, here),
            Act::Leave => return Ok(Wants::Leave),
            Act::Share => return Ok(Wants::Share),
            Act::Finish => return Ok(Wants::Finish),
        }
        Ok(Wants::Nothing)
    }

    /// Whether the talk of a scene is on the phone.
    fn is_by_phone(&self, scene: usize) -> bool {
        self.draft.talk(scene).is_some_and(|talk| talk.by_phone)
    }

    fn try_it(&mut self, scene: usize, here: Option<&Here>) -> Result<Wants, Refused> {
        let whole = self.draft.scenario();
        let problem =
            (self.draft.problem()).or_else(|| Scenario::from_player(&whole.to_text()).err());
        if let Some(problem) = problem {
            self.hint = problem;
            return Ok(Wants::Nothing);
        }
        self.is_tried_whole = scene == 0;
        Ok(Wants::Try(Box::new(if scene == 0 {
            whole
        } else {
            let start = start_of(here.ok_or(NOWHERE)?);
            self.draft.from_scene(scene, start)
        })))
    }

    fn put_here(&mut self, placed: Placed, here: &Here) -> Result<(), Refused> {
        let draft = &mut self.draft;
        match placed {
            Placed::Start => draft.begin_at(start_of(here)),
            Placed::Person(person) => draft.move_person(person, before(here, BEFORE_M, true)),
            Placed::Thing(thing) => draft.move_thing(thing, before(here, BEFORE_M, false)),
            Placed::Vehicle(vehicle) => {
                draft.move_vehicle(vehicle, before(here, VEHICLE_BEFORE_M, false));
            }
            Placed::Sight(sight) => draft.move_sight(sight, spot_of(here)),
            Placed::Object(object) => {
                draft.move_object(object, before(here, OBJECT_BEFORE_M, true));
            }
            Placed::Goal(part) => {
                let Some((goal, item)) = draft.goal(part) else {
                    return Ok(());
                };
                let (mut goal, item) = (goal, item.to_owned());
                let at = spot_of(here);
                if let Goal::Reach {
                    latitude_deg,
                    longitude_deg,
                    ..
                }
                | Goal::Arrive {
                    latitude_deg,
                    longitude_deg,
                    ..
                }
                | Goal::Escort {
                    latitude_deg,
                    longitude_deg,
                    ..
                }
                | Goal::Direct {
                    latitude_deg,
                    longitude_deg,
                    ..
                } = &mut goal
                {
                    (*latitude_deg, *longitude_deg) = (at.latitude_deg, at.longitude_deg);
                }
                draft.set_goal(part, goal, &item)?;
            }
        }
        Ok(())
    }

    fn take_out(&mut self, gone: Gone) -> Result<(), Refused> {
        let draft = &mut self.draft;
        match gone {
            Gone::Scene(scene) => {
                draft.drop_scene(scene);
                // The sheet that offers it lies on the scene's own.
                self.sheets.pop();
            }
            Gone::Line(scene, line) => draft.set_line(scene, line, ""),
            Gone::Answer(scene, answer) => draft.drop_answer(scene, answer)?,
            Gone::Way(scene, way) => draft.drop_way(scene, way),
            Gone::When(when) => draft.drop_when(when),
            Gone::Effect(part, number) => draft.drop_effect(part, number),
            Gone::Needs(part) => draft.drop_needs(part),
            Gone::Person(person) => draft.drop_person(person)?,
            Gone::Thing(thing) => draft.drop_thing(thing)?,
            Gone::Vehicle(vehicle) => draft.drop_vehicle(vehicle),
            Gone::Sight(sight) => draft.drop_sight(sight)?,
            Gone::Object(object) => draft.drop_object(object)?,
            Gone::Task(scene, task) => draft.drop_task(scene, task),
            Gone::Ending(ending) => draft.drop_ending(ending)?,
            Gone::Failure(failure) => draft.drop_failure(failure),
        }
        Ok(())
    }

    fn set_goal(&mut self, target: Target, goal: Goal, item: &str) -> Result<(), Refused> {
        let sheet = match target {
            Target::NewScene => Some(Sheet::Scene(self.draft.add_scene(goal, item)?)),
            Target::NewWay(scene) => {
                Some(Sheet::Way(scene, self.draft.add_way(scene, goal, item)?))
            }
            Target::NewTask(scene) => {
                Some(Sheet::Task(scene, self.draft.add_task(scene, goal, item)?))
            }
            Target::On(part) => {
                self.draft.set_goal(part, goal, item)?;
                None
            }
            Target::NewWhen => None,
        };
        self.leave_choices();
        self.sheets.extend(sheet);
        Ok(())
    }

    fn add_effect(&mut self, target: Target, effect: Effect) -> Result<(), Refused> {
        /// When something new happens that nothing else was said of, in seconds.
        const AFTER_S: f64 = 60.0;
        let has_amount = matches!(
            &effect,
            Effect::Pay(_)
                | Effect::Give(..)
                | Effect::Take(..)
                | Effect::Hour(_)
                | Effect::Score(_)
        ) || matches!(&effect, Effect::Happen(it) if it.size().is_some());
        let sheet = match target {
            Target::On(part) => {
                let number = self.draft.add_effect(part, effect)?;
                has_amount.then_some(Sheet::Effect(part, number))
            }
            Target::NewWhen => {
                let when = self.draft.add_when(Goal::Wait(AFTER_S), "", effect)?;
                Some(Sheet::When(when))
            }
            Target::NewScene | Target::NewWay(_) | Target::NewTask(_) => None,
        };
        self.leave_choices();
        self.sheets.extend(sheet);
        Ok(())
    }

    /// What the player is asked while something is typed for the mission.
    pub(super) fn question(&self) -> Option<&'static str> {
        self.awaits.map(Typed::question)
    }

    /// Takes what was typed. Nothing leaves it as it was.
    pub(super) fn typed(&mut self, text: &str, here: Option<&Here>) {
        let Some(typed) = self.awaits.take() else {
            return;
        };
        let text = sentence(text);
        if text.is_empty() {
            return;
        }
        let before = self.draft.scenario();
        if let Err(problem) = self.take_typed(typed, &text, here) {
            problem.clone_into(&mut self.hint);
        }
        if self.draft.scenario() != before {
            self.is_tried_whole = false;
        }
    }

    fn take_typed(&mut self, typed: Typed, text: &str, here: Option<&Here>) -> Result<(), Refused> {
        let draft = &mut self.draft;
        match typed {
            Typed::Title => draft.rename(text),
            Typed::Scene(scene) => draft.say_scene(scene, text),
            Typed::NewLine(scene) => draft.add_line(scene, text)?,
            Typed::Line(scene, line) => draft.set_line(scene, line, text),
            Typed::NewAnswer(scene) => {
                let answer = draft.add_answer(scene, text)?;
                self.sheets.push(Sheet::Answer(scene, answer));
            }
            Typed::Answer(scene, answer) => draft.set_answer(scene, answer, text),
            Typed::Person(person) => draft.rename_person(person, text),
            Typed::NewPerson(asks) => {
                let at = before(here.ok_or(NOWHERE)?, BEFORE_M, true);
                let person = draft.add_person(text, at)?;
                match asks {
                    Some(asks) => {
                        let act = self.with_person(asks, person, here)?;
                        self.do_act(act, here)?;
                    }
                    None => self.sheets.push(Sheet::Person(person)),
                }
            }
            Typed::Thing(thing) => draft.rename_thing(thing, &within_a_line(text)),
            Typed::Object(object) => draft.rename_object(object, &within_a_line(text)),
            Typed::Sight(sight) => draft.rename_sight(sight, &name_of_a_sight(text)),
            Typed::NewSight(target) => {
                let at = spot_of(here.ok_or(NOWHERE)?);
                let sight = draft.add_sight(&name_of_a_sight(text), at)?;
                match target {
                    Some(target) => {
                        self.set_goal(target, Goal::Photo(Subject::Sight(sight)), "")?;
                    }
                    None => self.sheets.push(Sheet::Sight(sight)),
                }
            }
            Typed::Task(scene, task) => draft.say_task(scene, task, text),
            Typed::NewEnding => {
                draft.add_ending(text)?;
            }
            Typed::Ending(ending) => draft.say_ending(ending, text),
            Typed::NewFailure => {
                draft.add_failure(text)?;
            }
            Typed::Failure(failure) => draft.say_failure(failure, text),
            Typed::Tell(target) => self.add_effect(target, Effect::Tell(text.to_owned()))?,
            Typed::Message(target, person) => {
                self.add_effect(target, Effect::Message(person, text.to_owned()))?;
            }
            Typed::Note(purpose) => {
                // A note is one word in the file.
                let word = ow_scenario::Draft::new(text, "").id();
                let act = Self::with_note(purpose, word);
                self.do_act(act, here)?;
            }
        }
        Ok(())
    }

    /// What choosing somebody does.
    fn with_person(&self, asks: Asks, person: usize, here: Option<&Here>) -> Result<Act, Refused> {
        /// What is asked for first, to be changed by whoever makes it: how near, in metres, for
        /// how long, in seconds, and how far away, in metres.
        const NEAR: (f64, f64) = (8.0, 10.0);
        const AWAY_M: f64 = 60.0;
        const SEEN_S: f64 = 2.0;
        let (target, about) = match asks {
            Asks::Does(target) => return Ok(Act::Go(Sheet::Does(target, person, 0))),
            Asks::Menace(_, who) if who == person => {
                return Err("Nobody goes after themselves: choose somebody else");
            }
            Asks::Menace(target, who) => {
                return Ok(Act::Effect(target, Effect::Menace(who, person)));
            }
            Asks::Goal(target, about) => (target, about),
        };
        let goal = match about {
            About::Follow => return Ok(Act::FollowHere(person)),
            About::Picture => Goal::Photo(Subject::Member(person)),
            About::Seen => Goal::Seen {
                member: person,
                for_s: SEEN_S,
            },
            About::Talk => Goal::Talk(person),
            About::Push => Goal::Harm(person),
            About::Near => Goal::Near {
                member: person,
                within_m: NEAR.0,
                for_s: NEAR.1,
            },
            About::Away => Goal::Far {
                member: person,
                beyond_m: AWAY_M,
            },
            About::TooMuch => Goal::Disheartened(person),
            About::Guard => {
                let at = spot_of(here.ok_or(NOWHERE)?);
                Goal::Escort {
                    member: person,
                    latitude_deg: at.latitude_deg,
                    longitude_deg: at.longitude_deg,
                    within_m: ow_scenario::NEAR_M,
                }
            }
            About::Bring => {
                let at = spot_of(here.ok_or(NOWHERE)?);
                Goal::Arrive {
                    member: person,
                    latitude_deg: at.latitude_deg,
                    longitude_deg: at.longitude_deg,
                    within_m: ow_scenario::NEAR_M,
                }
            }
        };
        Ok(Act::Goal(target, goal, String::new()))
    }

    /// What an object does that was chosen for something.
    fn with_object(&mut self, purpose: ObjectFor, object: usize) -> Result<(), Refused> {
        let (target, goal) = match purpose {
            ObjectFor::Picture(target) => (target, Goal::Photo(Subject::Object(object))),
            ObjectFor::Mend(target) => {
                // There is nothing to mend about what is whole, unless it is broken later on.
                let breaks = |effect: &Effect| matches!(effect, Effect::Break(it) | Effect::Raid(_, it) if *it == object);
                let is_broken = (self.draft.objects().get(object)).is_some_and(|it| it.broken);
                if !is_broken && !self.draft.does(breaks) {
                    self.draft.toggle_broken(object);
                }
                (target, Goal::Repair(object))
            }
            ObjectFor::Keep(target) => {
                let for_s = KEEP_S;
                (target, Goal::Defend { object, for_s })
            }
            ObjectFor::Broken(target) => (target, Goal::Ruined(object)),
            ObjectFor::Raid(target, person) => {
                return self.add_effect(target, Effect::Raid(person, object));
            }
            ObjectFor::Breaks(target) => return self.add_effect(target, Effect::Break(object)),
        };
        self.set_goal(target, goal, "")
    }

    fn with_note(purpose: NoteFor, word: String) -> Act {
        match purpose {
            NoteFor::Write(target) => Act::Effect(target, Effect::Mark(word)),
            NoteFor::Is(part) => Act::Need(part, Need::Mark(word)),
            NoteFor::IsNot(part) => Act::Need(part, Need::NoMark(word)),
        }
    }
}
