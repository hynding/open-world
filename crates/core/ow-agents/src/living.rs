//! What makes people on the street somebody: where they are going, how they feel, what they do
//! when something happens near them, and what of it can be overheard.

use ow_rules::rule_struct;

rule_struct! {
    /// How much people on the street go by what they want, feel and remember.
    pub struct LivingRules under "living" {
        /// 1 has people on their way to somewhere; 0 has them turn wherever a road ends.
        goals: 1.0,
        /// How far from where they set out the shops are that people go to, in metres.
        shops_within_m: 320.0,
        /// The share of people who have one shop where they are every day at the same time,
        /// from 0 to 1.
        habit_share: 0.45,
        /// The share of the others who are on their way to a shop, from 0 to 1. The rest go
        /// home, to work, or somewhere worth seeing.
        errand_share: 0.35,
        /// 1 has people turn to what happens near them, and do and say something about it; 0
        /// has nobody.
        reacts: 1.0,
        /// How many times as far as usual people notice what happens.
        notices_times: 1.0,
        /// 1 has people feel one way or another; 0 has everybody in the same mood.
        moods: 1.0,
        /// How near two people who talk a player hears what they say, in metres; 0 has nobody
        /// hear any.
        overheard_within_m: 7.0,
        /// How long one of them speaks before it is the other one's turn, in seconds.
        speaks_for_s: 3.6,
        /// How often those who walk together say something, in seconds from one time to the
        /// next, in the middle.
        company_talks_every_s: 30.0,
        /// How many times somebody has to have talked with a player before they say hello
        /// first.
        says_hello_from: 3.0,
    }
}
