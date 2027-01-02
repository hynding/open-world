//! What there is to choose on each sheet, and what it is called.

use super::words::{
    ITEMS, MODELS, amount_words, effect_words, event_words, item_words, lead_words, model_words,
    need_words, next_words, scene_words, when_words,
};
use super::{
    About, Act, Asks, Desk, Gone, ItemFor, NoteFor, ObjectFor, Placed, Sheet, Target, Typed,
};
use ow_scenario::{
    Effect, Goal, Happening, MissionDraft, Need, Next, Part, Pose, PropKind, StuntKind, Subject,
};
use ow_weather::WeatherKind;

/// How many choices a sheet has at the most: with what is over and under them they fit the
/// window of a phone.
const MOST: usize = 7;
/// Sums of money that somebody can be asked to have, in cents.
const SUMS: [i64; 6] = [100, 500, 1_000, 2_000, 5_000, 10_000];
/// What something new asks for or does at first, for its maker to change: a walk, a drive and
/// a swim in metres, a run in seconds, a speed in metres per second, money in cents, an hour.
const WALK_M: f64 = 200.0;
const DRIVE_M: f64 = 800.0;
const SWIM_M: f64 = 50.0;
const RUN_S: f64 = 10.0;
const SPEED_M_S: f64 = 50.0 / 3.6;
/// How many metres a stunt goes on for to begin with.
const STUNT_M: f64 = 10.0;
/// How many points a team is to have.
const POINTS: f64 = 5.0;
const JUMPS: f64 = 3.0;
const WAIT_S: f64 = 30.0;
const TOO_LATE_S: f64 = 120.0;
const PAY: i64 = 2_000;
const HOUR: f64 = 20.0;

type Offer = (String, Act);

fn go(words: impl Into<String>, sheet: Sheet) -> Offer {
    (words.into(), Act::Go(sheet))
}

fn act(words: impl Into<String>, act: Act) -> Offer {
    (words.into(), act)
}

/// A list that may be longer than a sheet, from a number on, with what stands under it on
/// every sheet. `again` is the same list from another number on.
fn listed(
    all: Vec<Offer>,
    from: usize,
    under: Vec<Offer>,
    again: impl Fn(usize) -> Sheet,
) -> Vec<Offer> {
    let room = MOST.saturating_sub(under.len());
    if all.len() <= room {
        return all.into_iter().chain(under).collect();
    }
    let page = room.saturating_sub(1).max(1);
    let rest = all.len() > from + page;
    let mut offers: Vec<Offer> = all.into_iter().skip(from).take(page).collect();
    offers.push(if rest {
        act("More", Act::Turn(again(from + page)))
    } else {
        act("Back to the first", Act::Turn(again(0)))
    });
    offers.extend(under);
    offers
}

/// What something has to be to be done, chosen for a scene, another way on or a happening.
fn goal_kinds(draft: &MissionDraft, target: Target) -> Vec<Offer> {
    let goal = |words: &str, goal: Goal| act(words, Act::Goal(target, goal, String::new()));
    let stunt = |words: &str, kind: StuntKind, size: f64| goal(words, Goal::Stunt(kind, size));
    let with = |words: &str, about: About| go(words, Sheet::Who(Asks::Goal(target, about), 0));
    let is_scene = matches!(target, Target::NewScene | Target::On(Part::Scene(_)));
    let is_task = matches!(target, Target::NewTask(_) | Target::On(Part::Task(..)));
    let wait = if is_scene {
        goal("Wait a while", Goal::Wait(WAIT_S))
    } else {
        goal("Time goes by", Goal::Wait(TOO_LATE_S))
    };
    let object = |words: &str, purpose: ObjectFor| go(words, Sheet::WhatObject(purpose, 0));
    let mut kinds = Vec::new();
    if is_scene {
        kinds.push(with("Talk to somebody", About::Talk));
    }
    kinds.extend([
        act("Come to where you are now", Act::ComeHere(target)),
        go("Pick something up", Sheet::WhatThing(target, 0)),
    ]);
    if is_scene {
        kinds.push(goal("Do several things in any order", Goal::Tasks(0.0)));
    }
    kinds.extend([
        go("Take a picture", Sheet::Picture(target)),
        object("Mend something", ObjectFor::Mend(target)),
        object("Keep something whole", ObjectFor::Keep(target)),
        act("Direct the traffic where you are", Act::DirectHere(target)),
    ]);
    if target == Target::NewScene {
        let words = "Follow somebody unseen to where you are";
        kinds.push(with(words, About::Follow));
    }
    if !is_scene && !is_task {
        kinds.push(with("Be seen by somebody", About::Seen));
        kinds.push(object("Something is broken", ObjectFor::Broken(target)));
        kinds.push(with("It is too much for somebody", About::TooMuch));
    }
    if !draft.teams().is_empty() {
        kinds.push(goal("Score for a team", Goal::Score(POINTS)));
        if !is_task {
            kinds.push(go("A team is ahead", Sheet::WhatTeam(target)));
        }
    }
    kinds.extend([
        wait,
        goal("Get into a vehicle", Goal::Enter),
        goal("Get out of a vehicle", Goal::Exit),
        with("Bring somebody to where you are", About::Bring),
        with("Bring somebody safely to where you are", About::Guard),
        with("Stay near somebody", About::Near),
        with("Get away from somebody", About::Away),
        with("Push somebody over", About::Push),
        go(
            "Get hold of something",
            Sheet::WhatItem(ItemFor::Have(target), 0),
        ),
        goal("Walk some way", Goal::Travel(WALK_M)),
        goal("Run for a while", Goal::Sprint(RUN_S)),
        goal("Jump", Goal::Jump(JUMPS)),
        goal("Swim some way", Goal::Swim(SWIM_M)),
        goal("Drive some way", Goal::Drive(DRIVE_M)),
        goal("Reach a speed", Goal::Speed(SPEED_M_S)),
        stunt("Ride on the back wheel", StuntKind::Wheelie, STUNT_M),
        stunt("Jump through the air on wheels", StuntKind::Jump, STUNT_M),
        stunt("Turn over in the air on wheels", StuntKind::Flips, 1.0),
        stunt("Drift", StuntKind::Drift, STUNT_M),
        stunt(
            "Jump off something high and land under a canopy",
            StuntKind::BaseJump,
            STUNT_M,
        ),
    ]);
    kinds
}

/// What somebody can do.
fn deeds(target: Target, person: usize) -> Vec<Offer> {
    let does = |words: &str, effect: Effect| act(words, Act::Effect(target, effect));
    vec![
        does("Turns up", Effect::Come(person)),
        does("Comes along", Effect::Follow(person)),
        does("Stays behind", Effect::Stay(person)),
        act("Walks to where you are now", Act::SendHere(target, person)),
        does("Goes away", Effect::Go(person)),
        go(
            "Goes to break something",
            Sheet::WhatObject(ObjectFor::Raid(target, person), 0),
        ),
        go(
            "Goes after somebody",
            Sheet::Who(Asks::Menace(target, person), 0),
        ),
        act("Writes to them", Act::Type(Typed::Message(target, person))),
        does("Dances", Effect::Pose(person, Pose::Dances)),
        does("Stands still", Effect::Pose(person, Pose::Stands)),
        does("Is grateful", Effect::Thank(person)),
        does("Holds it against them", Effect::Wrong(person)),
    ]
}

impl Desk {
    /// The choices of a sheet, each with what it does. `is_on` is whether the player is on a
    /// mission.
    pub(super) fn offers(&self, sheet: Sheet, is_on: bool) -> Vec<Offer> {
        let draft = &self.draft;
        match sheet {
            Sheet::Root => {
                let cast = draft.people().len()
                    + draft.things().len()
                    + draft.vehicles().len()
                    + draft.sights().len()
                    + draft.objects().len();
                let ends = draft.endings().len() + draft.failures().len();
                vec![
                    go(
                        format!("Scenes: {}", draft.scenes().len()),
                        Sheet::Scenes(0),
                    ),
                    go(format!("People, things and vehicles: {cast}"), Sheet::Cast),
                    go(
                        format!("Weather and events: {}", draft.whens().len()),
                        Sheet::Whens(0),
                    ),
                    go(format!("How it ends: {ends}"), Sheet::Endings(0)),
                    if is_on {
                        act("Leave this mission", Act::Leave)
                    } else {
                        act("Try it", Act::Try(0))
                    },
                    go("Name, start and sharing", Sheet::Passing),
                    act("Keep it and stop making it", Act::Finish),
                ]
            }
            Sheet::Passing => vec![
                act(format!("Name: {}", draft.title()), Act::Type(Typed::Title)),
                act("Begin it where you are now", Act::Here(Placed::Start)),
                go(
                    format!("Comes after: {}", self.after_words()),
                    Sheet::After(0),
                ),
                act("Share it", Act::Share),
            ],
            Sheet::Scenes(from) => {
                let all = (0..draft.scenes().len())
                    .map(|scene| go(scene_words(draft, scene), Sheet::Scene(scene)));
                let add = go("Add a scene", Sheet::GoalKinds(Target::NewScene, 0));
                listed(all.collect(), from, vec![add], Sheet::Scenes)
            }
            Sheet::Scene(scene) => self.scene_offers(scene),
            Sheet::SceneMore(scene) => {
                let mut offers = vec![act("Try it from here on", Act::Try(scene))];
                if scene > 0 {
                    offers.push(act("Have it come earlier", Act::Move(scene, false)));
                }
                if scene + 1 < draft.scenes().len() {
                    offers.push(act("Have it come later", Act::Move(scene, true)));
                }
                offers.push(act("Throw it away", Act::Out(Gone::Scene(scene))));
                offers
            }
            Sheet::Goal(part) => self.goal_offers(part),
            Sheet::Talk(scene) => {
                let says = draft.talk(scene).map_or(&[][..], |talk| &talk.says);
                let lines = (0..)
                    .zip(says)
                    .map(|(line, it)| go(it.text.clone(), Sheet::Line(scene, line)));
                let add = act("Add a line", Act::Type(Typed::NewLine(scene)));
                lines.chain([add]).take(MOST).collect()
            }
            Sheet::Line(scene, line) => vec![
                act("Say it otherwise", Act::Type(Typed::Line(scene, line))),
                self.needs_offer(Part::Line(scene, line)),
                act("Take it out", Act::Out(Gone::Line(scene, line))),
            ],
            Sheet::Answers(scene) => {
                let answers = draft.talk(scene).map_or(&[][..], |talk| &talk.answers);
                let lines = (0..)
                    .zip(answers)
                    .map(|(answer, it)| go(it.text.clone(), Sheet::Answer(scene, answer)));
                let add = act("Add an answer", Act::Type(Typed::NewAnswer(scene)));
                lines.chain([add]).take(MOST).collect()
            }
            Sheet::Answer(scene, answer) => {
                let part = Part::Answer(scene, answer);
                vec![
                    act("Say it otherwise", Act::Type(Typed::Answer(scene, answer))),
                    self.effects_offer(part),
                    self.leads_offer(part),
                    self.needs_offer(part),
                    act("Take it out", Act::Out(Gone::Answer(scene, answer))),
                ]
            }
            Sheet::Effects(part, from) => {
                let all = (0..)
                    .zip(draft.effects(part))
                    .map(|(number, it)| go(effect_words(draft, it), Sheet::Effect(part, number)));
                let add = go(
                    "Something else happens",
                    Sheet::EffectKinds(Target::On(part)),
                );
                let again = |from| Sheet::Effects(part, from);
                listed(all.collect(), from, vec![add], again)
            }
            Sheet::Effect(part, number) => {
                let has_amount = match draft.effects(part).get(number) {
                    Some(Effect::Happen(happening)) => happening.size().is_some(),
                    Some(effect) => matches!(
                        effect,
                        Effect::Pay(_)
                            | Effect::Give(..)
                            | Effect::Take(..)
                            | Effect::Hour(_)
                            | Effect::Score(_)
                    ),
                    None => return Vec::new(),
                };
                let mut offers = Vec::new();
                if has_amount {
                    offers.push(act("Some more", Act::MoreEffect(part, number, true)));
                    offers.push(act("Some less", Act::MoreEffect(part, number, false)));
                }
                offers.push(act("Take it out", Act::Out(Gone::Effect(part, number))));
                offers
            }
            Sheet::Needs(part) => {
                let mut offers = vec![go("Only if something else", Sheet::NeedKinds(part))];
                if !draft.needs(part).is_empty() {
                    offers.push(act("In any case", Act::Out(Gone::Needs(part))));
                }
                offers
            }
            Sheet::Ways(scene) => {
                let ways = draft.scenes().get(scene).map_or(&[][..], |it| &it.ways);
                let lines = (0..).zip(ways).map(|(way, it)| {
                    let when = when_words(draft, it.goal, &it.function);
                    let leads = lead_words(draft, it.next);
                    go(format!("{when}: {leads}"), Sheet::Way(scene, way))
                });
                let add = go(
                    "Add another way on",
                    Sheet::GoalKinds(Target::NewWay(scene), 0),
                );
                lines.chain([add]).take(MOST).collect()
            }
            Sheet::Way(scene, way) => {
                let part = Part::Way(scene, way);
                vec![
                    self.goal_offer(part),
                    self.effects_offer(part),
                    self.needs_offer(part),
                    self.leads_offer(part),
                    act("Take it out", Act::Out(Gone::Way(scene, way))),
                ]
            }
            Sheet::Whens(from) => {
                let all = draft.timeline().into_iter().filter_map(|number| {
                    let when = draft.whens().get(number)?;
                    let first = when.effects.first();
                    let what = first.map_or_else(
                        || next_words(draft, Part::When(number)),
                        |it| effect_words(draft, it),
                    );
                    let at = when_words(draft, when.goal, &when.function);
                    Some(go(format!("{at}: {what}"), Sheet::When(number)))
                });
                let add = go(
                    "Something more happens",
                    Sheet::EffectKinds(Target::NewWhen),
                );
                listed(all.collect(), from, vec![add], Sheet::Whens)
            }
            Sheet::When(when) => {
                let part = Part::When(when);
                vec![
                    self.goal_offer(part),
                    self.effects_offer(part),
                    self.needs_offer(part),
                    self.leads_offer(part),
                    act("Take it out", Act::Out(Gone::When(when))),
                ]
            }
            Sheet::Cast => vec![
                go(
                    format!("People: {}", draft.people().len()),
                    Sheet::People(0),
                ),
                go(
                    format!("Things: {}", draft.things().len()),
                    Sheet::Things(0),
                ),
                go(
                    format!("Vehicles: {}", draft.vehicles().len()),
                    Sheet::Vehicles,
                ),
                go(
                    format!("Sights to take pictures of: {}", draft.sights().len()),
                    Sheet::Sights(0),
                ),
                go(
                    format!(
                        "Objects to mend or to keep whole: {}",
                        draft.objects().len()
                    ),
                    Sheet::Objects(0),
                ),
                act(
                    if draft.teams().is_empty() {
                        "Two teams that score: no"
                    } else {
                        "Two teams that score: yes"
                    },
                    Act::Teams,
                ),
            ],
            Sheet::Sights(from) => {
                let all = (0..)
                    .zip(draft.sights())
                    .map(|(sight, it)| go(it.name.clone(), Sheet::Sight(sight)));
                let add = act(
                    "Add what is where you are now",
                    Act::Type(Typed::NewSight(None)),
                );
                listed(all.collect(), from, vec![add], Sheet::Sights)
            }
            Sheet::Sight(sight) => vec![
                act("Call it otherwise", Act::Type(Typed::Sight(sight))),
                act(
                    "Have it be where you are now",
                    Act::Here(Placed::Sight(sight)),
                ),
                act("It is larger", Act::MoreSight(sight, true)),
                act("It is smaller", Act::MoreSight(sight, false)),
                act("Take it out", Act::Out(Gone::Sight(sight))),
            ],
            Sheet::Objects(from) => {
                let all = (0..)
                    .zip(draft.objects())
                    .map(|(object, it)| go(it.name.clone(), Sheet::Object(object)));
                let add = go("Put something new before you", Sheet::ObjectKinds(None, 0));
                listed(all.collect(), from, vec![add], Sheet::Objects)
            }
            Sheet::Object(object) => {
                let Some(it) = draft.objects().get(object) else {
                    return Vec::new();
                };
                let broken = if it.broken {
                    "Broken from the start: yes"
                } else {
                    "Broken from the start: no"
                };
                let needs = it.needs.as_deref().map_or("nothing", item_words);
                vec![
                    act("Call it otherwise", Act::Type(Typed::Object(object))),
                    act("Put it before you", Act::Here(Placed::Object(object))),
                    act(broken, Act::Broken(object)),
                    go(
                        format!("What it takes to mend it: {needs}"),
                        Sheet::WhatItem(ItemFor::Mend(object), 0),
                    ),
                    act("Take it out", Act::Out(Gone::Object(object))),
                ]
            }
            Sheet::Tasks(scene, from) => {
                let all = (0..)
                    .zip(draft.tasks(scene))
                    .map(|(task, it)| go(it.text.clone(), Sheet::Task(scene, task)));
                let add = go("Add a task", Sheet::GoalKinds(Target::NewTask(scene), 0));
                let again = |from| Sheet::Tasks(scene, from);
                listed(all.collect(), from, vec![add], again)
            }
            Sheet::Task(scene, task) => {
                let part = Part::Task(scene, task);
                vec![
                    act("Say it otherwise", Act::Type(Typed::Task(scene, task))),
                    self.goal_offer(part),
                    self.effects_offer(part),
                    self.needs_offer(part),
                    act("Take it out", Act::Out(Gone::Task(scene, task))),
                ]
            }
            Sheet::People(from) => {
                let all = (0..)
                    .zip(draft.people())
                    .map(|(person, it)| go(it.name.clone(), Sheet::Person(person)));
                let add = act(
                    "Put somebody new before you",
                    Act::Type(Typed::NewPerson(None)),
                );
                listed(all.collect(), from, vec![add], Sheet::People)
            }
            Sheet::Person(person) => {
                let is_later = draft.people().get(person).is_some_and(|it| it.later);
                vec![
                    act("Call them otherwise", Act::Type(Typed::Person(person))),
                    act("Put them before you", Act::Here(Placed::Person(person))),
                    act(
                        if is_later {
                            "There from the start: no"
                        } else {
                            "There from the start: yes"
                        },
                        Act::Later(person),
                    ),
                    act("Take them out", Act::Out(Gone::Person(person))),
                ]
            }
            Sheet::Things(from) => {
                let all = (0..)
                    .zip(draft.things())
                    .map(|(thing, it)| go(it.name.clone(), Sheet::Thing(thing)));
                let add = go(
                    "Put something new before you",
                    Sheet::WhatItem(ItemFor::Thing(None), 0),
                );
                listed(all.collect(), from, vec![add], Sheet::Things)
            }
            Sheet::Thing(thing) => vec![
                act("Call it otherwise", Act::Type(Typed::Thing(thing))),
                act("Put it before you", Act::Here(Placed::Thing(thing))),
                act("Take it out", Act::Out(Gone::Thing(thing))),
            ],
            Sheet::Vehicles => {
                let all = (0..)
                    .zip(draft.vehicles())
                    .map(|(number, it)| go(it.kind.name(), Sheet::Vehicle(number)));
                let add = go("Put another before you", Sheet::VehicleKinds(0));
                all.chain([add]).take(MOST).collect()
            }
            Sheet::Vehicle(vehicle) => vec![
                act("Put it before you", Act::Here(Placed::Vehicle(vehicle))),
                act("Take it out", Act::Out(Gone::Vehicle(vehicle))),
            ],
            Sheet::Endings(from) => {
                let ends = (0..draft.endings().len())
                    .map(|end| go(lead_words(draft, Next::End(end)), Sheet::Ending(end)));
                let fails = (0..draft.failures().len())
                    .map(|fail| go(lead_words(draft, Next::Fail(fail)), Sheet::Failure(fail)));
                let under = vec![
                    act("Add an ending", Act::Type(Typed::NewEnding)),
                    act("Add a way to go wrong", Act::Type(Typed::NewFailure)),
                ];
                listed(ends.chain(fails).collect(), from, under, Sheet::Endings)
            }
            Sheet::Ending(ending) => vec![
                act("Say it otherwise", Act::Type(Typed::Ending(ending))),
                self.effects_offer(Part::Ending(ending)),
                act("Take it out", Act::Out(Gone::Ending(ending))),
            ],
            Sheet::Failure(failure) => vec![
                act("Say it otherwise", Act::Type(Typed::Failure(failure))),
                act("Take it out", Act::Out(Gone::Failure(failure))),
            ],
            _ => self.choices(sheet),
        }
    }

    /// The choices of a sheet that is gone once something is chosen from it.
    fn choices(&self, sheet: Sheet) -> Vec<Offer> {
        let draft = &self.draft;
        match sheet {
            Sheet::GoalKinds(target, from) => {
                listed(goal_kinds(draft, target), from, Vec::new(), |from| {
                    Sheet::GoalKinds(target, from)
                })
            }
            Sheet::Who(asks, from) => {
                let all = (0..)
                    .zip(draft.people())
                    .map(|(person, it)| act(it.name.clone(), Act::With(asks, person)));
                let add = act(
                    "Put somebody new before you",
                    Act::Type(Typed::NewPerson(Some(asks))),
                );
                let again = |from| Sheet::Who(asks, from);
                listed(all.collect(), from, vec![add], again)
            }
            Sheet::WhatThing(target, from) => {
                let all = (0..).zip(draft.things()).map(|(thing, it)| {
                    let goal = Act::Goal(target, Goal::Take(thing), String::new());
                    act(it.name.clone(), goal)
                });
                let add = go(
                    "Put something new before you",
                    Sheet::WhatItem(ItemFor::Thing(Some(target)), 0),
                );
                let again = |from| Sheet::WhatThing(target, from);
                listed(all.collect(), from, vec![add], again)
            }
            Sheet::WhatItem(purpose, from) => {
                let shines = match purpose {
                    ItemFor::Thing(target) => {
                        Some(act("Something small that shines", Act::Thing(target, None)))
                    }
                    ItemFor::Mend(object) => Some(act("Nothing", Act::MendWith(object, None))),
                    _ => None,
                };
                let items = ITEMS.iter().map(|(id, words)| {
                    let item = (*id).to_owned();
                    act(
                        *words,
                        match purpose {
                            ItemFor::Thing(target) => Act::Thing(target, Some(id)),
                            ItemFor::Have(target) => Act::Goal(target, Goal::Have(1.0), item),
                            ItemFor::Give(target) => Act::Effect(target, Effect::Give(item, 1)),
                            ItemFor::Take(target) => Act::Effect(target, Effect::Take(item, 1)),
                            ItemFor::Mend(object) => Act::MendWith(object, Some(id)),
                            ItemFor::Need(part) => Act::Need(part, Need::Item(item, 1)),
                        },
                    )
                });
                let again = |from| Sheet::WhatItem(purpose, from);
                listed(
                    shines.into_iter().chain(items).collect(),
                    from,
                    Vec::new(),
                    again,
                )
            }
            Sheet::EffectKinds(target) => vec![
                act("They are told something", Act::Type(Typed::Tell(target))),
                go("Somebody does something", Sheet::Who(Asks::Does(target), 0)),
                go("The weather or the hour changes", Sheet::Sky(target)),
                go("Something happens around them", Sheet::Events(target, 0)),
                go("Money changes hands", Sheet::Money(target)),
                go("Something changes hands", Sheet::Items(target)),
                go(
                    "It is noted for later",
                    Sheet::Notes(NoteFor::Write(target), 0),
                ),
            ],
            Sheet::Does(target, person, from) => {
                listed(deeds(target, person), from, Vec::new(), |from| {
                    Sheet::Does(target, person, from)
                })
            }
            Sheet::Money(target) => vec![
                act("They get some", Act::Effect(target, Effect::Pay(PAY))),
                act("They pay some", Act::Effect(target, Effect::Pay(-PAY))),
            ],
            Sheet::Items(target) => vec![
                go("They get it", Sheet::WhatItem(ItemFor::Give(target), 0)),
                go("They give it", Sheet::WhatItem(ItemFor::Take(target), 0)),
            ],
            Sheet::Sky(target) => vec![
                go("The weather changes", Sheet::Weathers(target, 0)),
                act(
                    "It is another hour",
                    Act::Effect(target, Effect::Hour(HOUR)),
                ),
            ],
            Sheet::Weathers(target, from) => {
                let kinds = WeatherKind::ALL.iter().map(|kind| {
                    act(
                        kind.words(),
                        Act::Effect(target, Effect::Weather(Some(*kind))),
                    )
                });
                let own = act(
                    "The weather goes its own way",
                    Act::Effect(target, Effect::Weather(None)),
                );
                let again = |from| Sheet::Weathers(target, from);
                listed(kinds.chain([own]).collect(), from, Vec::new(), again)
            }
            Sheet::Events(target, from) => {
                let breaks = (!draft.objects().is_empty()).then(|| {
                    let purpose = ObjectFor::Breaks(target);
                    go("Something breaks", Sheet::WhatObject(purpose, 0))
                });
                let scores = (!draft.teams().is_empty())
                    .then(|| act("Their team scores", Act::Effect(target, Effect::Score(1))));
                let all = (Happening::ALL.iter())
                    .map(|it| act(event_words(*it), Act::Effect(target, Effect::Happen(*it))));
                let all = breaks.into_iter().chain(scores).chain(all);
                let again = |from| Sheet::Events(target, from);
                listed(all.collect(), from, Vec::new(), again)
            }
            Sheet::Picture(target) => vec![
                go("Of a sight", Sheet::WhatSight(target, 0)),
                go(
                    "Of somebody",
                    Sheet::Who(Asks::Goal(target, About::Picture), 0),
                ),
                go(
                    "Of an object",
                    Sheet::WhatObject(ObjectFor::Picture(target), 0),
                ),
            ],
            Sheet::WhatSight(target, from) => {
                let all = (0..).zip(draft.sights()).map(|(sight, it)| {
                    let goal = Goal::Photo(Subject::Sight(sight));
                    act(it.name.clone(), Act::Goal(target, goal, String::new()))
                });
                let add = act(
                    "Add what is where you are now",
                    Act::Type(Typed::NewSight(Some(target))),
                );
                let again = |from| Sheet::WhatSight(target, from);
                listed(all.collect(), from, vec![add], again)
            }
            Sheet::WhatObject(purpose, from) => {
                let all = (0..)
                    .zip(draft.objects())
                    .map(|(object, it)| act(it.name.clone(), Act::WithObject(purpose, object)));
                let add = go(
                    "Put something new before you",
                    Sheet::ObjectKinds(Some(purpose), 0),
                );
                let again = |from| Sheet::WhatObject(purpose, from);
                listed(all.collect(), from, vec![add], again)
            }
            Sheet::ObjectKinds(purpose, from) => {
                let all = (MODELS.iter()).map(|(id, words)| act(*words, Act::Object(purpose, id)));
                let again = |from| Sheet::ObjectKinds(purpose, from);
                listed(all.collect(), from, Vec::new(), again)
            }
            Sheet::WhatTeam(target) => (0..)
                .zip(draft.teams())
                .map(|(team, it)| {
                    let goal = Act::Goal(target, Goal::Leads(team), String::new());
                    act(it.name.clone(), goal)
                })
                .take(MOST)
                .collect(),
            Sheet::Notes(purpose, from) => {
                let notes = draft.marks().into_iter();
                let all = notes.map(|word| (word.clone(), Self::with_note(purpose, word)));
                let add = matches!(purpose, NoteFor::Write(_))
                    .then(|| act("A new note", Act::Type(Typed::Note(purpose))));
                let again = |from| Sheet::Notes(purpose, from);
                listed(all.collect(), from, add.into_iter().collect(), again)
            }
            Sheet::NeedKinds(part) => {
                let mut offers = Vec::new();
                if matches!(part, Part::Answer(..)) {
                    offers.push(go("They have so much money", Sheet::Sums(part)));
                    offers.push(go(
                        "They have something",
                        Sheet::WhatItem(ItemFor::Need(part), 0),
                    ));
                }
                offers.push(go("It was noted", Sheet::Notes(NoteFor::Is(part), 0)));
                offers.push(go(
                    "It was not noted",
                    Sheet::Notes(NoteFor::IsNot(part), 0),
                ));
                offers.push(go(
                    "An earlier mission went so",
                    Sheet::Before(part, true, 0),
                ));
                offers.push(go(
                    "No earlier mission went so",
                    Sheet::Before(part, false, 0),
                ));
                offers
            }
            Sheet::Before(part, is_so, from) => {
                let all = self.earlier.iter().map(|it| {
                    let fact = it.fact.clone();
                    let need = if is_so {
                        Need::Done(fact)
                    } else {
                        Need::NotDone(fact)
                    };
                    act(it.words.clone(), Act::Need(part, need))
                });
                let again = |from| Sheet::Before(part, is_so, from);
                listed(all.collect(), from, Vec::new(), again)
            }
            Sheet::After(from) => {
                let all = (0..).zip(&self.earlier);
                let all = all.map(|(number, it)| act(it.words.clone(), Act::After(Some(number))));
                let none = act("Nothing", Act::After(None));
                listed(all.collect(), from, vec![none], Sheet::After)
            }
            Sheet::Sums(part) => (SUMS.iter())
                .map(|cents| {
                    let need = Need::Money(*cents);
                    act(need_words(&need, &[]), Act::Need(part, need))
                })
                .collect(),
            Sheet::Leads(part, from) => {
                let plain = match part {
                    Part::Way(..) => None,
                    Part::When(_) => Some(act("The scene goes on", Act::Lead(part, None))),
                    _ => Some(act("The next scene", Act::Lead(part, None))),
                };
                let scenes = (0..draft.scenes().len()).map(Next::Step);
                let ends = (0..draft.endings().len()).map(Next::End);
                let fails = (0..draft.failures().len()).map(Next::Fail);
                let all = (ends.chain(fails).chain(scenes))
                    .map(|next| act(lead_words(draft, next), Act::Lead(part, Some(next))));
                let leave = matches!(part, Part::Answer(..)).then(|| {
                    let next = Next::Leave;
                    act(lead_words(draft, next), Act::Lead(part, Some(next)))
                });
                let all = plain.into_iter().chain(leave).chain(all);
                let again = |from| Sheet::Leads(part, from);
                listed(all.collect(), from, Vec::new(), again)
            }
            Sheet::VehicleKinds(from) => {
                let all = (PropKind::ALL.iter()).map(|kind| act(kind.name(), Act::Vehicle(*kind)));
                listed(all.collect(), from, Vec::new(), Sheet::VehicleKinds)
            }
            _ => Vec::new(),
        }
    }

    fn scene_offers(&self, scene: usize) -> Vec<Offer> {
        let Some(step) = self.draft.scenes().get(scene) else {
            return Vec::new();
        };
        let part = Part::Scene(scene);
        let mut offers = vec![
            go("What there is to do", Sheet::Goal(part)),
            act(
                format!("Words: {}", step.text),
                Act::Type(Typed::Scene(scene)),
            ),
        ];
        match &step.talk {
            Some(talk) => {
                let (says, answers) = (talk.says.len(), talk.answers.len());
                offers.push(go(format!("What is said: {says}"), Sheet::Talk(scene)));
                offers.push(go(format!("Answers: {answers}"), Sheet::Answers(scene)));
            }
            None => {
                offers.push(self.effects_offer(part));
                offers.push(self.leads_offer(part));
            }
        }
        if matches!(step.goal, Goal::Tasks(_)) {
            let tasks = step.tasks.len();
            offers.insert(0, go(format!("Tasks: {tasks}"), Sheet::Tasks(scene, 0)));
            // What there is to do is in the tasks.
            offers.remove(1);
        }
        let ways = step.ways.len();
        offers.push(go(format!("Other ways on: {ways}"), Sheet::Ways(scene)));
        offers.push(go("Try, move or throw away", Sheet::SceneMore(scene)));
        offers
    }

    fn goal_offers(&self, part: Part) -> Vec<Offer> {
        let Some((goal, _)) = self.draft.goal(part) else {
            return Vec::new();
        };
        let mut offers = Vec::new();
        if amount_words(goal).is_some() {
            offers.push(act("Some more", Act::MoreGoal(part, true)));
            offers.push(act("Some less", Act::MoreGoal(part, false)));
        }
        if matches!(
            goal,
            Goal::Reach { .. } | Goal::Arrive { .. } | Goal::Escort { .. } | Goal::Direct { .. }
        ) {
            let here = Act::Here(Placed::Goal(part));
            offers.push(act("Where you are now", here));
        }
        if let (Goal::Talk(_), Part::Scene(scene)) = (goal, part) {
            let words = if self.is_by_phone(scene) {
                "On the phone: yes"
            } else {
                "On the phone: no"
            };
            offers.push(act(words, Act::ByPhone(scene)));
        }
        if let Goal::Reach { on_foot, .. } = goal {
            let words = if on_foot {
                "Only on foot: yes"
            } else {
                "Only on foot: no"
            };
            offers.push(act(words, Act::OnFoot(part)));
        }
        offers.push(go("Something else", Sheet::GoalKinds(Target::On(part), 0)));
        offers
    }

    /// What the mission comes after.
    fn after_words(&self) -> String {
        let fact = self.draft.after().first().and_then(|any| any.first());
        let Some(fact) = fact else {
            return "nothing".to_owned();
        };
        let known = self.earlier.iter().find(|it| it.fact == *fact);
        known.map_or_else(|| fact.clone(), |it| it.words.clone())
    }

    fn goal_offer(&self, part: Part) -> Offer {
        let words = self.draft.goal(part).map_or(String::new(), |(goal, item)| {
            when_words(&self.draft, goal, item)
        });
        go(format!("When: {words}"), Sheet::Goal(part))
    }

    fn effects_offer(&self, part: Part) -> Offer {
        let count = self.draft.effects(part).len();
        go(
            format!("What happens then: {count}"),
            Sheet::Effects(part, 0),
        )
    }

    fn leads_offer(&self, part: Part) -> Offer {
        let words = next_words(&self.draft, part);
        go(format!("Then comes: {words}"), Sheet::Leads(part, 0))
    }

    fn needs_offer(&self, part: Part) -> Offer {
        let needs = self.draft.needs(part);
        let words = |it| need_words(it, &self.earlier);
        let words = needs.first().map_or("in any case".to_owned(), words);
        go(format!("Only: {words}"), Sheet::Needs(part))
    }

    /// What a sheet is called and what there is to say about it.
    pub(super) fn heading(&self, sheet: Sheet) -> (String, String) {
        let draft = &self.draft;
        let scene = |scene: usize| format!("Scene {} of {}", scene + 1, draft.scenes().len());
        let heading = |title: &str, hint: &str| (title.to_owned(), hint.to_owned());
        let person = |person: usize| draft.people().get(person).map_or("", |it| &it.name);
        match sheet {
            Sheet::Root => {
                let hint = draft.problem().unwrap_or_else(|| {
                    let words = if draft.tried_s().is_some() {
                        "You came to its end. You can share it"
                    } else {
                        "It hangs together. Try it"
                    };
                    words.to_owned()
                });
                (draft.title().to_owned(), hint)
            }
            Sheet::Passing => (
                draft.title().to_owned(),
                "What others see of it first".to_owned(),
            ),
            Sheet::Scenes(_) => {
                heading("Scenes", "One after the other, unless one leads elsewhere")
            }
            Sheet::Scene(number) => {
                let text = draft.scenes().get(number).map_or("", |it| &it.text);
                (scene(number), text.to_owned())
            }
            Sheet::SceneMore(number) => (scene(number), "What is to become of it?".to_owned()),
            Sheet::Goal(part) => {
                let goal = draft.goal(part);
                let words = goal.map_or(String::new(), |(goal, item)| match part {
                    Part::Scene(_) => draft.words_for(goal, item),
                    _ => when_words(draft, goal, item),
                });
                let amount = goal.and_then(|(goal, _)| amount_words(goal));
                (words, amount.unwrap_or_else(|| "As it is".to_owned()))
            }
            Sheet::Talk(number) => {
                let talk = draft.scenes().get(number).map(|it| it.goal);
                let who = match talk {
                    Some(Goal::Talk(who)) => person(who),
                    _ => "",
                };
                (who.to_owned(), "What they say, a line at a time".to_owned())
            }
            Sheet::Line(number, line) => {
                let talk = draft.talk(number);
                let words = talk.and_then(|talk| talk.says.get(line));
                (
                    words.map_or(String::new(), |it| it.text.clone()),
                    String::new(),
                )
            }
            Sheet::Answers(_) => heading("Answers", "What the player can say to that"),
            Sheet::Answer(number, answer) => {
                let talk = draft.talk(number);
                let words = talk.and_then(|talk| talk.answers.get(answer));
                let words = words.map_or(String::new(), |it| it.text.clone());
                (words, "What comes of this answer".to_owned())
            }
            Sheet::Effects(..) => heading("What happens then", "All of it, at once"),
            Sheet::Effect(part, number) => {
                let effect = draft.effects(part).get(number);
                let words = effect.map_or(String::new(), |it| effect_words(draft, it));
                (words, String::new())
            }
            Sheet::Needs(part) => {
                let words = |it| need_words(it, &self.earlier);
                let all: Vec<String> = draft.needs(part).iter().map(words).collect();
                let hint = if all.is_empty() {
                    "in any case".to_owned()
                } else {
                    all.join("; ")
                };
                ("Only".to_owned(), hint)
            }
            Sheet::Ways(_) => heading(
                "Other ways on",
                "What else the scene can lead to, beside doing what it asks",
            ),
            Sheet::Way(number, _) => (scene(number), "Another way on".to_owned()),
            Sheet::Whens(_) => heading(
                "Weather and events",
                "What goes on beside the scenes, by the clock or by what the player does",
            ),
            Sheet::When(_) => heading("Meanwhile", "It happens once"),
            Sheet::Cast => heading(
                "People, things and vehicles",
                "Each is put down before you, where you are",
            ),
            Sheet::People(_) => heading("People", "Choose one"),
            Sheet::Person(number) => (
                person(number).to_owned(),
                "Who is not there from the start turns up later".to_owned(),
            ),
            Sheet::Things(_) => heading("Things", "To be picked up"),
            Sheet::Thing(thing) => {
                let it = draft.things().get(thing);
                let like = it.and_then(|it| it.like.as_deref()).map(item_words);
                (
                    it.map_or(String::new(), |it| it.name.clone()),
                    like.unwrap_or_default().to_owned(),
                )
            }
            Sheet::Sights(_) => heading("Sights", "To be in a picture"),
            Sheet::Sight(sight) => {
                let it = draft.sights().get(sight);
                (
                    it.map_or(String::new(), |it| it.name.clone()),
                    it.map_or(String::new(), |it| {
                        format!("About {:.0} m large, from the ground up", it.size_m)
                    }),
                )
            }
            Sheet::Objects(_) => heading("Objects", "To be mended or kept whole"),
            Sheet::Object(object) => {
                let it = draft.objects().get(object);
                (
                    it.map_or(String::new(), |it| it.name.clone()),
                    it.map_or(String::new(), |it| model_words(&it.model).to_owned()),
                )
            }
            Sheet::Tasks(number, _) => (
                scene(number),
                "Several players share them out among each other".to_owned(),
            ),
            Sheet::Task(number, task) => {
                let it = draft.tasks(number).get(task);
                let amount = it.and_then(|it| amount_words(it.goal));
                (
                    it.map_or(String::new(), |it| it.text.clone()),
                    amount.unwrap_or_else(|| "In any order with the others".to_owned()),
                )
            }
            Sheet::Vehicles => heading("Vehicles", "They stand ready for whoever plays it"),
            Sheet::Vehicle(vehicle) => {
                let kind = draft
                    .vehicles()
                    .get(vehicle)
                    .map_or("", |it| it.kind.name());
                (kind.to_owned(), String::new())
            }
            Sheet::Endings(_) => heading(
                "How it ends",
                "Whoever goes wrong goes on from where it last went well",
            ),
            Sheet::Ending(ending) => (lead_words(draft, Next::End(ending)), String::new()),
            Sheet::Failure(failure) => (lead_words(draft, Next::Fail(failure)), String::new()),
            Sheet::GoalKinds(target, _) => match target {
                Target::NewScene
                | Target::NewTask(_)
                | Target::On(Part::Scene(_) | Part::Task(..)) => {
                    heading("What is there to do?", "Stand where it is to be")
                }
                _ => heading("When does it come about?", "Stand where it is to be"),
            },
            Sheet::Who(..) => heading("Who?", "Choose one"),
            Sheet::Does(_, number, _) => (person(number).to_owned(), "What do they do?".to_owned()),
            Sheet::Picture(_) => heading("A picture of what?", "Choose one"),
            Sheet::ObjectKinds(..) => heading("What?", "It stands before you then"),
            Sheet::WhatTeam(_) => heading("Which team?", "Choose one"),
            Sheet::WhatThing(..)
            | Sheet::WhatItem(..)
            | Sheet::WhatSight(..)
            | Sheet::WhatObject(..) => heading("What?", "Choose one"),
            Sheet::EffectKinds(_) => heading("What happens?", "Choose one"),
            Sheet::Money(_) => heading("Money", "How much is said after that"),
            Sheet::Items(_) => heading("Something changes hands", "Which way?"),
            Sheet::Sky(_) | Sheet::Weathers(..) | Sheet::Events(..) => heading(
                "What happens?",
                "On a server it may be left out, as it is for everybody",
            ),
            Sheet::Notes(..) if draft.marks().is_empty() => heading(
                "Notes",
                "There is none yet. Have something be noted for later first",
            ),
            Sheet::Notes(..) => heading("Notes", "What later scenes can go by"),
            Sheet::Before(..) | Sheet::After(_) if self.earlier.is_empty() => heading(
                "Earlier missions",
                "There is none yet. Make the one that comes before first",
            ),
            Sheet::Before(..) => heading("Earlier missions", "Which one, and how did it go?"),
            Sheet::After(_) => heading(
                "Earlier missions",
                "Who has the same name in both is the same person",
            ),
            Sheet::NeedKinds(_) => heading("Only if what?", "Choose one"),
            Sheet::Sums(_) => heading("How much?", "Choose one"),
            Sheet::Leads(..) => heading("What comes then?", "Choose one"),
            Sheet::VehicleKinds(_) => heading("Which vehicle?", "Choose one"),
        }
    }
}
