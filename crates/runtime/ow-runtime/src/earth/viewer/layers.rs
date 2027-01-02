//! The tiles of the ground and of what is built, as far as they are in sight.

use super::*;
use ow_world::View;
impl EarthViewer {
    /// Brings the tiles in for a view, as coarse as `error_scale` asks for.
    pub(super) fn show_layers(
        &mut self,
        context: &mut ClientContext<'_>,
        view: &View,
        error_scale: f64,
    ) {
        let sea_level_m = self.sea_level_m;
        if let Some(terrain) = &mut self.terrain {
            context.ports.timed("client.terrain", |ports| {
                terrain.set_tide(ports.render.as_mut(), sea_level_m);
                terrain.update(ports, &mut self.inbox, view, error_scale);
            });
            let stats = terrain.stats();
            let telemetry = &mut context.ports.telemetry;
            telemetry.gauge("terrain.tiles_shown", stats.shown as f64);
            telemetry.gauge("terrain.tiles_waiting", stats.waiting as f64);
            telemetry.gauge("terrain.megabytes", stats.bytes as f64 / 1_048_576.0);
        }
        if let Some(built) = &mut self.built {
            let mods = &context.session.mods;
            if self.map_changes != Some((mods.count, mods.up_count)) {
                self.map_changes = Some((mods.count, mods.up_count));
                built.change(mods.map_changes());
            }
            if self.damage_shown != Some(context.damage.1) {
                self.damage_shown = Some(context.damage.1);
                let redrawn = built.show_damage(context.ports.render.as_mut(), context.damage.0);
                if redrawn > 0 {
                    context.ports.telemetry.log(
                        Severity::Info,
                        "earth_viewer",
                        &format!(
                            "{} things in the world are not as built; {redrawn} tiles drawn again",
                            context.damage.0.len()
                        ),
                    );
                }
            }
            let session = context.session;
            let _ = built.show_grove((&session.grove, session.grove_count));
            context.ports.timed("client.built", |ports| {
                built.update(ports, &mut self.inbox, view, error_scale);
            });
            let stats = built.stats();
            let telemetry = &mut context.ports.telemetry;
            telemetry.gauge("built.tiles_shown", stats.shown as f64);
            telemetry.gauge("built.tiles_waiting", stats.waiting as f64);
            telemetry.gauge("built.megabytes", stats.bytes as f64 / 1_048_576.0);
        }
        self.watch_the_source(context);
    }

    /// Writes to the log, once, that all that is in sight has come. `height_m` is how high the
    /// camera is and `ground` how high the ground under it, in metres.
    pub(super) fn tell_when_settled(
        &mut self,
        context: &mut ClientContext<'_>,
        height_m: f64,
        ground: Option<f64>,
    ) {
        if !self.announced_settled && self.is_settled() {
            self.announced_settled = true;
            self.settled_at = Some(self.frames);
            self.log_what_weighs_most(context);
            let terrain = self.terrain_stats();
            let built = self.built_stats();
            context.ports.telemetry.log(
                Severity::Info,
                "earth_viewer",
                &format!(
                    "terrain settled after {} frames: {} tiles shown to level {}, {} loaded; \
                     built: {} tiles shown to level {}, {} loaded; camera at {:.1} m, ground {:.1} m; \
                     tile memory {:.0} MB of {:.0} MB allowed \
                     (terrain {:.0} MB, built {:.0} MB); detail reduced to fit: terrain x{:.2}, built x{:.2}",
                    self.frames,
                    terrain.shown,
                    terrain.finest_level_shown,
                    terrain.loaded,
                    built.shown,
                    built.finest_level_shown,
                    built.loaded,
                    height_m,
                    ground.unwrap_or(f64::NAN),
                    (terrain.bytes + built.bytes) as f64 / 1_048_576.0,
                    self.tile_memory_bytes as f64 * BUILT_AND_TERRAIN_SHARES / 1_048_576.0,
                    terrain.bytes as f64 / 1_048_576.0,
                    built.bytes as f64 / 1_048_576.0,
                    f64::from(terrain.coarsened_percent.max(100)) / 100.0,
                    f64::from(built.coarsened_percent.max(100)) / 100.0
                ),
            );
        }
    }
}
