//! Who trades in a shop over the years: a business holds out for some, sells off what it has,
//! leaves the place empty, and another one comes.
//!
//! The tiles say what shops there were when the map was made. What has become of one follows
//! from its number and the day alone ([`Lets::now`]), so every machine finds the same shops on
//! the same day, however much time was skipped. In the week that counting begins with, every
//! shop is as the map has it.

use crate::rebuilding::Rebuilding;
use crate::tile::Place;
use ow_math::SeededRng;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// Days are counted from 1 January 1970. This is Monday, 1 January 2024: the day the shops of
/// the map are counted from.
const FROM_DAY: i64 = 19_723;
/// How much shorter or longer than in the middle a business holds out, and a shop is empty, as
/// a share of that.
const GIVE_OR_TAKE: (f64, f64) = (0.4, 1.6);
/// Mixed into the number of a shop for how long each has it, and for who comes next.
const LEASE_SALT: u64 = 0x6c65_6173_6573;
const NEXT_SALT: u64 = 0x7465_6e61_6e74;

/// How it goes with whoever has a shop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum Stage {
    /// It trades as shops do.
    #[default]
    Trading,
    /// It closes for good before long, and sells off what it has.
    ClosingDown,
    /// Nobody has it, and it is to let.
    Vacant,
    /// Whoever comes next is fitting it out.
    OpeningSoon,
    /// It has only just opened.
    JustOpened,
}

impl Stage {
    /// Every stage, in the order a shop goes through them.
    pub const ALL: [Self; 5] = [
        Self::Trading,
        Self::ClosingDown,
        Self::Vacant,
        Self::OpeningSoon,
        Self::JustOpened,
    ];

    /// Whether there is anything to buy.
    pub fn trades(self) -> bool {
        !matches!(self, Self::Vacant | Self::OpeningSoon)
    }

    fn code(self) -> u8 {
        self as u8
    }

    fn from_code(code: u8) -> Option<Self> {
        Self::ALL.get(usize::from(code)).copied()
    }
}

/// What has become of a shop since the map was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Letting {
    /// How it goes with whoever has it.
    pub stage: Stage,
    /// The kind and the number that the map has for the place, where others trade there now.
    of_map: Option<(u8, u32)>,
}

/// How long everything takes, in days.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Terms {
    /// How long a business has a shop, in the middle.
    pub trades_days: f64,
    /// How long a shop is empty after it, in the middle, the fitting out included.
    pub empty_days: f64,
    /// For how long before its end a business sells everything off.
    pub closing_days: f64,
    /// For how long before it opens the next one is at work inside.
    pub fitting_days: f64,
    /// For how long one is new.
    pub opening_days: f64,
}

/// A shop that stays with whoever has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Held {
    /// The number the map has for the place.
    pub seed: u32,
    /// How many businesses have been there before the one that stays.
    pub turn: i64,
}

/// Who has the shops on a day, and which houses have been rebuilt.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lets {
    /// The day, counted from 1 January 1970.
    pub day: i64,
    /// How long everything takes.
    pub terms: Terms,
    /// What kinds of shop may follow one of each kind, by the number of the kind before; one
    /// that is named twice follows twice as often. A kind that has none stays for good.
    pub follow: Vec<Vec<u8>>,
    /// The shops that stay with whoever has them.
    pub held: Vec<Held>,
    /// Has every shop that changes hands be at this stage, for trying it out.
    pub everywhere: Option<Stage>,
    /// How houses are rebuilt; `None` where they all stay as the map has them.
    pub houses: Option<Rebuilding>,
}

/// One turn of something that goes and is followed by another, such as a business in a shop: how
/// many were before it, on what day of its time it is, and how long it stays and how long there
/// is then none, in days.
pub(crate) struct Spell {
    pub(crate) turn: i64,
    pub(crate) since: i64,
    pub(crate) trades: i64,
    pub(crate) empty: i64,
}

impl Lets {
    /// The turn that a day is in of whatever has a number. `long` is how long one stays and how
    /// long there is then none, each in the middle and at least, and `unsettled` how long one
    /// is new and how long before its end it is about to go, all in days.
    pub(crate) fn spell_of(
        number: u64,
        day: i64,
        long: [(f64, f64); 2],
        unsettled: (f64, f64),
    ) -> Spell {
        let mut rng = SeededRng::new(number);
        let [trades, empty] = long.map(|(days, least)| {
            let share = rng.range(GIVE_OR_TAKE.0, GIVE_OR_TAKE.1);
            (days * share).round().max(least).max(1.0) as i64
        });
        // When the count begins, nobody is about to go or has just come.
        let settled = trades - (unsettled.0 + unsettled.1).ceil() as i64;
        let from = unsettled.0.ceil() as i64 + rng.index(settled.max(1) as usize) as i64;
        let days = from + day - FROM_DAY;
        Spell {
            turn: days.div_euclid(trades + empty),
            since: days.rem_euclid(trades + empty),
            trades,
            empty,
        }
    }

    fn spell(&self, seed: u32) -> Spell {
        let terms = &self.terms;
        let (new, ends) = (terms.opening_days, terms.closing_days);
        Self::spell_of(
            u64::from(seed) ^ LEASE_SALT,
            self.day,
            [
                (terms.trades_days, ends + new),
                (terms.empty_days, terms.fitting_days),
            ],
            (new, ends),
        )
    }

    /// The kind and the number of the business that comes after so many others.
    fn tenant(&self, (kind, seed): (u8, u32), turn: i64) -> (u8, u32) {
        if turn == 0 {
            return (kind, seed);
        }
        let mut rng = SeededRng::new(u64::from(seed) ^ NEXT_SALT).fork(turn as u64);
        let next = (self.follow.get(usize::from(kind)))
            .and_then(|kinds| kinds.get(rng.index(kinds.len().max(1))))
            .copied();
        (next.unwrap_or(kind), rng.next_u64() as u32)
    }

    /// Whether shops of a kind change hands.
    pub fn changes(&self, kind: u8) -> bool {
        let follow = self.follow.get(usize::from(kind));
        follow.is_some_and(|kinds| !kinds.is_empty())
    }

    /// Which business it is, counted from the one the map has, that `is_it` knows by its kind
    /// and its number, among those that have been in a shop of the map until now and the next.
    pub fn turn_of(&self, of_map: (u8, u32), is_it: &dyn Fn((u8, u32)) -> bool) -> Option<i64> {
        if !self.changes(of_map.0) {
            return None;
        }
        let now = self.spell(of_map.1).turn;
        let mut turns = (now.min(0)..=now.max(0) + 1).rev();
        turns.find(|turn| is_it(self.tenant(of_map, *turn)))
    }

    /// The kind and the number of whoever has a shop that the map gives these, and how it goes
    /// with them. In an empty one that is whoever had it last.
    pub fn now(&self, of_map: (u8, u32)) -> ((u8, u32), Stage) {
        if !self.changes(of_map.0) {
            return (of_map, Stage::Trading);
        }
        if let Some(held) = self.held.iter().find(|held| held.seed == of_map.1) {
            return (self.tenant(of_map, held.turn), Stage::Trading);
        }
        let spell = self.spell(of_map.1);
        let (since, left) = (spell.since, spell.trades - spell.since);
        let terms = &self.terms;
        let is_new = spell.turn != 0 && (since as f64) < terms.opening_days;
        let stage = self.everywhere.unwrap_or(if left > 0 {
            if is_new {
                Stage::JustOpened
            } else if left as f64 <= terms.closing_days {
                Stage::ClosingDown
            } else {
                Stage::Trading
            }
        } else if (left + spell.empty) as f64 <= terms.fitting_days {
            Stage::OpeningSoon
        } else {
            Stage::Vacant
        });
        let turn = spell.turn + i64::from(stage == Stage::OpeningSoon);
        (self.tenant(of_map, turn), stage)
    }

    /// Writes it down.
    pub fn write(&self, w: &mut ByteWriter) {
        w.signed_varint(self.day);
        let Terms {
            trades_days,
            empty_days,
            closing_days,
            fitting_days,
            opening_days,
        } = self.terms;
        for days in [
            trades_days,
            empty_days,
            closing_days,
            fitting_days,
            opening_days,
        ] {
            w.f64(days);
        }
        w.varint(self.follow.len() as u64);
        for kinds in &self.follow {
            w.varint(kinds.len() as u64);
            for kind in kinds {
                w.u8(*kind);
            }
        }
        w.varint(self.held.len() as u64);
        for held in &self.held {
            w.u32(held.seed);
            w.signed_varint(held.turn);
        }
        w.u8(self.everywhere.map_or(u8::MAX, Stage::code));
        w.bool(self.houses.is_some());
        if let Some(houses) = &self.houses {
            houses.write(w);
        }
    }

    /// Reads what [`Lets::write`] wrote.
    pub fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let day = r.signed_varint()?;
        let mut days = || -> Result<f64, WireError> {
            let days = r.f64()?;
            Ok(if days.is_finite() {
                days.clamp(0.0, MOST_DAYS)
            } else {
                0.0
            })
        };
        let terms = Terms {
            trades_days: days()?,
            empty_days: days()?,
            closing_days: days()?,
            fitting_days: days()?,
            opening_days: days()?,
        };
        let mut follow = Vec::new();
        for _ in 0..r.count(1)? {
            let kinds = (0..r.count(1)?).map(|_| r.u8());
            follow.push(kinds.collect::<Result<_, _>>()?);
        }
        let mut held = Vec::new();
        for _ in 0..r.count(5)? {
            held.push(Held {
                seed: r.u32()?,
                turn: r.signed_varint()?,
            });
        }
        let everywhere = match r.u8()? {
            u8::MAX => None,
            code => Some(Stage::from_code(code).ok_or(WireError::UnknownTag(code))?),
        };
        let has_houses = r.bool()?;
        let houses = has_houses.then(|| Rebuilding::read(r, MOST_DAYS));
        Ok(Self {
            // No day that a clock can show is farther off.
            day: day.clamp(-MOST_DAYS as i64, MOST_DAYS as i64),
            terms,
            follow,
            held,
            everywhere,
            houses: houses.transpose()?,
        })
    }
}

/// The most days that anything here takes or is counted from 1970: some ten thousand years.
const MOST_DAYS: f64 = 3_700_000.0;

impl Place {
    /// The kind and the number that the map has for it.
    pub fn of_map(&self) -> (u8, u32) {
        self.letting.of_map.unwrap_or((self.kind, self.seed))
    }

    /// The kind, the number and the stage it has by `lets`, or as the map has it.
    fn let_as(&self, lets: Option<&Lets>) -> ((u8, u32), Stage) {
        let of_map = self.of_map();
        let is_shop = self.is_shop();
        lets.filter(|_| is_shop)
            .map_or((of_map, Stage::Trading), |lets| lets.now(of_map))
    }

    /// Whether it would be another shop, or at another stage, by `lets`.
    pub(crate) fn is_let_otherwise(&self, lets: Option<&Lets>) -> bool {
        self.let_as(lets) != ((self.kind, self.seed), self.letting.stage)
    }

    /// Has it be whatever it is by `lets`.
    pub(crate) fn let_by(&mut self, lets: &Lets) {
        let of_map = self.of_map();
        let (now, stage) = self.let_as(Some(lets));
        (self.kind, self.seed) = now;
        self.letting = Letting {
            stage,
            of_map: (now != of_map).then_some(of_map),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn lets(day: i64) -> Lets {
        Lets {
            day: FROM_DAY + day,
            terms: Terms {
                trades_days: 2_000.0,
                empty_days: 100.0,
                closing_days: 21.0,
                fitting_days: 14.0,
                opening_days: 10.0,
            },
            // Kind 2 stays for good.
            follow: vec![vec![0, 0, 1], vec![0, 1], vec![]],
            ..Lets::default()
        }
    }

    #[test]
    fn at_first_every_shop_is_as_the_map_has_it() {
        for seed in 0..2_000 {
            assert_eq!(lets(0).now((1, seed)), ((1, seed), Stage::Trading));
            assert_eq!(lets(9_000).now((2, seed)), ((2, seed), Stage::Trading));
        }
    }

    #[test]
    fn each_goes_through_the_stages_in_turn_and_somebody_else_comes() {
        let long = |of: Stage| match of {
            Stage::Trading => (700, 3_300),
            Stage::ClosingDown => (21, 21),
            Stage::Vacant => (26, 146),
            Stage::OpeningSoon => (14, 14),
            Stage::JustOpened => (10, 10),
        };
        for seed in 0..12 {
            let mut runs: Vec<((u8, u32), Stage, i64)> = Vec::new();
            for day in 0..12_000 {
                let (who, stage) = lets(day).now((0, seed));
                match runs.last_mut() {
                    Some((had, was, days)) if (*had, *was) == (who, stage) => *days += 1,
                    _ => runs.push((who, stage, 1)),
                }
            }
            assert!(runs.len() > 12, "{runs:?}");
            for pair in runs.windows(2) {
                let ((before, was, _), (after, is, _)) = (pair[0], pair[1]);
                assert_eq!((was as usize + 1) % 5, is as usize, "{runs:?}");
                assert_eq!(before == after, is != Stage::OpeningSoon, "{runs:?}");
            }
            for (_, stage, days) in &runs[1..runs.len() - 1] {
                let (least, most) = long(*stage);
                assert!((least..=most).contains(days), "{stage:?} for {days}");
            }
            let all: BTreeSet<u32> = runs.iter().map(|((_, seed), ..)| *seed).collect();
            assert!(all.len() > 2);
        }
    }

    #[test]
    fn a_few_are_empty_at_any_time_and_neighbours_do_not_go_together() {
        let count = |day: i64, stage: Stage| {
            let here = (0..4_000).filter(|seed| lets(day).now((0, *seed)).1 == stage);
            here.count()
        };
        // Some 5% stand empty once it has gone on for a while.
        let empty = count(3_000, Stage::Vacant) + count(3_000, Stage::OpeningSoon);
        assert!((120..=280).contains(&empty), "{empty}");
        let changes = (0..4_000)
            .filter(|seed| lets(3_000).now((0, *seed)) != lets(3_001).now((0, *seed)))
            .count();
        assert!((1..40).contains(&changes), "{changes} in a day");
    }

    #[test]
    fn a_shop_that_is_held_stays_and_is_found_by_who_has_it() {
        let day = 5_000;
        let (who, _) = lets(day).now((0, 7));
        let turn = lets(day).turn_of((0, 7), &|it| it == who).unwrap();
        assert!(turn > 0);
        for later in [day, day + 1_000, day + 9_000] {
            let mut held = lets(later);
            held.held.push(Held { seed: 7, turn });
            assert_eq!(held.now((0, 7)), (who, Stage::Trading));
            assert_eq!(held.turn_of((0, 7), &|it| it == who), Some(turn));
        }
        assert_eq!(lets(day).turn_of((0, 7), &|_| false), None);
        assert_eq!(lets(0).turn_of((0, 7), &|it| it == (0, 7)), Some(0));
    }

    #[test]
    fn what_is_written_comes_back() {
        let mut all = lets(77);
        all.held = vec![Held { seed: 3, turn: -2 }, Held { seed: 9, turn: 4 }];
        all.houses = Some(Rebuilding {
            stands_days: 20_000.0,
            takes_days: 300.0,
            kept: vec![(u64::MAX - 5, 2)],
            everywhere: Some(crate::HouseStage::Framed),
        });
        for everywhere in [None, Some(Stage::Vacant)] {
            all.everywhere = everywhere;
            let mut w = ByteWriter::new();
            all.write(&mut w);
            let bytes = w.into_bytes();
            assert_eq!(Lets::read(&mut ByteReader::new(&bytes)), Ok(all.clone()));
            for end in 0..bytes.len() {
                assert!(Lets::read(&mut ByteReader::new(&bytes[..end])).is_err());
            }
        }
        all.everywhere = Some(Stage::ClosingDown);
        assert_eq!(all.now((0, 5)).1, Stage::ClosingDown);
        assert_eq!(all.now((2, 5)).1, Stage::Trading);
    }
}
