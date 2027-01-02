//! Looking a set of missions over for how they follow from each other.

use crate::past::halves;
use crate::plot::{Before, Leaves, Walked};
use crate::{Past, Scenario, Went};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The most ways earlier missions can have gone that are looked at for the missions of one
/// story.
const MAX_PASTS: usize = 20_000;

/// What is wrong with missions as one follows from another, a sentence each; nothing if all is
/// well. Each has to have been read without error.
///
/// What a mission asks about has to be a mission here and a way it can go. Nobody of a story
/// goes by two names. And whoever plays the missions, each once and in any order they are
/// offered in, has to be able to come to all there is in them: to each mission, and in it to
/// each step, line, answer, other way, ending and failure.
pub fn story_problems(missions: &[Scenario]) -> Vec<String> {
    let mut problems = unknown_facts(missions);
    problems.extend(two_names(missions));
    if problems.is_empty() {
        for group in groups(missions) {
            problems.extend(never_reached(&group));
        }
    }
    problems
}

/// What is asked about that no mission here can bring about.
fn unknown_facts(missions: &[Scenario]) -> Vec<String> {
    let mut problems = Vec::new();
    for mission in missions {
        for fact in mission.asked_of_before() {
            let (id, word) = halves(fact);
            let Some(asked) = missions.iter().find(|it| it.id == id) else {
                problems.push(format!("{}: there is no mission {id:?}", mission.id));
                continue;
            };
            let has = |word: &str| {
                asked.plot.endings.iter().any(|it| it.id == word) || asked.noted().contains(word)
            };
            if word.is_some_and(|word| !has(word)) {
                problems.push(format!("{}: nothing brings about {fact:?}", mission.id));
            }
        }
    }
    problems
}

/// People of one story who go by one word and have two names.
fn two_names(missions: &[Scenario]) -> Vec<String> {
    let mut names: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    let mut problems = Vec::new();
    for mission in missions.iter().filter(|it| !it.plot.story.is_empty()) {
        for member in &mission.plot.cast {
            let known = names
                .entry((&mission.plot.story, &member.id))
                .or_insert(&member.name);
            if *known != member.name {
                problems.push(format!(
                    "{}: {:?} is called {:?} here and {known:?} before",
                    mission.id, member.id, member.name
                ));
            }
        }
    }
    problems
}

/// The missions that hang together by what they ask about each other. One that stands by
/// itself is left out: it was looked over as it was read.
fn groups(missions: &[Scenario]) -> Vec<Vec<&Scenario>> {
    let mut group: Vec<usize> = (0..missions.len()).collect();
    for (index, mission) in missions.iter().enumerate() {
        for fact in mission.asked_of_before() {
            let asked = missions.iter().position(|it| it.id == halves(fact).0);
            let ends = asked.and_then(|asked| Some((*group.get(asked)?, *group.get(index)?)));
            if let Some((one, other)) = ends {
                for it in group.iter_mut().filter(|it| **it == one) {
                    *it = other;
                }
            }
        }
    }
    let mut all: BTreeMap<usize, Vec<&Scenario>> = BTreeMap::new();
    for (mission, group) in missions.iter().zip(group) {
        all.entry(group).or_default().push(mission);
    }
    all.into_values().filter(|group| group.len() > 1).collect()
}

/// What nobody can come to in missions that ask about each other.
fn never_reached(missions: &[&Scenario]) -> Vec<String> {
    let asked: BTreeSet<&str> = (missions.iter())
        .flat_map(|mission| mission.asked_of_before())
        .collect();
    let mut seen_in: Vec<Option<Walked>> = missions.iter().map(|_| None).collect();
    // How each mission can go by what it asks about, as most pasts are the same to it.
    let mut goes: BTreeMap<(usize, Vec<bool>), BTreeSet<Vec<String>>> = BTreeMap::new();
    let begin: BTreeSet<String> = BTreeSet::new();
    let mut pasts = BTreeSet::from([begin.clone()]);
    let mut open = VecDeque::from([begin]);
    while let Some(facts) = open.pop_front() {
        let past = Past::supposing(&facts);
        for (index, mission) in missions.iter().enumerate() {
            if facts.contains(&mission.id) || !mission.may_follow(&past) {
                continue;
            }
            let about = mission.asked_of_before();
            let so = about.iter().map(|fact| past.holds(fact)).collect();
            let ends = goes.entry((index, so)).or_insert_with(|| {
                let walked = mission.walk(true, None, Before::This(&past));
                let ends = (walked.outcomes.iter())
                    .map(|(ending, notes)| left_by(mission, *ending, notes, &asked))
                    .collect();
                if let Some(seen) = seen_in.get_mut(index) {
                    seen.get_or_insert_default().take_in(walked);
                }
                ends
            });
            for end in ends.iter() {
                let facts: BTreeSet<String> = facts.iter().chain(end).cloned().collect();
                if !pasts.contains(&facts) {
                    if pasts.len() >= MAX_PASTS {
                        let ids: Vec<&str> = missions.iter().map(|it| it.id.as_str()).collect();
                        return vec![format!(
                            "there are too many ways through {} to look at",
                            ids.join(", ")
                        )];
                    }
                    pasts.insert(facts.clone());
                    open.push_back(facts);
                }
            }
        }
    }
    let told = missions.iter().zip(&seen_in);
    told.flat_map(|(mission, seen)| match seen {
        Some(seen) => missed(mission, seen),
        None => vec![format!("{}: it is never offered", mission.id)],
    })
    .collect()
}

/// The facts one ending of a mission leaves behind, of those that are asked about, and that it
/// has been played.
fn left_by(
    mission: &Scenario,
    ending: usize,
    notes: &BTreeSet<String>,
    asked: &BTreeSet<&str>,
) -> Vec<String> {
    let mut past = Past::default();
    let ending = mission.plot.endings.get(ending);
    let went = Went {
        ending: ending.map(|it| it.id.clone()).unwrap_or_default(),
        notes: notes.clone(),
    };
    past.went(&mission.id, went);
    let held = asked.iter().filter(|fact| past.holds(fact));
    let mut facts: Vec<String> = held.map(|fact| (*fact).to_owned()).collect();
    facts.push(mission.id.clone());
    facts
}

/// What of a mission is not among all that was seen of it.
fn missed(mission: &Scenario, seen: &Walked) -> Vec<String> {
    let id = &mission.id;
    let mut problems = Vec::new();
    for (index, step) in mission.steps.iter().enumerate() {
        let text = &step.text;
        if !seen.steps.contains(&index) {
            problems.push(format!("{id}: nobody comes to the step {text:?}"));
            continue;
        }
        if let Some(talk) = &step.talk {
            for (number, line) in talk.says.iter().enumerate() {
                if !seen.said.contains(&(index, number)) {
                    problems.push(format!("{id}: nobody hears {:?}", line.text));
                }
            }
            for (number, answer) in talk.answers.iter().enumerate() {
                if !seen.exits.contains(&(index, Leaves::Answer(number))) {
                    problems.push(format!("{id}: nobody can answer {:?}", answer.text));
                }
            }
        }
        for number in 0..step.ways.len() {
            if !seen.exits.contains(&(index, Leaves::Way(number))) {
                problems.push(format!(
                    "{id}: nobody takes way {} of the step {text:?}",
                    number + 1
                ));
            }
        }
    }
    for number in 0..mission.plot.whens.len() {
        let leaves = Leaves::When(number);
        if !seen.exits.iter().any(|(_, by)| *by == leaves) {
            problems.push(format!("{id}: `when` {} never comes about", number + 1));
        }
    }
    for (number, ending) in mission.plot.endings.iter().enumerate() {
        if !seen.outcomes.iter().any(|(it, _)| *it == number) {
            problems.push(format!("{id}: nobody comes to the end {:?}", ending.id));
        }
    }
    for (number, failure) in mission.plot.failures.iter().enumerate() {
        if !seen.failures.contains(&number) {
            problems.push(format!("{id}: nobody fails by {:?}", failure.id));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "scenario ring\n\
        title The ring\n\
        story rings\n\
        cast rosa 34.0101 -118.4960 180 | Rosa Delgado\n\
        step talk rosa | Hear her out.\n\
        say Is this yours?\n\
        answer Yes.\n\
        do mark lied\n\
        then kept\n\
        answer No.\n\
        then returned\n\
        end kept | You kept it.\n\
        end returned | You gave it back.\n";

    fn second(lines: &str) -> String {
        format!(
            "scenario tail\n\
             title The tail\n\
             story rings\n\
             after ring/lied ring/returned\n\
             cast rosa 34.0101 -118.4960 180 | Rosa Delgado\n\
             step call rosa | Answer your phone.\n\
             say Rosa here.\n\
             {lines}\
             answer Good bye.\n\
             then over\n\
             end over | That was that.\n"
        )
    }

    fn problems(texts: &[&str]) -> Vec<String> {
        let read = texts.iter().map(|it| Scenario::parse(it).unwrap());
        story_problems(&read.collect::<Vec<_>>())
    }

    #[test]
    fn missions_that_follow_from_each_other_are_well() {
        let lines = "say You lied to me.\nneed done ring/kept\n\
                     say You are honest.\nneed not-done ring/lied\n";
        assert_eq!(problems(&[FIRST, &second(lines)]), Vec::<String>::new());
    }

    #[test]
    fn what_nobody_brings_about_is_found() {
        let told = problems(&[FIRST, &second("say Hm.\nneed done ring/sold\n")]);
        assert_eq!(told.len(), 1);
        assert!(told[0].contains("ring/sold"), "{told:?}");
        let told = problems(&[&second("")]);
        assert!(told[0].contains("no mission \"ring\""), "{told:?}");
    }

    #[test]
    fn what_nobody_comes_to_is_found() {
        // Whoever lied has also kept it, so the two are never apart.
        let lines = "answer Sorry.\nneed done ring/lied\nneed not-done ring/kept\nthen over\n";
        let told = problems(&[FIRST, &second(lines)]);
        assert_eq!(told, ["tail: nobody can answer \"Sorry.\""]);
        let other = FIRST.replace("Rosa Delgado", "Ana Delgado");
        let told = problems(&[&other, &second("")]);
        assert!(told[0].contains("Ana Delgado"), "{told:?}");
    }

    #[test]
    fn a_mission_that_never_comes_up_is_found() {
        let round = |id: &str, after: &str| {
            second("")
                .replace("scenario tail", &format!("scenario {id}"))
                .replace("ring/lied ring/returned", after)
        };
        let told = problems(&[&round("one", "two"), &round("two", "one")]);
        assert_eq!(told.len(), 2);
        assert!(told[0].contains("never offered"), "{told:?}");
    }
}
