//! What follows harm done to people and their things: a warning, then the police.
//!
//! Everything a player does that is against the law and that somebody saw adds to the
//! attention they have drawn. A little earns a warning and fades with time. More sends an
//! officer, who comes from a real distance and so takes real time to arrive, on foot or by
//! car. Worse harm, or more of it while they look, brings more of them. They go by what
//! they see: a player they have lost sight of is looked for where they were seen last, and
//! has got away once nobody has seen them for long enough. Whoever is stopped pays for
//! what they did. Nobody is hurt or held for long. All of it is in the `law` rules.

use ow_rules::rule_struct;

rule_struct! {
    /// How the law answers harm done to people.
    pub struct LawRules under "law" {
        /// 1 has the law take notice; 0 has nobody ever come.
        enabled: 1.0,
        /// The attention a push draws.
        push_heat: 1.0,
        /// The attention knocking someone down with a car draws.
        knock_heat: 2.0,
        /// The attention striking someone draws.
        strike_heat: 1.0,
        /// The attention that giving someone first aid takes off again.
        first_aid_amends: 1.0,
        /// The attention running into a car in traffic draws.
        collision_heat: 1.0,
        /// The attention driving off in someone's parked car draws.
        take_car_heat: 2.0,
        /// The attention breaking what belongs to somebody draws.
        damage_heat: 1.0,
        /// The attention breaking into somebody's home draws.
        break_in_heat: 3.0,
        /// The attention staying in one when told to go draws.
        trespass_heat: 3.0,
        /// The attention taking what belongs to somebody draws.
        theft_heat: 2.0,
        /// The attention driving on when told to pull over draws.
        flee_heat: 1.0,
        /// The attention driving too fast in front of the police draws.
        speeding_heat: 3.0,
        /// The attention driving over a red light in front of them draws.
        red_light_heat: 3.0,
        /// The share of the cars on the roads that are police on patrol, 0 to 1.
        patrol_share: 0.02,
        /// How far off a police car on patrol sees how somebody drives, in metres.
        patrol_sees_m: 90.0,
        /// How many times the usual speed of a road is too fast; 0 has nobody mind.
        too_fast_times: 1.4,
        /// How long somebody has to drive as fast as that to be stopped for it, in seconds.
        too_fast_s: 1.5,
        /// Whoever goes over the line at a red light slower than this is let be, in
        /// metres per second: they may turn right there.
        red_light_from_m_s: 5.0,
        /// 1 has harm to things go unnoticed when nobody is there to see it; 0 has
        /// all of it noticed.
        witnesses: 1.0,
        /// How far off somebody sees such a thing, in metres.
        witness_m: 45.0,
        /// Attention at or above this earns a warning.
        warn_at: 1.0,
        /// Attention at or above this sends an officer.
        sought_at: 3.0,
        /// Attention at or above this has a second one come.
        second_at: 6.0,
        /// Attention at or above this has a third one come, and a helicopter.
        search_at: 9.0,
        /// 1 has a helicopter come at that; 0 has none.
        helicopter: 1.0,
        /// How many officers have to be wanted after a player who drives on for the police to
        /// block the road ahead of them; 0 has them never do it.
        block_from: 2.0,
        /// How long such a player has driven on before they do, in seconds.
        block_after_s: 25.0,
        /// How long after one road block the next may come, in seconds.
        block_every_s: 60.0,
        /// How far ahead along the road it is at least, in metres.
        block_ahead_m: 170.0,
        /// How long one unit of attention takes to fade while nobody
        /// is looking for the player, in seconds.
        cool_seconds: 45.0,
        /// How far away the officer sets out from, in metres.
        officer_from_m: 120.0,
        /// How fast the officer comes, in metres per second: a run.
        officer_m_s: 5.0,
        /// 1 has officers follow players into buildings; 0 has them stay outside.
        goes_in: 1.0,
        /// How fast an officer goes after a player inside a building, in metres per second.
        indoors_m_s: 3.6,
        /// How fast an officer goes who looks through a building for one, in metres per second.
        searches_m_s: 1.9,
        /// How far off an officer inside a building hears a player who does not keep low walk
        /// about on the same floor, in metres.
        hears_m: 7.0,
        /// 1 has police cars come after players who drive; 0 has every
        /// officer come on foot.
        cars: 1.0,
        /// How near a police car must be to have a player who drives stop, in
        /// metres.
        pulls_over_within_m: 14.0,
        /// How long a player must stand near it to have been stopped, in
        /// seconds.
        pulls_over_s: 1.5,
        /// How near the officer must come to stop the player, in metres.
        reach_m: 2.5,
        /// 1 has officers look through the bag and the car of whoever they have stopped, and take
        /// what belongs to somebody else; 0 has them leave both alone.
        searches: 1.0,
        /// How near a car stands that whoever they have stopped drove last, for them to look
        /// through it, in metres.
        searches_car_m: 15.0,
        /// What each thing they find adds to the penalty, in dollars.
        found_dollars: 60.0,
        /// The most that what they find adds to it, in dollars.
        found_most_dollars: 300.0,
        /// How long an officer holds somebody on foot whom they have stopped, in seconds; 0 for
        /// not at all.
        holds_s: 4.0,
        /// How many times whoever is held has to jump to break free; 0 has nobody break free.
        struggles: 9.0,
        /// How long an officer somebody broke free of needs to come after them again, in
        /// seconds.
        shaken_off_s: 2.5,
        /// What being stopped costs whatever it is for, in dollars.
        penalty_dollars: 100.0,
        /// What each push and each time taking hold of somebody adds, in dollars.
        push_dollars: 50.0,
        /// What each blow adds, in dollars.
        strike_dollars: 75.0,
        /// What each person or rider knocked down adds, in dollars.
        knock_dollars: 150.0,
        /// What each car run into adds, in dollars.
        collision_dollars: 75.0,
        /// What each car taken adds, in dollars.
        take_car_dollars: 300.0,
        /// What each thing broken adds, in dollars.
        damage_dollars: 100.0,
        /// What breaking into a home adds, in dollars.
        break_in_dollars: 400.0,
        /// What staying in one when told to go adds, in dollars.
        trespass_dollars: 100.0,
        /// What each thing taken adds, in dollars.
        theft_dollars: 200.0,
        /// What driving on when told to pull over adds, in dollars.
        flee_dollars: 150.0,
        /// What driving too fast adds, in dollars.
        speeding_dollars: 100.0,
        /// What driving over a red light adds, in dollars.
        red_light_dollars: 150.0,
        /// A player farther than this from an officer is out of
        /// sight by day, in metres.
        lose_beyond_m: 160.0,
        /// The share of that at night, 0 to 1.
        night_sight: 0.5,
        /// The share of that at which a player who keeps low is seen, 0 to 1.
        low_sight: 0.4,
        /// How far from where a player was seen last the search for them goes, in
        /// metres.
        search_within_m: 45.0,
        /// How long a player must stay out of sight to be lost, in seconds.
        search_seconds: 60.0,
        /// How many officers have to be out for a player who is stopped to be
        /// taken to the police station.
        station_from: 3.0,
    }
}

/// Something that is against the law.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Offence {
    /// Pushed somebody over, or took hold of them.
    Push,
    /// Struck somebody, by hand or with something thrown.
    Strike,
    /// Knocked somebody down with a vehicle.
    KnockDown,
    /// Ran into somebody's car.
    Collision,
    /// Drove off in somebody's car.
    TakeCar,
    /// Broke what belongs to somebody.
    Damage,
    /// Broke into somebody's home.
    BreakIn,
    /// Stayed in somebody's home when told to go.
    Trespass,
    /// Took what belongs to somebody.
    Theft,
    /// Drove over a red light.
    RedLight,
    /// Drove too fast.
    Speeding,
    /// Drove on when told to pull over.
    Flee,
}

impl Offence {
    /// How many kinds there are.
    pub const COUNT: usize = 12;
    /// All of them, the worst first.
    pub const ALL: [Self; Self::COUNT] = [
        Self::KnockDown,
        Self::BreakIn,
        Self::TakeCar,
        Self::Theft,
        Self::Strike,
        Self::Push,
        Self::Damage,
        Self::Trespass,
        Self::Collision,
        Self::RedLight,
        Self::Speeding,
        Self::Flee,
    ];

    /// The attention it draws, in the units of the rules.
    pub fn heat(self, rules: &LawRules) -> f64 {
        match self {
            Self::Push => rules.push_heat,
            Self::Strike => rules.strike_heat,
            Self::KnockDown => rules.knock_heat,
            Self::Collision => rules.collision_heat,
            Self::TakeCar => rules.take_car_heat,
            Self::Damage => rules.damage_heat,
            Self::BreakIn => rules.break_in_heat,
            Self::Trespass => rules.trespass_heat,
            Self::Theft => rules.theft_heat,
            Self::RedLight => rules.red_light_heat,
            Self::Speeding => rules.speeding_heat,
            Self::Flee => rules.flee_heat,
        }
    }

    /// What it adds to a penalty each time, in dollars.
    pub fn dollars(self, rules: &LawRules) -> f64 {
        match self {
            Self::Push => rules.push_dollars,
            Self::Strike => rules.strike_dollars,
            Self::KnockDown => rules.knock_dollars,
            Self::Collision => rules.collision_dollars,
            Self::TakeCar => rules.take_car_dollars,
            Self::Damage => rules.damage_dollars,
            Self::BreakIn => rules.break_in_dollars,
            Self::Trespass => rules.trespass_dollars,
            Self::Theft => rules.theft_dollars,
            Self::RedLight => rules.red_light_dollars,
            Self::Speeding => rules.speeding_dollars,
            Self::Flee => rules.flee_dollars,
        }
    }

    /// What it is called after "for".
    pub fn words(self) -> &'static str {
        match self {
            Self::Push => "pushing people",
            Self::Strike => "striking people",
            Self::KnockDown => "knocking people down",
            Self::Collision => "running into cars",
            Self::TakeCar => "taking a car",
            Self::Damage => "breaking things",
            Self::BreakIn => "breaking into a home",
            Self::Trespass => "staying in a home uninvited",
            Self::Theft => "taking what is not yours",
            Self::RedLight => "driving over a red light",
            Self::Speeding => "driving too fast",
            Self::Flee => "driving on",
        }
    }
}

/// How the law stands towards a player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Standing {
    /// Nobody is interested.
    #[default]
    Unnoticed,
    /// Warned: more of the same sends an officer.
    Warned,
    /// Officers are on the way: this many are wanted, 1 to 3.
    Sought(u8),
}

/// How a search for a player ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchEnd {
    /// An officer reached the player, who owes this many cents.
    Stopped {
        /// The penalty, in cents.
        penalty_cents: i64,
        /// The worst of what they did, if anything is known.
        worst: Option<Offence>,
        /// Whether they are taken to the police station.
        to_station: bool,
    },
    /// The player stayed out of sight until the search was given up.
    Lost,
}

/// What the officers who look for a player know of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Search {
    /// How far the nearest officer is from the player, in metres.
    pub apart_m: f64,
    /// Whether any of them sees the player.
    pub is_seen: bool,
    /// Whether one of them has come to where the player was seen last, or
    /// nearly, and looks round there.
    pub is_there: bool,
}

/// How many times as long as a search takes officers who cannot come to where a player was
/// seen last go on trying.
const TRIES_TIMES: f64 = 3.0;

/// The attention one player has drawn, and for what.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Attention {
    /// How much, in the units of the `law` rules.
    heat: f64,
    /// Whether an officer is looking for the player.
    sought: bool,
    /// How long the player has been out of every officer's sight while they looked
    /// where they had seen them, in seconds.
    away_s: f64,
    /// How long they have been out of sight altogether, in seconds.
    unseen_s: f64,
    /// How many times they did each thing, in the order of [`Offence::ALL`].
    did: [u16; Offence::COUNT],
}

impl Attention {
    /// How much attention the player has drawn, in the units of the rules.
    pub fn heat(&self) -> f64 {
        self.heat
    }

    /// Whether officers look for the player and none has seen them for a moment.
    pub fn is_out_of_sight(&self) -> bool {
        self.sought && self.unseen_s > 0.0
    }

    /// How the law stands towards the player.
    pub fn standing(&self, rules: &LawRules) -> Standing {
        if self.sought {
            let more = [rules.second_at, rules.search_at];
            let more = more.iter().filter(|at| self.heat >= **at).count();
            Standing::Sought(1 + more as u8)
        } else if rules.enabled >= 0.5 && self.heat > 0.0 && self.heat >= rules.warn_at {
            Standing::Warned
        } else {
            Standing::Unnoticed
        }
    }

    /// Adds what an offence draws, `times` over. Returns the new standing
    /// when the offence raised it.
    pub fn commit(&mut self, offence: Offence, times: f64, rules: &LawRules) -> Option<Standing> {
        let before = self.heat;
        let raised = self.offend(offence.heat(rules) * times, rules);
        if self.heat > before {
            let place = Offence::ALL.iter().position(|it| *it == offence);
            if let Some(count) = place.and_then(|place| self.did.get_mut(place)) {
                *count = count.saturating_add(1);
            }
        }
        raised
    }

    /// Adds so much attention for nothing in particular. Returns the new standing when
    /// that raised it.
    pub fn offend(&mut self, heat: f64, rules: &LawRules) -> Option<Standing> {
        if rules.enabled < 0.5 || !heat.is_finite() || heat <= 0.0 {
            return None;
        }
        let before = self.standing(rules);
        self.heat += heat;
        if self.heat >= rules.sought_at && !self.sought {
            self.sought = true;
            (self.away_s, self.unseen_s) = (0.0, 0.0);
        }
        let after = self.standing(rules);
        (after != before).then_some(after)
    }

    /// Takes some attention off for having put something right. An officer
    /// who is on the way still comes.
    pub fn make_amends(&mut self, heat: f64) {
        if heat.is_finite() && heat > 0.0 {
            self.heat = (self.heat - heat).max(0.0);
        }
    }

    /// An officer who was after the player has heard them out and lets it stay at a warning: what
    /// they did is not forgotten before that has faded. Returns the worst of it.
    pub fn is_let_off(&mut self, rules: &LawRules) -> Option<Offence> {
        let worst = self.worst();
        *self = Self {
            heat: rules.warn_at.clamp(0.0, rules.sought_at.max(0.0)),
            did: self.did,
            ..Self::default()
        };
        worst
    }

    /// The player has come to an officer by themselves. Returns what it costs them, in cents, of
    /// which `share` is asked, from 0 to 1, and the worst of what they did.
    pub fn gives_up(&mut self, share: f64, rules: &LawRules) -> (i64, Option<Offence>) {
        let penalty = self.penalty_cents(rules) as f64 * share.clamp(0.0, 1.0);
        let worst = self.worst();
        *self = Self::default();
        (penalty.round() as i64, worst)
    }

    /// What being stopped now costs, in cents.
    pub fn penalty_cents(&self, rules: &LawRules) -> i64 {
        let each = Offence::ALL.iter().zip(self.did);
        let dollars: f64 = each
            .map(|(offence, times)| offence.dollars(rules).max(0.0) * f64::from(times))
            .sum();
        ((rules.penalty_dollars.max(0.0) + dollars) * 100.0).round() as i64
    }

    /// The worst thing they did that is known.
    pub fn worst(&self) -> Option<Offence> {
        let mut each = Offence::ALL.iter().zip(self.did);
        each.find(|(_, times)| *times > 0)
            .map(|(offence, _)| *offence)
    }

    /// Lets `dt` seconds pass. While nobody is looking, attention
    /// fades and what it was for is forgotten with the last of it. While officers are
    /// looking, `search` is what they know, and the search may end: say `None` for
    /// officers who have not set out yet.
    pub fn pass(&mut self, dt: f64, search: Option<Search>, rules: &LawRules) -> Option<SearchEnd> {
        let dt = dt.max(0.0);
        if !self.sought {
            if rules.cool_seconds > 0.0 {
                self.heat = (self.heat - dt / rules.cool_seconds).max(0.0);
            }
            if self.heat <= 0.0 {
                self.did = [0; Offence::COUNT];
            }
            return None;
        }
        let search = search?;
        if search.apart_m <= rules.reach_m {
            let end = SearchEnd::Stopped {
                penalty_cents: self.penalty_cents(rules),
                worst: self.worst(),
                to_station: matches!(self.standing(rules), Standing::Sought(wanted)
                    if f64::from(wanted) >= rules.station_from),
            };
            *self = Self::default();
            return Some(end);
        }
        if search.is_seen {
            (self.away_s, self.unseen_s) = (0.0, 0.0);
            return None;
        }
        self.unseen_s += dt;
        if search.is_there || search.apart_m > rules.lose_beyond_m {
            self.away_s += dt;
        }
        if self.away_s < rules.search_seconds && self.unseen_s < rules.search_seconds * TRIES_TIMES
        {
            return None;
        }
        // Lost, but not forgotten: the next offence brings a warning's
        // worth of attention with it.
        *self = Self {
            heat: rules.warn_at.clamp(0.0, rules.sought_at.max(0.0)) * 0.5,
            did: self.did,
            ..Self::default()
        };
        Some(SearchEnd::Lost)
    }
}

/// Where officers who have lost sight of a player look next, as metres east and north of
/// where the player was seen last: farther out each time and never twice the same way.
pub fn looks_at(step: u32, within_m: f64) -> (f64, f64) {
    /// The part of a turn that never comes round to where it was.
    const TURN_RAD: f64 = 2.399_963;
    let out_m = within_m.max(0.0) * (f64::from(step % 12 + 1) / 12.0).sqrt();
    let (sin, cos) = (f64::from(step) * TURN_RAD).sin_cos();
    (sin * out_m, cos * out_m)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(apart_m: f64) -> Option<Search> {
        Some(Search {
            apart_m,
            is_seen: true,
            is_there: false,
        })
    }

    fn unseen(apart_m: f64, is_there: bool) -> Option<Search> {
        Some(Search {
            apart_m,
            is_seen: false,
            is_there,
        })
    }

    #[test]
    fn whoever_talks_to_an_officer_is_warned_or_pays_less() {
        let rules = LawRules::default();
        let mut attention = Attention::default();
        for _ in 0..4 {
            attention.commit(Offence::Push, 1.0, &rules);
        }
        assert!(matches!(attention.standing(&rules), Standing::Sought(_)));
        let mut other = attention;
        let full_cents = attention.penalty_cents(&rules);
        assert_eq!(attention.is_let_off(&rules), Some(Offence::Push));
        assert_eq!(attention.standing(&rules), Standing::Warned);
        let (cents, worst) = other.gives_up(0.5, &rules);
        assert_eq!((cents * 2, worst), (full_cents, Some(Offence::Push)));
        assert_eq!(other.standing(&rules), Standing::Unnoticed);
    }

    #[test]
    fn one_push_earns_a_warning_that_fades() {
        let rules = LawRules::default();
        let mut attention = Attention::default();
        assert_eq!(attention.standing(&rules), Standing::Unnoticed);
        assert_eq!(
            attention.commit(Offence::Push, 1.0, &rules),
            Some(Standing::Warned)
        );
        assert_eq!(attention.worst(), Some(Offence::Push));
        assert_eq!(attention.pass(10.0, None, &rules), None);
        assert_eq!(attention.standing(&rules), Standing::Unnoticed);
        for _ in 0..10 {
            attention.pass(10.0, None, &rules);
        }
        assert_eq!(attention, Attention::default());
    }

    #[test]
    fn enough_harm_sends_an_officer_and_the_penalty_is_for_what_was_done() {
        let rules = LawRules::default();
        let mut attention = Attention::default();
        assert_eq!(
            attention.commit(Offence::KnockDown, 1.0, &rules),
            Some(Standing::Warned)
        );
        assert_eq!(
            attention.commit(Offence::Push, 1.0, &rules),
            Some(Standing::Sought(1))
        );
        assert_eq!(attention.commit(Offence::Push, 1.0, &rules), None);
        // Attention does not fade while the officer is coming.
        assert_eq!(attention.pass(100.0, seen(80.0), &rules), None);
        assert_eq!(attention.standing(&rules), Standing::Sought(1));
        assert_eq!(
            attention.pass(0.1, seen(2.0), &rules),
            Some(SearchEnd::Stopped {
                penalty_cents: 35_000,
                worst: Some(Offence::KnockDown),
                to_station: false,
            })
        );
        assert_eq!(attention, Attention::default());
    }

    #[test]
    fn worse_harm_brings_more_of_them_and_ends_at_the_station() {
        let rules = LawRules::default();
        let mut attention = Attention::default();
        let raised: Vec<Option<Standing>> = (0..5)
            .map(|_| attention.commit(Offence::TakeCar, 1.0, &rules))
            .collect();
        assert_eq!(
            raised,
            [
                Some(Standing::Warned),
                Some(Standing::Sought(1)),
                Some(Standing::Sought(2)),
                None,
                Some(Standing::Sought(3)),
            ]
        );
        assert!(matches!(
            attention.pass(0.1, seen(1.0), &rules),
            Some(SearchEnd::Stopped {
                to_station: true,
                penalty_cents: 160_000,
                ..
            })
        ));
    }

    #[test]
    fn a_player_who_stays_out_of_sight_is_lost() {
        let rules = LawRules::default();
        let mut attention = Attention::default();
        attention.offend(rules.sought_at, &rules);
        assert_eq!(attention.pass(50.0, unseen(400.0, false), &rules), None);
        assert!(attention.is_out_of_sight());
        // Coming back into sight starts the count again.
        assert_eq!(attention.pass(1.0, seen(100.0), &rules), None);
        assert!(!attention.is_out_of_sight());
        // Nobody gives up before they have looked where the player was.
        assert_eq!(attention.pass(50.0, unseen(50.0, false), &rules), None);
        assert_eq!(attention.pass(50.0, unseen(30.0, true), &rules), None);
        assert_eq!(
            attention.pass(10.0, unseen(30.0, true), &rules),
            Some(SearchEnd::Lost)
        );
        assert_eq!(attention.standing(&rules), Standing::Unnoticed);
        // The next push is a warning at once.
        assert_eq!(
            attention.commit(Offence::Push, 1.0, &rules),
            Some(Standing::Warned)
        );
    }

    #[test]
    fn officers_who_cannot_come_near_give_up_in_the_end() {
        let rules = LawRules::default();
        let mut attention = Attention::default();
        attention.offend(rules.sought_at, &rules);
        let mut waited_s = 0.0;
        while attention.pass(1.0, unseen(100.0, false), &rules).is_none() {
            waited_s += 1.0;
            assert!(waited_s < 1_000.0);
        }
        assert!(waited_s > rules.search_seconds * 2.0);
    }

    #[test]
    fn they_look_all_round_and_not_too_far() {
        let places: Vec<(f64, f64)> = (0..12).map(|step| looks_at(step, 45.0)).collect();
        assert!(places.iter().all(|(e, n)| e.hypot(*n) <= 45.01));
        for quarter in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            assert!(
                places
                    .iter()
                    .any(|(e, n)| e * quarter.0 > 0.0 && n * quarter.1 > 0.0)
            );
        }
    }

    #[test]
    fn with_the_law_off_nothing_is_noticed() {
        let rules = LawRules {
            enabled: 0.0,
            ..LawRules::default()
        };
        let mut attention = Attention::default();
        assert_eq!(attention.commit(Offence::TakeCar, 5.0, &rules), None);
        assert_eq!(attention.standing(&rules), Standing::Unnoticed);
        assert_eq!(attention, Attention::default());
    }
}
