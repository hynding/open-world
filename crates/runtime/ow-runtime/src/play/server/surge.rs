//! A storm surge.
//!
//! Asked for by a scenario's script or a tool, the sea rises over its
//! level, stands and falls back (`ow_ocean::Surge`). The sea's level is
//! the one thing changed: everything that asks how deep the water is
//! finds out for itself, so people on the sand are afloat and the surf
//! runs further up the beach. The townspeople run when it begins. The players are told, and are shown the
//! risen water as a sheet lying over the low ground around the first
//! of them.

use super::PlayServer;
use crate::{ServerContext, spawn_replicated};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{Transform, Vec3};
use ow_ocean::{Surge, SurgeRules};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PrimitiveShape};

/// How far the sheet of risen water reaches each way, in metres.
const SHEET_ACROSS_M: f32 = 3_000.0;
/// How thick the sheet is, in metres.
const SHEET_THICK_M: f32 = 0.04;
/// The sea must stand this far over its level for the sheet to be
/// shown, in metres.
const SHEET_FROM_M: f64 = 0.05;
/// The colour of the risen water: the sea's, stirred up.
const SHEET_COLOR: [f32; 4] = [0.1, 0.24, 0.27, 1.0];
/// How long a player is told about a surge, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// How long the townspeople run when the sea begins to rise, in seconds.
const RUN_SECONDS: f64 = 30.0;

/// A request for a storm surge, put in the server's world as a resource
/// by a tool or a check. It is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flood {
    /// How far the sea is asked to rise over its level, in metres.
    pub metres: f64,
}

/// What storm surges have done in a session, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SurgeWatch {
    /// How many surges there have been.
    pub surges: u32,
    /// How far the sea stands over its level now, in metres.
    pub rise_m: f64,
    /// How high the surge under way, or the last one, rises, in metres.
    pub peak_m: f64,
    /// Whether the risen water is shown to the players now.
    pub shown: bool,
    /// How many townspeople ran when the last surge began.
    pub people_ran: u32,
}

/// The storm surges of a session.
pub(super) struct Surges {
    pub(super) rules: SurgeRules,
    now: Option<Surge>,
    /// The height a script has asked for, taken on the next tick.
    asked: Option<f64>,
    /// The sea's own level, to which it goes back, in metres.
    level_m: f64,
    sheet: Option<Entity>,
    watch: SurgeWatch,
}

impl Surges {
    pub(super) fn new(rules: SurgeRules) -> Self {
        Self {
            rules,
            now: None,
            asked: None,
            level_m: 0.0,
            sheet: None,
            watch: SurgeWatch::default(),
        }
    }

    /// Asks for a surge on the next tick. Returns false when one is
    /// under way or asked for already, or the rules allow none.
    pub(super) fn ask(&mut self, metres: f64) -> bool {
        if self.now.is_some()
            || self.asked.is_some()
            || Surge::new(metres, 0.0, &self.rules).is_none()
        {
            return false;
        }
        self.asked = Some(metres);
        true
    }

    /// How far the sea stands over its level now, in metres.
    pub(super) fn rise_m(&self) -> f64 {
        self.watch.rise_m
    }
}

impl PlayServer {
    /// Shows every player some words until a moment, in seconds of play.
    pub(super) fn tell_everyone(&mut self, said: &str, until: f64) {
        for player in self.players.values_mut() {
            player.said = Some((said.to_owned(), until));
        }
    }

    /// One tick of the storm surge, if there is one or one is asked for.
    pub(super) fn step_surge(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let rules = self.surges.rules;
        let request = context
            .world
            .remove_resource::<Flood>()
            .map(|flood| flood.metres)
            .or(self.surges.asked.take());
        if let Some(metres) = request
            && self.surges.now.is_none()
            && !self.players.is_empty()
            && let Some(surge) = Surge::new(metres, seconds, &rules)
        {
            self.surges.level_m = self.config.ocean.mean_level_m;
            self.surges.now = Some(surge);
            self.surges.watch.surges += 1;
            self.surges.watch.peak_m = surge.peak_m;
            let (_, ran) = self.town.shaken(false, true, RUN_SECONDS, context.world);
            self.surges.watch.people_ran = ran as u32;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "a storm surge began: the sea rises {:.1} m over {:.0} s, stands for {:.0} s \
                     and falls back over {:.0} s",
                    surge.peak_m, rules.rise_seconds, rules.hold_seconds, rules.fall_seconds
                ),
            );
            self.tell_everyone(
                "The sea is rising. Get to higher ground.",
                seconds + TOLD_FOR_S,
            );
        }
        let Some(surge) = self.surges.now else {
            return;
        };
        let over = surge.is_over(seconds, &rules);
        let rise = if over {
            0.0
        } else {
            surge.rise_m(seconds, &rules)
        };
        self.config.ocean.mean_level_m = self.surges.level_m + rise;
        if over {
            self.surges.now = None;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "the storm surge is over: the sea stood {:.1} m over its level",
                    surge.peak_m
                ),
            );
            self.tell_everyone("The sea has gone back.", seconds + TOLD_FOR_S);
        }

        // The risen water, lying over the low ground around the first
        // player.
        let shown = rise >= SHEET_FROM_M;
        let around = self
            .players
            .values()
            .find(|player| player.world_known)
            .map(|player| player.place);
        if let Some(place) = around {
            let surface = Geodetic::new(
                place.latitude_rad,
                place.longitude_rad,
                self.config.ocean.level_m(seconds) - f64::from(SHEET_THICK_M) * 0.5,
            );
            let frame = LocalFrame::at(surface);
            let transform = Transform::from_translation(frame.origin)
                .with_rotation(frame.orientation().as_quat());
            let look = if shown {
                Appearance::Primitive {
                    shape: PrimitiveShape::Cuboid,
                    size: Vec3::new(SHEET_ACROSS_M, SHEET_THICK_M, SHEET_ACROSS_M),
                    color: SHEET_COLOR,
                }
            } else {
                Appearance::Hidden
            };
            match self.surges.sheet {
                Some(entity) => {
                    if let Some(held) = context.world.get_mut::<Transform>(entity) {
                        *held = transform;
                    }
                    if let Some(appearance) = context.world.get_mut::<Appearance>(entity)
                        && *appearance != look
                    {
                        *appearance = look;
                    }
                }
                None if shown => {
                    let (entity, _) = spawn_replicated(context.world, transform, look);
                    self.surges.sheet = Some(entity);
                }
                None => {}
            }
        }
        self.surges.watch.rise_m = rise;
        self.surges.watch.shown = shown && self.surges.sheet.is_some();
        context.world.insert_resource(self.surges.watch);
    }
}
