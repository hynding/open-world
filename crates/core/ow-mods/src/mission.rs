//! The missions of a mod.

use crate::permission::Permission;
use crate::words::id;
use ow_scenario::{Effect, Scenario};
use std::collections::BTreeSet;

/// The most missions in one mod.
pub const MOST_MISSIONS: usize = 24;

/// Reads a mission from the lines of its block, held to what a mission that a player shares is
/// held to, or says what is wrong and in which line of the block, counted from 1, or 0 for the
/// whole of it.
pub(crate) fn parse(name: &str, lines: &str) -> Result<Scenario, (usize, String)> {
    let name = id(Some(name), "a mission's name").map_err(|why| (0, why))?;
    let text = format!("scenario {name}\n{lines}\n");
    // The first line of the text is the block's own.
    let mission =
        Scenario::parse(&text).map_err(|error| (error.line.saturating_sub(1), error.reason))?;
    if !mission.is_mission() || mission.offered_by().is_none() {
        let why = "a mission ends in some way, and begins with somebody to talk to or who calls";
        return Err((0, why.to_owned()));
    }
    Scenario::from_player(&text).map_err(|why| (0, why))
}

/// Puts a mission beside those a mod has, or says why it cannot be there.
pub(crate) fn add(missions: &mut Vec<Scenario>, mission: Scenario) -> Result<(), String> {
    if missions.iter().any(|had| had.id == mission.id) {
        return Err(format!("there are two missions called {:?}", mission.id));
    }
    if missions.len() >= MOST_MISSIONS {
        return Err(format!("a mod has at most {MOST_MISSIONS} missions"));
    }
    missions.push(mission);
    Ok(())
}

/// What a mod has to be allowed to do for an effect, if it is more than a mission does to its
/// own people and things.
fn needed_for(effect: &Effect) -> Option<Permission> {
    match effect {
        Effect::Pay(_) | Effect::Give(..) | Effect::Take(..) => Some(Permission::Players),
        Effect::Weather(_) | Effect::Hour(_) => Some(Permission::Weather),
        Effect::Happen(_) => Some(Permission::Disasters),
        _ => None,
    }
}

/// Says what a mission does that its mod does not say it may.
pub(crate) fn check(mission: &Scenario, may: &BTreeSet<Permission>) -> Result<(), String> {
    let needed = mission.effects().filter_map(needed_for);
    match needed.into_iter().find(|it| !may.contains(it)) {
        Some(permission) => Err(format!(
            "for the mission {:?} the mod has to say \"may {}\": {}",
            mission.id,
            permission.word(),
            permission.allows()
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use crate::Mod;

    const HEAD: &str = "mod a\ntitle A thing\nversion 1\nfor 1\n";
    const FIRST: &str = "\
mission lost-hat
title The lost hat
start 10 20 0
story hats
cast ada 10 20 0 | Ada
step talk ada | Talk to Ada.
say Have you seen my hat?
answer Here it is.
then found
answer No.
then sorry
end found | She has her hat.
end sorry | It is gone.
end mission
";
    const SECOND: &str = "\
mission new-hat
title A new hat
start 10 20 0
story hats
after lost-hat/sorry
cast ada 10 20 0 | Ada
step call ada | Ada calls.
say Come and see my new hat.
answer I will.
then seen
end seen | It suits her.
do pay 5
end mission
";

    #[test]
    fn missions_of_a_mod_follow_from_each_other() {
        let text = format!("{HEAD}{FIRST}{SECOND}may players\n");
        let read = Mod::parse(&text).unwrap();
        assert_eq!(read.missions.len(), 2);
        assert_eq!(read.missions[1].plot.story, "hats");
        assert!(ow_scenario::story_problems(&read.missions).is_empty());
        assert!(!read.is_only_a_place());
    }

    #[test]
    fn a_mission_does_no_more_than_the_mod_says() {
        let why = |text: String| Mod::parse(&text).unwrap_err();
        let wrong = why(format!("{HEAD}{FIRST}{SECOND}"));
        assert!(wrong.reason.contains("may players"), "{wrong}");
        assert_eq!(wrong.line, 19);
        let wrong = why(format!("{HEAD}{FIRST}{FIRST}"));
        assert!(wrong.reason.contains("two missions"), "{wrong}");
        // The line a mistake is on is that of the mod.
        let wrong = why(format!(
            "{HEAD}{}",
            FIRST.replace("story hats", "stroy hats")
        ));
        assert_eq!(wrong.line, 8, "{wrong}");
        let script = FIRST.replace("end mission", "script\nfn a() {}\nend mission");
        assert!(Mod::parse(&format!("{HEAD}{script}")).is_err());
        let wrong = why(format!(
            "{HEAD}mission a\ntitle A\nstart 1 2 0\nend mission\n"
        ));
        assert!(wrong.line >= 5, "{wrong}");
    }
}
