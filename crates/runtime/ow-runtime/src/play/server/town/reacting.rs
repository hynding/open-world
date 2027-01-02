//! What people on the street do the moment something happens near them: a crash, a blast, a
//! building that comes down, hail, a goal, somebody who is helped or robbed.
//!
//! Each of them is as quick as they are, turns to it, does something with their hands, and has
//! it on their mind for a while. One of them says what they think.

use super::{Person, Town, apart, given};
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_agents::{Composure, Event, Gesture, Mood, exclaims};
use ow_destruction::Material;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_session::StandIn;
use ow_sound::{Noise, NoiseKind};

/// How hard steel has to hit something for it to be a crash, in joules: a car at a brisk run.
const CRASH_J: f32 = 14_000.0;
/// What happens again this near and this soon is still the same, in metres and in seconds.
const AS_ONE_M: f64 = 45.0;
const AS_ONE_S: f64 = 9.0;
/// Goals follow each other sooner.
const NEXT_GOAL_S: f64 = 4.0;
/// How far above or below them people notice what happens, in metres.
const LEVEL_WITHIN_M: f64 = 30.0;
/// Hail this hard, from 0 to 1, has people cover their heads, for as long again after each look
/// in seconds, and go this many times as fast.
const HAILS_FROM: f64 = 0.06;
const COVERS_FOR_S: f64 = 1.4;
const HURRIES_TIMES: f64 = 1.45;
/// How long what somebody calls out waits for a player who still reads something else, in
/// seconds.
const WAITS_S: f64 = 5.0;
/// How near a player is who hears what somebody calls out, in metres.
const CALLED_WITHIN_M: f64 = 18.0;

/// What somebody does with their hands for a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Gesturing {
    gesture: Gesture,
    /// How long it is until they do, and how long they do then, in seconds.
    in_s: f64,
    left_s: f64,
    /// Which way they turn for it, as a compass direction in radians, if they stand still.
    faces_rad: Option<f64>,
}

/// Something somebody is about to call out.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Call {
    who: u64,
    line: &'static str,
    kind: NoiseKind,
    /// When they do, in seconds of play.
    at_s: f64,
}

/// What people have turned to, for checks and tools.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ReactionWatch {
    /// How many things have happened that somebody noticed.
    pub happened: u32,
    /// How many times somebody has turned to one.
    pub reacted: u32,
    /// How many times somebody has called something out that a player heard.
    pub called: u32,
    /// How many have their hands up, clap or point now.
    pub gesturing: usize,
}

/// How a gesture looks.
fn drawn(gesture: Gesture) -> StandIn {
    match gesture {
        Gesture::Startle => StandIn::Startled,
        Gesture::Cover => StandIn::Covering,
        Gesture::Cheer => StandIn::Cheering,
        Gesture::Clap => StandIn::Clapping,
        Gesture::Point => StandIn::Pointing,
        Gesture::Gasp => StandIn::Gasping,
        Gesture::Wave => StandIn::Waving,
    }
}

/// What a noise is the sound of, if people turn to it.
fn event_of(noise: &Noise) -> Option<Event> {
    Some(match noise.kind {
        NoiseKind::Blast => Event::Blast,
        NoiseKind::SpanFalls | NoiseKind::Creak => Event::Collapse,
        NoiseKind::TreeLands => Event::TreeFalls,
        NoiseKind::Cheer => Event::Goal,
        NoiseKind::Struck(Material::Steel, other) | NoiseKind::Struck(other, Material::Steel)
            if noise.energy_j >= CRASH_J && other != Material::Fabric =>
        {
            Event::Crash
        }
        _ => return None,
    })
}

impl Person {
    /// Has them wave to a place for a moment, whether they stand or walk on.
    pub(super) fn waves(&mut self) {
        if self.gesture.is_none() && self.composure == Composure::Calm {
            self.gesture = Some(Gesturing {
                gesture: Gesture::Wave,
                in_s: 0.2,
                left_s: 2.2,
                faces_rad: None,
            });
        }
    }

    /// What they do with their hands now, as it looks.
    pub(super) fn gestures(&self) -> Option<StandIn> {
        let now = self.gesture.filter(|now| now.in_s <= 0.0)?;
        let has_hands_free = matches!(
            self.composure,
            Composure::Calm | Composure::Fleeing { .. } | Composure::Returning
        );
        has_hands_free.then(|| drawn(now.gesture))
    }

    /// Whether they have stopped to look at something that has just happened.
    pub(super) fn stands_to_look(&self) -> bool {
        self.composure == Composure::Calm
            && self.crossing.is_none()
            && !self.runs
            && (self.gesture).is_some_and(|now| now.in_s <= 0.0 && now.faces_rad.is_some())
    }

    /// How many times as fast as usual they walk, by how they feel and what comes down on them.
    pub(super) fn pace_now(&self) -> f64 {
        if self
            .gesture
            .is_some_and(|now| now.gesture == Gesture::Cover)
        {
            HURRIES_TIMES
        } else if self.party.is_some() || self.runs {
            1.0
        } else {
            self.mood.pace_times()
        }
    }

    /// Whether they are where nothing falls on them and little is seen of the street.
    fn is_under_roof(&self) -> bool {
        self.is_indoors() || self.visit().is_some_and(|visit| visit.is_inside())
    }

    /// Goes on with what they do with their hands for `dt` seconds. Returns whether they have to
    /// be shown anew.
    fn gesture_passes(&mut self, dt: f64) -> bool {
        let Some(mut now) = self.gesture else {
            return false;
        };
        if now.in_s > 0.0 {
            now.in_s -= dt;
        } else {
            now.left_s -= dt;
        }
        self.gesture = (now.left_s > 0.0).then_some(now);
        let turns = now.faces_rad.filter(|faces_rad| {
            self.stands_to_look() && self.music.is_none() && self.heading_rad != *faces_rad
        });
        if let Some(faces_rad) = turns {
            self.heading_rad = faces_rad;
        }
        turns.is_some()
    }
}

impl Town {
    /// Has everybody near a place turn to what happens there at `seconds` of play, but for
    /// those who have to do with it.
    pub(in crate::play::server) fn turn_to(
        &mut self,
        event: Event,
        at: Geodetic,
        but: &[u64],
        seconds: f64,
    ) {
        let rules = self.living;
        if rules.reacts < 0.5 {
            return;
        }
        let from = at.to_ecef();
        let as_one_s = if event == Event::Goal {
            NEXT_GOAL_S
        } else {
            AS_ONE_S
        };
        self.happened.retain(|(.., until_s)| *until_s > seconds);
        let is_same = |(other, there, _): &(Event, DVec3, f64)| {
            *other == event && there.distance(from) < AS_ONE_M
        };
        if self.happened.iter().any(is_same) {
            return;
        }
        self.happened.push((event, from, seconds + as_one_s));
        let within_m = event.noticed_within_m() * rules.notices_times.max(0.0);
        let speaks_for_s = self.daily.speaks_of_it_s;
        let mut nearest: Option<(f64, u64, &'static str)> = None;
        let mut reacted = 0;
        for person in &mut self.people {
            let (away_m, up_m) = apart(person.place, at);
            if away_m > within_m
                || up_m.abs() > LEVEL_WITHIN_M
                || but.contains(&person.id)
                || person.is_under_roof()
                || person.fall.is_some()
                || !matches!(
                    person.composure,
                    Composure::Calm | Composure::Fleeing { .. }
                )
            {
                continue;
            }
            person.hears_of(event.leaves(), false, speaks_for_s);
            let to = LocalFrame::at(person.place).to_local(from);
            let reaction = event.reaction_of(&person.identity, away_m);
            person.gesture = Some(Gesturing {
                gesture: reaction.gesture,
                in_s: reaction.after_s,
                left_s: reaction.for_s,
                faces_rad: Some(to.x.atan2(-to.z)),
            });
            reacted += 1;
            if nearest.is_none_or(|(least_m, ..)| away_m < least_m) {
                nearest = Some((away_m, person.id, exclaims(&person.identity, event)));
            }
        }
        if let Some((_, who, line)) = nearest {
            self.calls.push(Call {
                who,
                line,
                kind: voice_of(event),
                at_s: seconds + 0.6,
            });
            self.reaction_watch.happened += 1;
            self.reaction_watch.reacted += reacted;
        }
    }

    /// Has those out in the hail cover their heads, and begin to say so. `hail` is how hard it
    /// falls at a place, from 0 to 1.
    pub(super) fn mind_hail(&mut self, hail: impl Fn(DVec3) -> f64, seconds: f64) {
        if self.living.reacts < 0.5 {
            return;
        }
        let speaks_for_s = self.daily.speaks_of_it_s;
        let mut first = Vec::new();
        for person in &mut self.people {
            if person.is_under_roof() || hail(person.place.to_ecef()) < HAILS_FROM {
                continue;
            }
            let reaction = Event::Hail.reaction_of(&person.identity, 0.0);
            let goes_on = (person.gesture).filter(|now| now.gesture == Gesture::Cover);
            if goes_on.is_none() {
                first.push((
                    person.id,
                    exclaims(&person.identity, Event::Hail),
                    reaction.after_s,
                ));
                person.hears_of(Event::Hail.leaves(), false, speaks_for_s);
            }
            person.gesture = Some(Gesturing {
                gesture: Gesture::Cover,
                in_s: goes_on.map_or(reaction.after_s, |now| now.in_s),
                left_s: COVERS_FOR_S,
                faces_rad: None,
            });
        }
        self.reaction_watch.reacted += first.len() as u32;
        // One in a few says what all of them think.
        for (who, line, after_s) in first.into_iter().step_by(4) {
            self.calls.push(Call {
                who,
                line,
                kind: voice_of(Event::Hail),
                at_s: seconds + after_s + 0.5,
            });
        }
    }

    /// Has everybody feel as the day and what they have seen has them feel.
    pub(super) fn feel(&mut self) {
        let (has_moods, today) = (self.living.moods >= 0.5, self.today);
        for person in &mut self.people {
            let news = person.news.map(|news| (news.what, news.is_told));
            person.mood = if has_moods {
                Mood::of(&person.identity, today, news)
            } else {
                Mood::Content
            };
        }
    }
}

/// How what somebody calls out about something sounds.
fn voice_of(event: Event) -> NoiseKind {
    match event {
        Event::Goal | Event::Rescue => NoiseKind::Says,
        Event::Crash | Event::Theft => NoiseKind::Argues,
        Event::Blast | Event::Collapse | Event::TreeFalls | Event::Hail => NoiseKind::Yelp,
    }
}

impl PlayServer {
    /// Has people turn to what makes the noises of this tick.
    pub(in crate::play::server) fn turn_to_noises(&mut self, noises: &[Noise], seconds: f64) {
        for noise in noises {
            if let Some(event) = event_of(noise) {
                let at = Geodetic::from_ecef(noise.at);
                self.town.turn_to(event, at, &[], seconds);
            }
        }
    }

    /// Goes on with what people do and call out about what happened, for `dt` seconds.
    pub(super) fn step_reactions(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let mut gesturing = 0;
        for person in &mut self.town.people {
            if person.gesture_passes(dt) {
                person.show(context.world);
            }
            gesturing += usize::from(person.gestures().is_some());
        }
        self.town.reaction_watch.gesturing = gesturing;
        for call in std::mem::take(&mut self.town.calls) {
            if seconds < call.at_s {
                self.town.calls.push(call);
                continue;
            }
            let person = (self.town.people.iter()).find(|person| person.id == call.who);
            let Some(person) = person.filter(|person| !person.composure.is_down()) else {
                continue;
            };
            let (name, at) = (given(&person.identity).to_owned(), person.place);
            let was_heard =
                self.says_aloud((&name, at), call.line, call.kind, CALLED_WITHIN_M, seconds);
            if was_heard {
                self.town.reaction_watch.called += 1;
            } else if seconds < call.at_s + WAITS_S {
                self.town.calls.push(call);
            }
        }
        context.world.insert_resource(self.town.reaction_watch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_turn_to_crashes_and_not_to_every_knock() {
        let noise = |kind, energy_j| Noise {
            kind,
            at: DVec3::ZERO,
            energy_j,
        };
        let steel = |other| NoiseKind::Struck(Material::Steel, other);
        assert_eq!(
            event_of(&noise(steel(Material::Steel), 60_000.0)),
            Some(Event::Crash)
        );
        assert_eq!(event_of(&noise(steel(Material::Concrete), 400.0)), None);
        assert_eq!(event_of(&noise(steel(Material::Fabric), 60_000.0)), None);
        assert_eq!(event_of(&noise(NoiseKind::Cheer, 0.0)), Some(Event::Goal));
        assert_eq!(event_of(&noise(NoiseKind::Horn, 0.0)), None);
    }
}
