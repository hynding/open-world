//! How missions are offered.

use ow_rules::rule_struct;

rule_struct! {
    /// How the people of a town offer missions.
    pub struct MissionRules under "missions" {
        /// 1 has people on the street offer missions; 0 has nobody.
        enabled: 1.0,
        /// How near a player somebody who offers one calls out to them, in
        /// metres.
        hails_within_m: 18.0,
        /// How far somebody of a mission who goes along may be left behind
        /// before it goes wrong, in metres.
        loses_beyond_m: 150.0,
        /// How near a player on a mission a friend of their group comes to be on it with
        /// them, in metres. 0 has every mission be for one.
        joins_within_m: 60.0,
        /// How many groups can be on the same mission at a time on a server, each with its own
        /// people and things. 1 has the next wait until the first is through.
        groups_most: 16.0,
        /// How far from where a mission goes on from after it went wrong a
        /// player may be and stay where they are, in metres.
        stays_within_m: 25.0,
        /// How fast somebody of a mission who is sent somewhere walks at the least, in metres
        /// per second: a brisk walk, so that who goes after them need not stand and wait.
        sent_walks_m_s: 2.4,
        /// How far off somebody who may notice that they are followed sees a player by day, in
        /// metres.
        notices_within_m: 38.0,
        /// How far off in the dark, in metres.
        notices_in_the_dark_m: 18.0,
        /// How long they walk on before they stop and look round, in seconds.
        looks_round_every_s: 16.0,
        /// How long it takes one player to mend something that is broken altogether, in seconds.
        mends_in_s: 8.0,
        /// How long it takes one person to break something that is whole, in seconds.
        breaks_in_s: 45.0,
        /// How near somebody of a mission who is after another has to be to frighten them, in
        /// metres.
        frightens_within_m: 2.2,
        /// How long it takes one of them to frighten somebody out of all their heart, in
        /// seconds.
        frightens_in_s: 22.0,
        /// How long somebody whom nobody is near takes to have all their heart again, in
        /// seconds.
        takes_heart_in_s: 60.0,
        /// How fast those who are after somebody walk, in metres per second: a little slower
        /// than whoever takes them away at a brisk walk.
        menaces_walk_m_s: 2.0,
        /// How much faster or slower a vehicle has to become at once for those who ride along
        /// to be frightened, in metres per second.
        knock_from_m_s: 4.0,
        /// How much more than that takes all their heart, in metres per second.
        knock_all_m_s: 22.0,
        /// How long a player has to be on nothing before somebody rings them up with the next
        /// part of a story, in seconds.
        rings_after_s: 45.0,
        /// How long a phone rings before whoever rings gives up, in seconds.
        rings_for_s: 25.0,
        /// How long they wait before they ring again if nobody answered, in seconds.
        rings_again_s: 240.0,
        /// The same for somebody who rings in the middle of a mission, which waits for it, in
        /// seconds.
        rings_back_s: 12.0,
        /// Who may have a mission that a player made change the weather and the hour and have
        /// things happen on a server, which everybody there shares: 0 nobody, 1 moderators,
        /// 2 everybody. In one's own world it always does.
        made_events: 1.0,
        /// 1 has a mission that a player made pay, and hand things over for good, on a server;
        /// 0 leaves that out of it there.
        made_pays: 0.0,
    }
}
