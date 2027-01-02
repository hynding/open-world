//! Reading and changing any rule of a world while it runs.

use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_rules::RuleSet;

/// The rules that are read once when a world begins, by how their names begin: to change one
/// takes another world.
const READ_ONCE: &[&str] = &[
    "session.",
    "voice.",
    "weather.",
    "ecology.",
    "halls.",
    "structure.",
    "mending.",
    "theft.",
    "festival.",
    "rebuild.",
    "supply.",
    "tenancy.",
    "net.",
    "chance.",
];

/// Has whichever of some models goes by a rule take it.
macro_rules! have_one_take {
    ($server:ident, $name:ident, $rule:ident; $($($field:ident).+),+ $(,)?) => {
        $(
            if $server.$($field).+.rule_set().get($name).is_some() {
                return Some($server.$($field).+.apply($rule).map_err(|error| error.to_string()));
            }
        )+
    };
}

impl PlayServer {
    /// What a rule is, what it may be and what it is for.
    pub(super) fn told_of_rule(&self, name: &str) -> String {
        let rules = self.rules_in_force();
        let Some(value) = rules.get(name) else {
            return format!(
                "There is no rule \"{name}\". Type rules and a word for those there are"
            );
        };
        match rules.note(name) {
            Some(note) => format!("{name} = {value}. {}", note.about.trim()),
            None => format!("{name} = {value}"),
        }
    }

    /// Changes a rule of the world that runs.
    pub(super) fn set_rule(
        &mut self,
        name: &str,
        value: f64,
        context: &mut ServerContext<'_>,
    ) -> Result<String, String> {
        let before = self.rules_in_force().get(name).ok_or_else(|| {
            format!("There is no rule \"{name}\". Type rules and a word for those there are")
        })?;
        let mut rule = RuleSet::new();
        rule.set(name, value).map_err(|error| error.to_string())?;
        if self.is_of_the_laws(name) {
            self.change_law(&rule, context)?;
        } else {
            self.have_taken(name, &rule).unwrap_or_else(|| {
                Err(format!(
                    "{name} is read when a world begins, and holds until it ends"
                ))
            })?;
            self.keep_rule(&rule);
            self.tell_rules_in_force(context);
        }
        Ok(format!("{name} is {value} now; it was {before}"))
    }

    /// Has the model that goes by a rule take it. `None` where that is read only once.
    fn have_taken(&mut self, name: &str, rule: &RuleSet) -> Option<Result<(), String>> {
        if READ_ONCE.iter().any(|begins| name.starts_with(begins)) {
            return None;
        }
        have_one_take!(self, name, rule;
            inspect.rules,
            afloat,
            town.economy,
            playgrounds.rules,
            town.work,
            town.hire,
            town.fares,
            town.conflict,
            town.law,
            town.strike,
            town.street,
            town.running,
            town.daily,
            town.groups,
            town.life,
            town.regard,
            town.rounds,
            town.till,
            town.trade,
            town.nights.rules,
            town.deliveries.rules,
            town.goods.rules,
            town.quarrels.rules,
            growth.rules,
            bridges.rules,
            underground.sewers.rules,
            exercise.rules,
            supplies.rules,
            waterspouts.rules,
            lifters.rules,
            alarms.rules,
            meters.rules,
            missions.rules,
            time_rules,
            traffic.rules,
            traffic.journeys.rules,
            traffic.refuel,
            trams.rules,
            railway.rules,
            wildlife.rules,
            damage.rules,
            damage.fire_rules,
            quakes.rules,
            slides.rules,
            works.rules,
            breakdowns.rules,
            brigade.rules,
            lift_rules,
            escalator_rules,
            hydrants.rules,
            buckets.rules,
            slings.rules,
            water_mains.rules,
            gas.rules,
            car_fires.rules,
            cordons.rules,
            scenes.rules,
            holes.rules,
            castles.rules,
            detectors.rules,
            medics.rules,
            haulouts.rules,
            snakes.rules,
            chess.rules,
            pier.rules,
            rings.rules,
            skunks.rules,
            rescues.rules,
            pets.dog_rules,
            pets.rules,
            far.rules,
            fishing.rules,
            equipment.rules,
            garage.dirt,
            garage.fuel,
            garage.tune,
            garage.boot,
            cab_rules,
            houses.rules,
            households.rules,
            haul.rules,
            lines.rules,
            felling,
            hitches.rules,
            surf.rules,
            rides.rules,
            trains.rules,
            courts.rules,
            sports.tennis,
            sports.basketball,
            sports.soccer,
            sports.baseball,
            sports.football,
            sports.catch,
            golf.rules,
            laps.rules,
            occasions.holiday,
            occasions.beach,
            occasions.finds,
            occasions.march,
            street_race.rules,
            calming.rules,
            surprises.rules.hiker,
            surprises.rules.bees,
            surprises.rules.landing,
            surprises.rules.sinkhole,
            surprises.rules.wrong_way,
            surprises.rules.windfall,
            surprises.rules.signals,
            surprises.rules.getaway,
            surprises.rules.air_show,
            whirls.rules,
            stunt_counts,
            power.rules,
            surges.rules,
            surges.tsunami_rules,
            surges.inflow.rules,
            surges.inflow.rips,
            surges.inflow.stream,
            warmth_rules,
            signal_rules,
            warning_rules,
            air_rules,
            diving.rules,
            swell.rules,
            swell.tide.rules,
            runs.rules,
            ragdoll_rules,
        );
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::PlayConfig;
    use ow_geo::Geodetic;

    /// A rule that nobody takes would be told of as one that is read only once, which may not be
    /// so.
    #[test]
    fn every_rule_is_taken_or_known_to_be_read_only_once() {
        let mut server = PlayServer::new(PlayConfig::free_play(
            Geodetic::from_degrees(0.0, 0.0, 0.0),
            0.0,
        ));
        let rules = server.rules_in_force();
        let mut left = Vec::new();
        for (name, value) in rules.iter() {
            let is_read_once = READ_ONCE.iter().any(|begins| name.starts_with(begins));
            if is_read_once || server.is_of_the_laws(name) {
                continue;
            }
            let mut rule = RuleSet::new();
            rule.set(name, value).unwrap();
            if server.have_taken(name, &rule) != Some(Ok(())) {
                left.push(name.to_owned());
            }
        }
        assert!(left.is_empty(), "nobody takes {left:?}");
        let none_begins =
            |begins: &&&str| !rules.iter().any(|(name, _)| name.starts_with(**begins));
        let idle: Vec<&&str> = READ_ONCE.iter().filter(none_begins).collect();
        assert!(idle.is_empty(), "no rule begins with {idle:?}");
    }
}
