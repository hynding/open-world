//! Players who bring somebody to safety themselves: on foot, swimming, in a boat, or in a
//! helicopter with a line.

use super::super::craft::Craft;
use super::super::noise::winches_sound;
use super::super::town::apart;
use super::super::{PlayServer, Player};
use super::crew::{HELD_UP_M, HOOK_DOWN_M, Line, raised};
use super::spots::aside;
use super::{ABOARD_AT_M, Call, Plight, Stage, Stranded, Who};
use crate::ServerContext;
use crate::seats::{aboard, seat};
use ow_character::Mode;
use ow_entity::World;
use ow_geo::Geodetic;
use ow_math::{Transform, hypot};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_sound::NoiseKind;

/// How far above or below somebody a player on foot takes hold of them, in metres.
const REACHES_UP_M: f64 = 3.0;
/// From how high over somebody at least and at most a helicopter lets a line down to them,
/// in metres, and how fast it and a boat may go then, in metres per second.
pub(super) const LINE_M: (f64, f64) = (3.0, 45.0);
pub(super) const SLOW_M_S: f64 = 5.0;
/// How far behind a player on foot or swimming somebody comes along, in metres, how fast
/// at most, in metres per second, and how far they may be left behind.
const COMES_BEHIND_M: f64 = 1.1;
const COMES_M_S: f64 = 4.5;
const LOST_BEYOND_M: f64 = 14.0;
/// How gentle ground is that somebody can walk away over, in radians, and how far from
/// where they were stuck, in metres.
const GENTLE_RAD: f64 = 0.3;
const AWAY_M: f64 = 14.0;
/// In how much water somebody can stand, in metres.
const STANDS_IN_M: f64 = 1.0;
/// How deep the water is that a boat lets them out in at most, in metres.
const LET_OUT_IN_M: f64 = 1.7;

/// How a player has somebody.
pub(super) struct Hold {
    pub(super) peer: PeerId,
    /// The line they come up on to a helicopter.
    line: Option<Line>,
    /// Whether they are aboard what the player steers.
    is_aboard: bool,
}

/// What a player can take somebody aboard with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum With {
    /// Their hands.
    Hands,
    Boat,
    Helicopter,
}

impl Stranded {
    /// Has whoever has hold of them let go.
    pub(super) fn lets_go(&mut self, world: &mut World) {
        if let Some(line) = self.held.take().and_then(|hold| hold.line) {
            line.take_in(world);
        }
    }
}

impl PlayServer {
    /// What a player could take somebody at a place aboard with, if they are near enough.
    fn can_take(&self, player: &Player, at: Geodetic, is_sea: bool) -> Option<With> {
        let rules = &self.far.rules;
        let (over_m, up_m) = apart(at, player.place);
        let is_well = player.hurt.is_none() && player.world_known && !player.composure.is_down();
        if !is_well {
            return None;
        }
        let Some(unit) = player.riding.and_then(|index| self.crafts.get(index)) else {
            let is_free = player.driving.is_none()
                && player.air.is_none()
                && !player.is_carried()
                && player.holds.is_none()
                && player.lifts.is_none()
                && player.character.mode != Mode::Falling;
            let is_near = over_m <= rules.reach_m && up_m.abs() <= REACHES_UP_M;
            return (is_free && is_near).then_some(With::Hands);
        };
        let velocity = unit.craft.velocity();
        let is_slow = hypot(velocity.x, velocity.z) < SLOW_M_S;
        if over_m > rules.craft_reach_m || !is_slow {
            return None;
        }
        match unit.craft {
            Craft::Helicopter {
                on_ground: false,
                wrecked: false,
                ..
            } => (LINE_M.0..=LINE_M.1)
                .contains(&up_m)
                .then_some(With::Helicopter),
            Craft::Boat(_) | Craft::JetSki(_) if is_sea => Some(With::Boat),
            _ => None,
        }
    }

    /// Whoever is stuck beside a player who can take hold of them, by the place of the call.
    fn stranded_in_reach(&self, player: &Player) -> Option<(usize, With)> {
        self.far.calls.iter().enumerate().find_map(|(index, call)| {
            let Who::Stranded(someone) = &call.who else {
                return None;
            };
            let is_free =
                someone.held.is_none() && matches!(call.stage, Stage::Rung | Stage::Coming);
            is_free
                .then(|| self.can_take(player, someone.place, call.is_sea))
                .flatten()
                // From a roof only a helicopter takes them, and nobody from a window.
                .filter(|with| match someone.plight {
                    Plight::OnARoof if call.high.is_some() => *with == With::Helicopter,
                    Plight::AtAWindow => false,
                    _ => true,
                })
                .map(|with| (index, with))
        })
    }

    /// The hold a player has of somebody.
    fn hold_of(&self, peer: PeerId) -> Option<(&Call, &Hold)> {
        self.far.calls.iter().find_map(|call| match &call.who {
            Who::Stranded(Stranded {
                held: Some(hold), ..
            }) if hold.peer == peer => Some((call, hold)),
            _ => None,
        })
    }

    /// What a player who has somebody with them, or could, is told.
    pub(super) fn stranded_prompt(&self, peer: PeerId, player: &Player) -> Option<String> {
        let rides = player.riding.is_some();
        let craft = player.riding.and_then(|index| self.crafts.get(index));
        let flies = craft.is_some_and(|unit| matches!(unit.craft, Craft::Helicopter { .. }));
        if let Some((call, hold)) = self.hold_of(peer) {
            let words = match (hold.is_aboard, hold.line.is_some(), call.is_sea && !flies) {
                (_, true, _) => "They are coming up on the line. Hold still",
                (true, _, true) => "Take them to the beach",
                (true, _, false) => "Set down on level ground to let them out",
                (false, _, true) => "Swim to the beach, or press E to let go",
                (false, _, false) => "Lead them to level ground, or press E to let go",
            };
            return Some(words.to_owned());
        }
        if !rides && self.hurt_friend_in_reach(peer, player).is_some() {
            return Some("Press E to give first aid".to_owned());
        }
        let (_, with) = self.stranded_in_reach(player)?;
        Some(
            match with {
                With::Hands => "Press E to take hold of them",
                With::Boat => "Press E to take them aboard",
                With::Helicopter => "Press E to let a line down to them",
            }
            .to_owned(),
        )
    }

    /// Another player who lies there badly hurt beside one on foot, for whom a crew is on
    /// its way.
    fn hurt_friend_in_reach(&self, peer: PeerId, player: &Player) -> Option<PeerId> {
        if !player.is_on_own_feet() || player.hurt.is_some() {
            return None;
        }
        self.players
            .iter()
            .find(|(other, it)| {
                **other != peer
                    && it.hurt.is_some()
                    && it.fetched.is_none()
                    && self.far.comes_for(**other)
                    && apart(player.place, it.place).0 <= self.far.rules.reach_m
            })
            .map(|(other, _)| *other)
    }

    /// The use key beside somebody stuck, or with them. Returns whether it was for that.
    pub(super) fn use_stranded(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        if let Some((_, hold)) = self.hold_of(peer) {
            // Aboard, the key is for getting out.
            if hold.is_aboard {
                return false;
            }
            for call in &mut self.far.calls {
                if let Who::Stranded(someone) = &mut call.who
                    && someone.held.as_ref().is_some_and(|hold| hold.peer == peer)
                {
                    someone.lets_go(context.world);
                }
            }
            return true;
        }
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if let Some(friend) = self.hurt_friend_in_reach(peer, player) {
            self.helped_by_player(friend, context);
            return true;
        }
        let Some((index, with)) = self.stranded_in_reach(player) else {
            return false;
        };
        let place = player.place;
        let Some(call) = self.far.calls.get_mut(index) else {
            return false;
        };
        // The crew that was on its way is not needed.
        if let Some(crew) = call.crew.take() {
            self.far.leaving.push(crew);
        }
        call.goes_on_to(Stage::Rung);
        if let Who::Stranded(someone) = &mut call.who {
            let hook = raised(place, -HOOK_DOWN_M);
            let line = (with == With::Helicopter).then(|| {
                let out_m = hook.height_m - someone.place.height_m - HELD_UP_M;
                Line::from(hook, out_m.max(ABOARD_AT_M), context.world)
            });
            someone.held = Some(Hold {
                peer,
                line,
                is_aboard: with == With::Boat,
            });
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            match with {
                With::Hands => "a player took hold of someone who was stuck",
                With::Boat => "a player took someone aboard who was adrift",
                With::Helicopter => "a player let a line down to someone who was stuck",
            },
        );
        true
    }

    /// Moves somebody on whom a player has with them. Returns the call unless they are safe.
    pub(super) fn is_helped(
        &mut self,
        mut call: Call,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Call> {
        let is_sea = call.is_sea;
        let Who::Stranded(someone) = &mut call.who else {
            return Some(call);
        };
        let Some(hold) = &mut someone.held else {
            return Some(call);
        };
        let peer = hold.peer;
        let holder = self.players.get(&peer).filter(|player| {
            player.hurt.is_none() && player.driving.is_none() && player.air.is_none()
        });
        let Some(player) = holder else {
            return Some(self.is_let_down(call, context));
        };
        let unit = player.riding.and_then(|index| self.crafts.get(index));
        let is_down = unit.is_some_and(|unit| {
            matches!(
                unit.craft,
                Craft::Helicopter {
                    on_ground: true,
                    ..
                }
            )
        });
        let is_flown =
            unit.is_some_and(|unit| matches!(unit.craft, Craft::Helicopter { .. }) && !is_down);
        if let Some(line) = &mut hold.line {
            // Up on the line, wherever the helicopter goes meanwhile.
            if !is_flown {
                return Some(self.is_let_down(call, context));
            }
            let hook = raised(player.place, -HOOK_DOWN_M);
            line.out_m -= self.far.rules.winch_m_s * dt;
            if winches_sound(context.clock) {
                self.noise
                    .make(NoiseKind::Winch, player.place.to_ecef(), 0.0);
            }
            line.show(hook, context.world);
            someone.place = raised(hook, -line.out_m - HELD_UP_M);
            if line.out_m <= ABOARD_AT_M {
                hold.is_aboard = true;
                if let Some(line) = hold.line.take() {
                    line.take_in(context.world);
                }
            }
            return Some(call);
        }
        if hold.is_aboard {
            if unit.is_none() && !is_sea {
                // The pilot has left them.
                return Some(self.is_let_down(call, context));
            }
            someone.place = player.place;
            let is_there = if is_sea && !is_down && !is_flown {
                self.sea_over_m(player.place)
                    .is_some_and(|deep_m| deep_m < LET_OUT_IN_M)
            } else {
                // From the next roof they could not get down either.
                is_down && !self.is_on_a_roof(player.place)
            };
            if unit.is_none() {
                // Both in the water again.
                hold.is_aboard = false;
            }
            return if is_there {
                // Out on the side, clear of the rotor.
                let (sin, cos) = player.character.facing_rad.sin_cos();
                let out_m = if is_down { 4.0 } else { 2.0 };
                someone.place = aside(player.place, cos * out_m, -sin * out_m);
                self.is_brought_in(call, peer, context);
                None
            } else {
                Some(call)
            };
        }
        if player.is_carried() || unit.is_some() {
            return Some(self.is_let_down(call, context));
        }
        // Behind them, on foot or in tow.
        let (away_m, _) = apart(someone.place, player.place);
        if away_m > LOST_BEYOND_M {
            return Some(self.is_let_down(call, context));
        }
        let way_rad = super::crew::bearing_rad(someone.place, player.place);
        let goes_m = (away_m - COMES_BEHIND_M).clamp(0.0, COMES_M_S * dt);
        let (sin, cos) = way_rad.sin_cos();
        someone.place = aside(someone.place, sin * goes_m, cos * goes_m);
        someone.heading_rad = way_rad;
        self.stands_or_swims(&mut someone.place, context);
        let is_there = if is_sea {
            self.sea_over_m(someone.place)
                .is_some_and(|deep_m| deep_m < STANDS_IN_M)
        } else {
            self.slope_rad(someone.place)
                .is_some_and(|slope| slope < GENTLE_RAD)
                && apart(someone.place, someone.stuck_at).0 > AWAY_M
        };
        if is_there {
            self.is_brought_in(call, peer, context);
            return None;
        }
        Some(call)
    }

    /// Has somebody be on the ground or in the water where they are, or on the roof they were
    /// over, with nobody who has them: a crew comes soon.
    fn is_let_down(&self, mut call: Call, context: &mut ServerContext<'_>) -> Call {
        call.since_s = call.sets_out_s * 0.5;
        if let Who::Stranded(someone) = &mut call.who {
            someone.lets_go(context.world);
            if call.high.is_some() && self.is_over_roof_of(someone.stuck_at, someone.place) {
                // Back where the ladder gets to them, and not in the rooms below.
                someone.place = someone.stuck_at;
            } else {
                call.high = None;
                call.is_sea = self.stands_or_swims(&mut someone.place, context);
            }
        }
        call
    }

    /// Thanks a player who brought somebody to safety, and lets them go.
    fn is_brought_in(&mut self, call: Call, peer: PeerId, context: &mut ServerContext<'_>) {
        let Who::Stranded(mut someone) = call.who else {
            return;
        };
        someone.lets_go(context.world);
        self.stands_or_swims(&mut someone.place, context);
        self.far.watch.by_player += 1;
        self.tell_near(someone.place, "They are safe.", context);
        self.tell_player(
            peer,
            "They are safe. \"Thank you. I thought nobody would come.\"",
            context,
        );
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player brought someone to safety after {:.0} s",
                call.since_s
            ),
        );
        self.far.freed.push((someone, 0.0));
    }

    /// How somebody looks whom a player has, and where they are if that is a seat. Nothing
    /// for the pose where they are out of sight.
    pub(super) fn shown_with(
        &self,
        hold: &Hold,
        someone: &Stranded,
        context: &ServerContext<'_>,
    ) -> (Option<StandIn>, Option<Transform>) {
        if hold.line.is_some() {
            return (Some(StandIn::Person), None);
        }
        if !hold.is_aboard {
            let is_wet = self
                .sea_over_m(someone.place)
                .is_some_and(|deep_m| deep_m > super::SWIMS_FROM_M);
            let is_steep = self
                .slope_rad(someone.place)
                .is_some_and(|slope| slope > self.far.rules.steep_rad);
            return match (is_wet, is_steep) {
                (true, _) => (Some(StandIn::Floating), None),
                (_, true) => (Some(StandIn::Climbing), None),
                _ => (Some(StandIn::Person), None),
            };
        }
        let on = self
            .players
            .get(&hold.peer)
            .and_then(|player| self.crafts.get(player.riding?))
            .and_then(|unit| {
                let Appearance::Figure {
                    kind,
                    size,
                    ground_drop,
                    ..
                } = context.world.get::<Appearance>(unit.entity)?
                else {
                    return None;
                };
                let on = seat(*kind, *size, *ground_drop, 1, 0.0)?;
                Some(aboard(context.world.get::<Transform>(unit.entity)?, &on))
            });
        (on.map(|_| StandIn::Sitting), on)
    }
}
