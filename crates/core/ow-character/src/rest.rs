//! Sitting down to rest.

use ow_rules::rule_struct;

rule_struct! {
    /// How sitting down does someone good.
    pub struct RestRules under "rest" {
        /// 1 lets people sit down on benches; 0 does not.
        enabled: 1.0,
        /// How near a bench someone must be to sit down on it, in metres.
        reach_m: 1.8,
        /// How much faster stamina comes back than it does standing, as a
        /// multiple.
        stamina_times: 3.0,
        /// How much of their health someone wins back in a minute, as a
        /// share of the whole.
        health_per_minute: 0.25,
        /// The time in which everything that aches is gone, in seconds.
        eases_in_s: 40.0,
        /// The hour that somebody who sleeps the day wakes at, 0 to 24.
        evening_hour: 19.0,
        /// How long somebody lies there before the hours go by, in seconds.
        falls_asleep_s: 2.5,
        /// How long they lie there after that before they are up again, in seconds.
        wakes_in_s: 1.5,
    }
}

rule_struct! {
    /// What there is to drink in the street, the good it does, and coins for fountains.
    pub struct RefreshRules under "refresh" {
        /// 1 lets people drink at fountains and buy from machines; 0 does not.
        enabled: 1.0,
        /// How near someone must be to use one, in metres.
        reach_m: 1.5,
        /// The breath a drink from a fountain gives back, in seconds of sprinting.
        stamina_s: 8.0,
        /// How much a drink from a fountain cools someone who is hot, in degrees Celsius.
        cools_c: 0.4,
        /// What a bottle costs from a machine, in dollars.
        bottle_price: 2.5,
        /// What somebody tosses into the basin of a fountain for a wish, in dollars; 0 has
        /// nobody toss any.
        wish_price: 0.25,
        /// How many oranges can be picked from one tree in a day while they are ripe; 0 has
        /// nobody pick any.
        oranges: 8.0,
        /// How many flowers can be picked from one plant in a day while it is in flower; 0 has
        /// nobody pick any.
        flowers: 3.0,
        /// The share of the houses with flowers before them, 0 to 1, where somebody is out
        /// cutting some on a day.
        gardeners: 0.12,
    }
}
