//! Which rules a mod may change, and how far.

use ow_rules::RuleSet;

/// How many times what it was a mod may make a rule, or what share of it.
pub const MOST_TIMES: f64 = 10.0;
/// How far from zero a mod may put a rule that is zero.
const FROM_ZERO: f64 = 1.0;
/// Rules about the server and the lines to it, and not about the world:
/// whoever runs the server sets these.
const KEPT_BACK: [&str; 4] = ["lobby.", "session.", "voice.", "view."];

/// Between which values a mod may set a rule that is `was` without mods, besides 0, or `None`
/// for one that is not for mods to set.
pub fn may_be(name: &str, was: f64) -> Option<(f64, f64)> {
    if KEPT_BACK.iter().any(|kept| name.starts_with(kept)) {
        return None;
    }
    if was == 0.0 {
        return Some((-FROM_ZERO, FROM_ZERO));
    }
    let ends = (was / MOST_TIMES, was * MOST_TIMES);
    Some((ends.0.min(ends.1), ends.0.max(ends.1)))
}

/// The rules out of `asked` that a mod may set, with why for each of the
/// others. `usual` has every rule there is with its value without mods.
///
/// A rule may be zero, which is how things are switched off, or lie between
/// a tenth and ten times what it was. The world has not been tried further
/// from what it was made for, and a street with a million cars would stop it.
pub fn allowed_rules(asked: &RuleSet, usual: &RuleSet) -> (RuleSet, Vec<String>) {
    let mut allowed = RuleSet::new();
    let mut problems = Vec::new();
    for (name, value) in asked.iter() {
        let problem = match usual.get(name).map(|was| may_be(name, was)) {
            None => Some(format!("there is no rule {name}")),
            Some(None) => Some(format!("{name} is for whoever runs the server to set")),
            Some(Some((least, most))) => {
                let fits = value == 0.0 || (least..=most).contains(&value);
                (!fits).then(|| format!("{name} is {least} to {most} or 0 in a mod, not {value}"))
            }
        };
        match problem {
            Some(problem) => problems.push(problem),
            // It was read from a set, which holds only finite numbers.
            None => {
                let _ = allowed.set(name, value);
            }
        }
    }
    (allowed, problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_goes_so_far_and_no_farther() {
        let usual =
            RuleSet::parse("traffic.density 1\na.down -2\na.off 0\nlobby.max_players 32").unwrap();
        let fine = RuleSet::parse("traffic.density 10\na.down -0.2\na.off 1").unwrap();
        assert_eq!(allowed_rules(&fine, &usual), (fine.clone(), Vec::new()));
        let off = RuleSet::parse("traffic.density 0\na.down 0").unwrap();
        assert_eq!(allowed_rules(&off, &usual).0, off);
        for wrong in [
            "traffic.density 11",
            "traffic.density -1",
            "a.down 1",
            "a.off 1.5",
            "lobby.max_players 40",
            "trafic.density 1",
        ] {
            let (allowed, problems) = allowed_rules(&RuleSet::parse(wrong).unwrap(), &usual);
            assert!(allowed.is_empty() && problems.len() == 1, "{wrong}");
        }
    }
}
