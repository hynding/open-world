//! Film crews: by day, in a street that has markets on other days, a scene is shot
//! before a painted wall. People stop to watch, and a player may be in it for pay.

use super::buskers::{Stage, StageKind};
use super::{Town, apart, guises, identity, offset, on_the_street};
use crate::ServerContext;
use crate::play::server::{PlayServer, Player};
use crate::spawn_replicated;
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_geo::LocalFrame;
use ow_inventory::money_text;
use ow_math::{SeededRng, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};

/// The width, height and depth of what a crew sets up, in metres, and the colour of
/// the painted wall.
pub(super) const SET_M: Vec3 = Vec3::new(7.0, 3.2, 4.5);
const PAINT: [f32; 4] = [0.62, 0.36, 0.2, 1.0];
/// Who is there: how far to the right of the middle and before it, in metres, whether
/// they face the wall, and how each is drawn. First those who play, then whoever holds
/// the camera, and whoever says what is to be done.
const CAST: [(f64, f64, bool, StandIn); 5] = [
    (-0.9, -0.5, false, StandIn::Striking),
    (0.8, -0.6, false, StandIn::Guarding),
    (0.7, 2.0, true, StandIn::Person),
    (-1.1, 2.0, true, StandIn::Person),
    (-2.2, 1.6, true, StandIn::Person),
];
/// How near the middle of the set an extra has to stand, in metres.
const ON_SET_M: f64 = 2.4;
/// How far up or down from it, in metres.
const LEVEL_M: f64 = 1.5;
/// How long what the crew says is shown, in seconds.
const TOLD_FOR_S: f64 = 5.0;

/// A player who is in a scene.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Extra {
    /// The number of the set.
    set: u64,
    /// How much longer the take goes on, in seconds; none once it is done.
    left_s: Option<f64>,
    /// The day it was, counted in days of the world.
    day: i64,
}

impl Town {
    /// Shows what a film crew has set up, and the crew.
    pub(super) fn set_scene(&mut self, stage: &Stage, world: &mut World) -> Vec<Entity> {
        self.street_watch.shoots += 1;
        let look = Appearance::Figure {
            kind: StandIn::FilmSet,
            size: SET_M,
            color: PAINT,
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        };
        let place = PlayServer::person_transform(stage.at, stage.faces_rad);
        let mut entities = vec![spawn_replicated(world, place, look).0];
        let frame = LocalFrame::at(stage.at);
        let (sin, cos) = stage.faces_rad.sin_cos();
        for (number, (right_m, ahead_m, to_wall, pose)) in CAST.into_iter().enumerate() {
            let at = offset(
                &frame,
                sin * ahead_m + cos * right_m,
                cos * ahead_m - sin * right_m,
                stage.at.height_m,
            );
            let who = SeededRng::new(stage.id).fork(number as u64).next_u64();
            let mut look = on_the_street(who, self.person_size);
            if let Appearance::Figure { kind, .. } = &mut look {
                *kind = pose;
            }
            // Those who play face each other.
            let faces_rad = match (to_wall, right_m < 0.0) {
                (true, _) => stage.faces_rad + std::f64::consts::PI,
                (false, true) => stage.faces_rad + std::f64::consts::FRAC_PI_2,
                (false, false) => stage.faces_rad - std::f64::consts::FRAC_PI_2,
            };
            let place = PlayServer::person_transform(at, faces_rad);
            let (entity, _) = spawn_replicated(world, place, look);
            guises::put_on(world, entity, guises::guise_of(&identity(who)));
            entities.push(entity);
        }
        entities
    }
}

impl PlayServer {
    /// The set a player on foot stands on, if they do.
    fn on_set(&self, player: &Player) -> Option<Stage> {
        let may = player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none()
            && player.hoist.is_none()
            && !player.is_carried()
            && player.character.mode == Mode::OnFoot
            && player.character.is_alive()
            && !player.composure.is_down();
        self.town
            .concerts_on()
            .filter(|stage| may && stage.kind == StageKind::Film)
            .find(|stage| {
                let (away_m, up_m) = apart(player.place, stage.at);
                away_m < ON_SET_M && up_m.abs() < LEVEL_M
            })
    }

    /// The day it is, counted in days of the world.
    pub(in crate::play::server) fn film_day(&self, seconds: f64) -> i64 {
        self.weather_model.local_day(self.world_time(seconds))
    }

    /// What a player on a film set is told.
    pub(in crate::play::server) fn film_prompt(
        &self,
        player: &Player,
        seconds: f64,
    ) -> Option<String> {
        if let Some(Extra {
            left_s: Some(left_s),
            ..
        }) = player.extra
        {
            return Some(format!(
                "You are in the picture. Stay on the set for {:.0} s",
                left_s.ceil()
            ));
        }
        let set = self.on_set(player)?;
        let day = self.film_day(seconds);
        let was_in_it = player
            .extra
            .is_some_and(|extra| extra.set == set.id && extra.day == day);
        let pay = money_text(self.town.street.film_pay_cents());
        (!was_in_it).then(|| format!("Press E to be in the scene for {pay}"))
    }

    /// The use key on a film set. Returns whether it was for that.
    pub(in crate::play::server) fn use_film_set(&mut self, peer: PeerId, seconds: f64) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let is_asked = player.extra.is_none_or(|extra| extra.left_s.is_none())
            && self.film_prompt(player, seconds).is_some();
        let Some(set) = self.on_set(player).filter(|_| is_asked) else {
            return false;
        };
        let extra = Extra {
            set: set.id,
            left_s: Some(self.town.street.film_take_s.max(1.0)),
            day: self.film_day(seconds),
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.extra = Some(extra);
            player.said = Some(("And... action!".to_owned(), seconds + TOLD_FOR_S));
        }
        true
    }

    /// One tick of the takes that players are in.
    pub(in crate::play::server) fn step_extras(
        &mut self,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        let cents = self.town.street.film_pay_cents();
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            let Some(player) = self.players.get(&peer) else {
                continue;
            };
            let Some((extra, left_s)) = player
                .extra
                .and_then(|extra| Some((extra, extra.left_s? - dt)))
            else {
                continue;
            };
            let stays = self.on_set(player).is_some_and(|set| set.id == extra.set);
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if !stays {
                player.extra = None;
                player.said = Some(("Cut! You walked out of the picture.".to_owned(), until_s));
            } else if left_s > 0.0 {
                player.extra = Some(Extra {
                    left_s: Some(left_s),
                    ..extra
                });
            } else {
                player.extra = Some(Extra {
                    left_s: None,
                    ..extra
                });
                player.inventory.money_cents = player.inventory.money_cents.saturating_add(cents);
                let pay = money_text(cents);
                player.said = Some((format!("Cut! That was it. Here is {pay}."), until_s));
                self.town.street_watch.extras += 1;
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("a player was in a film for {pay}"),
                );
            }
        }
    }
}
