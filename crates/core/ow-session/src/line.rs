//! How much a client's connection can take.
//!
//! No transport tells the server that a client's line is full: what does not
//! fit waits somewhere on the way, and everything after it is late. So the
//! client says what it has heard, in a [`LineReport`] a few times a second, and
//! the server keeps a [`LinePace`] for each client. When what it sends comes
//! later and later, or not at all, it sends less, and when the line is clear
//! again it tries a little more. This is the same over any transport.

use crate::lobby::{begin, open};
use crate::{Checks, ViewRules};
use ow_wire::WireError;
use std::collections::VecDeque;

/// The four bytes a [`LineReport`] begins with.
pub const LINE_REPORT_MAGIC: [u8; 4] = *b"OWLR";
/// How often a client sends a [`LineReport`], in seconds.
pub const REPORTS_EVERY_S: f64 = 0.2;

/// What a client is sent after its line was cut, as a share of what it was sent
/// before.
const GOES_ON_AT: f64 = 0.5;
/// How much later than at its best an answer may come before the line counts
/// as full, and how little later counts as clear, in seconds.
const FULL_S: f64 = 0.14;
const CLEAR_S: f64 = 0.07;
/// The share of updates lost above which the line counts as full: a wireless
/// line loses some for no such reason.
const FULL_LOSS: f64 = 0.15;
/// What is kept of the pace when the line only loses much.
const LOSS_KEEPS: f64 = 0.85;
/// How much of what the line carries is left free so that what waits on it can
/// go: at least, for each second that things wait, and at most.
const LEFT_FREE: (f64, f64, f64) = (0.1, 0.8, 0.6);
/// What is kept of the pace each time that no report has come.
const CUT_KEEPS: f64 = 0.7;
/// The least the pace falls to for losses alone, as a share of the most.
const LOSS_LEAST: f64 = 0.25;
/// How much the pace grows with each report while the line is clear: up to
/// where it was last full, and from there on.
const GROWS: f64 = 1.1;
/// The same for a client who has just come and whose line has not been full yet. It
/// begins with the least, so that what they are told on joining comes first.
const GROWS_AT_FIRST: f64 = 1.25;
const FEELS_ITS_WAY: f64 = 1.015;
/// The least time between two cuts for losses or for silence, in seconds: the
/// effect of one is waited for.
const BETWEEN_CUTS_S: f64 = 0.5;
/// How long the best answer is remembered, in seconds.
const BEST_KEPT_S: f64 = 15.0;
/// How many reports in a row must all be late before the line counts as full.
const LATE_IN_A_ROW: usize = 3;
/// How long without a report the line counts as cut, in seconds.
const CUT_AFTER_S: f64 = 1.0;
/// Below this share of the most, updates are sent half as often: each has its
/// own cost, whatever is in it.
const SELDOM_BELOW: f64 = 0.2;
/// How many reports the loss is measured over, and what the line carries.
const LOSS_OVER: usize = 10;
const CARRIED_OVER: usize = 5;
/// How long after the last loss a line still counts as one that loses, in
/// seconds.
const LOSS_REMEMBERED_S: f64 = 30.0;

/// What a client has heard from the server, for the server to judge the line by.
/// It is sent unreliably: the next one says more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LineReport {
    /// The newest tick heard of.
    pub newest_tick: u64,
    /// How long ago that was heard, in milliseconds.
    pub since_ms: u32,
    /// How many updates have arrived since the client joined.
    pub updates: u64,
    /// Whether the client held what the server said it should, the last times it was asked.
    pub checks: Checks,
}

impl LineReport {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(LINE_REPORT_MAGIC);
        w.varint(self.newest_tick);
        w.varint(u64::from(self.since_ms));
        w.varint(self.updates);
        self.checks.write(self.newest_tick, &mut w);
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = open(bytes, LINE_REPORT_MAGIC)?;
        let newest_tick = r.varint()?;
        Ok(Self {
            newest_tick,
            since_ms: u32::try_from(r.varint()?).unwrap_or(u32::MAX),
            updates: r.varint()?,
            checks: Checks::read(newest_tick, &mut r)?,
        })
    }
}

/// What one report says of what was sent until the tick it names.
#[derive(Debug, Clone, Copy)]
struct Count {
    /// How many updates had been sent, and how many had come.
    sent: u64,
    came: u64,
    /// How many bytes had been sent.
    bytes: u64,
    /// When the last of them came, by the server's clock and as much later as an
    /// answer takes, in seconds.
    at_s: f64,
    /// The time there and back, in seconds.
    round_s: f64,
}

/// How much and how often one client is sent, going by its reports.
#[derive(Debug, Clone, Default)]
pub struct LinePace {
    /// What the client may be sent, in bytes a second. `None` until they answer.
    bytes_s: Option<f64>,
    /// What the line carried when it was last full, in bytes a second.
    full_at: Option<f64>,
    /// The ticks at which updates were sent, with how many and how many bytes
    /// had been sent by then, oldest first.
    sent: VecDeque<(u64, u64, u64)>,
    updates: u64,
    bytes: u64,
    /// The least time there and back in this stretch and the one before, in
    /// seconds.
    best_s: [Option<f64>; 2],
    best_since_s: f64,
    /// The last times there and back, in seconds.
    rounds_s: VecDeque<f64>,
    counts: VecDeque<Count>,
    newest: LineReport,
    heard_s: Option<f64>,
    cut_s: f64,
    /// The pace there was before the reports stayed away, in bytes a second.
    before: Option<f64>,
    /// Whether the line has ever seemed full.
    was_full: bool,
    /// When updates were last lost, in seconds.
    lost_s: Option<f64>,
}

impl LinePace {
    /// Takes note of what was sent at a tick: how many updates, of how many
    /// bytes together.
    pub fn sent(&mut self, tick: u64, updates: usize, bytes: usize) {
        self.updates += updates as u64;
        self.bytes += bytes as u64;
        self.sent.push_back((tick, self.updates, self.bytes));
        if self.sent.len() > 512 {
            self.sent.pop_front();
        }
    }

    /// Takes in a report that arrived at `tick`.
    pub fn heard(&mut self, report: &LineReport, tick: u64, tick_hz: f64, rules: &ViewRules) {
        // One that was overtaken, or that names a tick yet to come.
        if report.newest_tick < self.newest.newest_tick
            || report.newest_tick > tick
            || report.updates < self.newest.updates
        {
            return;
        }
        let now_s = tick as f64 / tick_hz;
        self.newest = *report;
        self.heard_s = Some(now_s);
        let (most, least) = (rules.budget_bytes_s, rules.least_bytes_s);
        let round_s = ((tick - report.newest_tick) as f64 / tick_hz
            - f64::from(report.since_ms) / 1000.0)
            .max(0.0);
        if now_s - self.best_since_s >= BEST_KEPT_S {
            self.best_s = [None, self.best_s[0]];
            self.best_since_s = now_s;
        }
        self.best_s[0] = Some(self.best_s[0].map_or(round_s, |best| best.min(round_s)));
        self.rounds_s.push_back(round_s);
        if self.rounds_s.len() > LATE_IN_A_ROW {
            self.rounds_s.pop_front();
        }
        while self.sent.len() > 1 && self.sent[1].0 <= report.newest_tick {
            self.sent.pop_front();
        }
        if let Some((_, updates, bytes)) = self
            .sent
            .front()
            .filter(|(sent, _, _)| *sent <= report.newest_tick)
        {
            self.counts.push_back(Count {
                sent: *updates,
                came: report.updates,
                bytes: *bytes,
                at_s: now_s - f64::from(report.since_ms) / 1000.0,
                round_s,
            });
            if self.counts.len() > LOSS_OVER {
                self.counts.pop_front();
            }
        }

        if let Some(before) = self.before.take() {
            // It was not full, only gone.
            let now = self.bytes_per_second(rules);
            self.bytes_s = Some(now.max(before * GOES_ON_AT));
        }
        let bytes_s = self.bytes_per_second(rules);
        let late_s = self.waits_s();
        if self.loss() > 0.0 {
            self.lost_s = Some(now_s);
        }
        if late_s > CLEAR_S || self.loss() > FULL_LOSS {
            self.was_full = true;
        }
        if late_s > FULL_S {
            // While things wait, what arrives is what the line can carry.
            let carries = self.carried_bytes_s().or(self.full_at).unwrap_or(bytes_s);
            let free = (late_s * LEFT_FREE.1).clamp(LEFT_FREE.0, LEFT_FREE.2);
            self.full_at = Some(carries);
            self.bytes_s = Some((carries * (1.0 - free)).max(least));
        } else if self.loss() > FULL_LOSS && bytes_s >= most * LOSS_LEAST {
            if now_s - self.cut_s >= BETWEEN_CUTS_S.max(round_s) {
                self.cut_s = now_s;
                let least = least.max(most * LOSS_LEAST);
                self.bytes_s = Some((bytes_s * LOSS_KEEPS).max(least));
            }
        } else if late_s < CLEAR_S {
            let near = self.full_at.is_some_and(|full| bytes_s >= full * 0.85);
            let more = bytes_s
                * match self.full_at {
                    _ if near => FEELS_ITS_WAY,
                    None if !self.was_full => GROWS_AT_FIRST,
                    _ => GROWS,
                };
            if self.full_at.is_some_and(|full| more > full * 1.3) {
                // The line has more room than it had.
                self.full_at = None;
            }
            self.bytes_s = Some(more.min(most));
        }
    }

    /// Slows down while no report comes, at the end of a tick: whatever is sent
    /// into a line that is cut waits there, and holds up what comes after.
    pub fn wait(&mut self, tick: u64, tick_hz: f64, rules: &ViewRules) {
        let now_s = tick as f64 / tick_hz;
        // Whoever has not answered at all yet may be waiting behind it, too.
        let first_s = self.sent.front().map(|(tick, _, _)| *tick as f64 / tick_hz);
        let Some(heard_s) = self.heard_s.or(first_s) else {
            return;
        };
        if now_s - heard_s > CUT_AFTER_S && now_s - self.cut_s >= BETWEEN_CUTS_S {
            self.cut_s = now_s;
            let now = self.bytes_per_second(rules);
            self.before.get_or_insert(now);
            self.bytes_s = Some((now * CUT_KEEPS).max(rules.least_bytes_s));
        }
    }

    /// What the line has carried of late, in bytes a second. `None` if it had
    /// room for more in that time, for then it says little.
    fn carried_bytes_s(&self) -> Option<f64> {
        let last = self.counts.back()?;
        let first = self.counts.iter().rev().nth(CARRIED_OVER)?;
        let seconds = last.at_s - first.at_s;
        let best_s = self.best_round_trip_s()?;
        let was_full = first.round_s.min(last.round_s) - best_s > CLEAR_S;
        (seconds > 0.1 && was_full).then(|| (last.bytes - first.bytes) as f64 / seconds)
    }

    /// The time there and back at its best, in seconds, or `None` before the
    /// first report.
    pub fn best_round_trip_s(&self) -> Option<f64> {
        match self.best_s {
            [Some(now), Some(before)] => Some(now.min(before)),
            [now, before] => now.or(before),
        }
    }

    /// How long what is sent waits on the way, over what the way takes at its
    /// best, in seconds.
    pub fn waits_s(&self) -> f64 {
        if self.rounds_s.len() < LATE_IN_A_ROW {
            return 0.0;
        }
        let least = self.rounds_s.iter().copied().fold(f64::INFINITY, f64::min);
        self.best_round_trip_s()
            .map_or(0.0, |best_s| (least - best_s).max(0.0))
    }

    /// The share of updates lost of late, 0 to 1.
    pub fn loss(&self) -> f64 {
        let (Some(first), Some(last)) = (self.counts.front(), self.counts.back()) else {
            return 0.0;
        };
        let (sent, came) = (last.sent - first.sent, last.came - first.came);
        if sent < 10 {
            0.0
        } else {
            (1.0 - came as f64 / sent as f64).clamp(0.0, 1.0)
        }
    }

    /// Whether it is worth saying things twice to this client, at a moment in
    /// seconds: something was lost not long ago, and there is room.
    pub fn is_worth_repeating(&self, now_s: f64, rules: &ViewRules) -> bool {
        self.lost_s
            .is_some_and(|lost_s| now_s - lost_s < LOSS_REMEMBERED_S)
            && self.bytes_per_second(rules) > rules.budget_bytes_s * SELDOM_BELOW
            && self.waits_s() < FULL_S
    }

    /// What the client may be sent now, in bytes a second.
    pub fn bytes_per_second(&self, rules: &ViewRules) -> f64 {
        self.bytes_s
            .unwrap_or(rules.least_bytes_s)
            .min(rules.budget_bytes_s)
            .max(rules.least_bytes_s.min(rules.budget_bytes_s))
    }

    /// The rules for sending to this client now: those of the server, with as
    /// much as its line takes, and half as often where that is little.
    pub fn rules(&self, rules: &ViewRules) -> ViewRules {
        let bytes_s = self.bytes_per_second(rules);
        ViewRules {
            budget_bytes_s: bytes_s,
            send_hz: if bytes_s < rules.budget_bytes_s * SELDOM_BELOW {
                rules.send_hz * 0.5
            } else {
                rules.send_hz
            },
            ..*rules
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HZ: f64 = 60.0;

    /// A line that carries so much, in bytes a second, delays by 50 ms each way
    /// and lets any amount wait. Runs for some seconds with a server that always
    /// has more to say, and gives what waits at the end, in seconds, and what
    /// was carried in the last half, in bytes a second.
    fn over(
        pace: &mut LinePace,
        carries_s: impl Fn(f64) -> f64,
        lost: u64,
        for_s: f64,
    ) -> (f64, f64) {
        let rules = ViewRules::default();
        let mut under_way: VecDeque<(f64, u64)> = VecDeque::new();
        let mut reports: VecDeque<(f64, LineReport)> = VecDeque::new();
        let (mut free_s, mut allowance, mut came, mut number) = (0.0_f64, 0.0, 0, 0);
        let (mut newest, mut newest_s, mut carried) = (0, 0.0, 0.0);
        for tick in 1..=(for_s * HZ) as u64 {
            let now_s = tick as f64 / HZ;
            while reports.front().is_some_and(|(at_s, _)| *at_s <= now_s) {
                if let Some((_, report)) = reports.pop_front() {
                    pace.heard(&report, tick, HZ, &rules);
                }
            }
            pace.wait(tick, HZ, &rules);
            let own = pace.rules(&rules);
            if tick % own.send_every_ticks(HZ) == 0 {
                allowance = own.budget_bytes_s * own.send_every_ticks(HZ) as f64 / HZ;
                free_s = free_s.max(now_s) + allowance / carries_s(now_s);
                number += 1;
                pace.sent(tick, 1, allowance as usize);
                if lost == 0 || number % lost != 0 {
                    under_way.push_back((free_s + 0.05, tick));
                }
                if now_s > for_s * 0.5 {
                    carried += allowance;
                }
            }
            while under_way.front().is_some_and(|(at_s, _)| *at_s <= now_s) {
                if let Some((_, tick)) = under_way.pop_front() {
                    (newest, newest_s, came) = (tick, now_s, came + 1);
                }
            }
            if tick % 12 == 0 && newest > 0 {
                let report = LineReport {
                    newest_tick: newest,
                    since_ms: ((now_s - newest_s) * 1000.0) as u32,
                    updates: came,
                    checks: Checks::default(),
                };
                reports.push_back((now_s + 0.05, report));
            }
        }
        let _ = allowance;
        ((free_s - for_s).max(0.0), carried / (for_s * 0.5))
    }

    #[test]
    fn a_report_survives_the_wire() {
        let report = LineReport {
            newest_tick: 70_000,
            since_ms: 41,
            updates: 900,
            checks: Checks::default(),
        };
        let bytes = report.encode();
        assert!(bytes.len() < 16);
        assert_eq!(LineReport::decode(&bytes), Ok(report));
        for cut in 0..bytes.len() {
            assert!(LineReport::decode(&bytes[..cut]).is_err());
        }
    }

    #[test]
    fn a_good_line_is_given_all_there_is() {
        let mut pace = LinePace::default();
        let (waits_s, carried) = over(&mut pace, |_| 1e6, 0, 20.0);
        assert!(waits_s < 0.05 && carried > 60_000.0, "{waits_s} {carried}");
        assert!(pace.loss() < 0.01 && pace.best_round_trip_s().is_some());
    }

    #[test]
    fn a_slow_line_is_used_and_not_filled_up() {
        for carries in [10_000.0, 30_000.0] {
            let mut pace = LinePace::default();
            let (waits_s, carried) = over(&mut pace, |_| carries, 0, 40.0);
            assert!(waits_s < 0.35, "{waits_s} s wait");
            assert!(carried > carries * 0.65, "{carried} of {carries}");
        }
    }

    #[test]
    fn a_line_that_gets_better_is_used_again_and_one_that_gets_worse_is_eased() {
        let mut pace = LinePace::default();
        let (_, _) = over(
            &mut pace,
            |s| if s < 15.0 { 12_000.0 } else { 1e6 },
            0,
            45.0,
        );
        assert!(pace.bytes_per_second(&ViewRules::default()) > 50_000.0);
        let mut pace = LinePace::default();
        let (waits_s, _) = over(
            &mut pace,
            |s| if s < 15.0 { 1e6 } else { 12_000.0 },
            0,
            45.0,
        );
        assert!(waits_s < 0.35, "{waits_s} s wait");
    }

    #[test]
    fn some_losses_are_borne_and_many_are_taken_for_a_sign() {
        let mut pace = LinePace::default();
        let (_, carried) = over(&mut pace, |_| 1e6, 12, 20.0);
        assert!(carried > 60_000.0, "{carried}");
        assert!((0.04..0.14).contains(&pace.loss()), "{}", pace.loss());
        let mut pace = LinePace::default();
        let (_, carried) = over(&mut pace, |_| 1e6, 3, 20.0);
        assert!((14_000.0..30_000.0).contains(&carried), "{carried}");
    }

    #[test]
    fn nothing_is_piled_up_on_a_line_that_is_cut_and_the_pace_comes_back() {
        let rules = ViewRules::default();
        let mut pace = LinePace::default();
        let _ = over(&mut pace, |_| 1e6, 0, 10.0);
        for tick in 600..600 + 600 {
            pace.wait(tick, HZ, &rules);
        }
        assert!(pace.bytes_per_second(&rules) <= rules.least_bytes_s * 1.01);
        for step in 1..20 {
            let tick = 1_200 + step * 12;
            let report = LineReport {
                newest_tick: tick - 6,
                since_ms: 0,
                updates: 300 + step,
                checks: Checks::default(),
            };
            pace.heard(&report, tick, HZ, &rules);
        }
        assert!(pace.bytes_per_second(&rules) > 50_000.0);
    }
}
