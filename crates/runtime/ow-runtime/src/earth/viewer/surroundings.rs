//! What is drawn on the shore, over fires and on the ground round the camera.

use super::*;
impl EarthViewer {
    /// What lives, grows, lies and plays in the sea and by it.
    pub(super) fn show_shore(
        &mut self,
        context: &mut ClientContext<'_>,
        eye: DVec3,
        sea: &SeaDesc,
        elapsed: f64,
    ) {
        let run = context.status.map_or(0.0, |status| status.grunion);
        let laws = context.session.sea;
        if let Some(terrain) = &self.terrain {
            let ground_m = |latitude, longitude| terrain.ground_height_m(latitude, longitude);
            self.grunion.update(
                context.ports,
                eye,
                (f64::from(run), self.sea_level_m),
                sea.seconds,
                &ground_m,
            );
            let tide = self
                .tide_under(&laws)
                .at_julian_day(self.sky.time().julian_day());
            self.kelp.update(
                context.ports,
                eye,
                (sea, self.sea_level_m),
                laws.stream.runs(&tide),
                &ground_m,
            );
            let now_at_sea = SeaNow {
                laws: &laws,
                sea,
                level_m: self.sea_level_m,
                tide,
                sun_rad: self.sun_rad,
            };
            self.rips
                .update(context.ports, eye, &now_at_sea, elapsed, &ground_m);
            let (rips, signs) = self.rips.count();
            let telemetry = &mut context.ports.telemetry;
            telemetry.gauge("sea.rips", rips as f64);
            telemetry.gauge("sea.rip_signs", signs as f64);
            let now = (sea.seconds, self.sea_level_m);
            self.seabed.update(context.ports, eye, now, &ground_m);
            let stream = laws.stream.runs(&tide);
            let level_m = self.sea_level_m;
            self.eelgrass
                .update(context.ports, eye, level_m, stream, &ground_m);
            let season = self.flora.day_of_year();
            let divers = bay::divers(context.snapshot, eye);
            self.bay
                .update(context.ports, eye, (now, season), &divers, &ground_m);
            let seconds = context.play_seconds().unwrap_or(self.viewed_seconds);
            self.shoals.update(
                context.ports,
                eye,
                seconds,
                (sea, self.sea_level_m),
                &ground_m,
            );
            let drawn_m = terrain.drawn_height_m();
            let near = crawlers::who_is_near(context.snapshot, eye);
            self.crawlers
                .update(context.ports, eye, now, &near, &drawn_m);
            let rock = |within_m| terrain.rock_pieces_near(eye, within_m);
            self.tide_pools
                .update(context.ports, eye, now, &near, &rock);
            let now = (sea.seconds, self.sea_level_m, f64::from(sea.swell_m));
            self.swash
                .update(context.ports, context.snapshot, eye, now, &drawn_m);
            if let Some(waves) = self.swash.at_sea() {
                let day = self.sky.time().julian_day();
                let mut before = self.tide_before.borrow_mut();
                let high_m = before.highest_m(&Tide::of(self.tide_parts), day);
                let now = (sea.seconds, high_m.max(self.sea_level_m));
                self.wrack.update(context.ports, eye, now, &waves, &drawn_m);
            }
            if let (Some(weather), Some(status)) = (self.sky.weather(), context.status) {
                let longitude_deg = Geodetic::from_ecef(eye).longitude_rad.to_degrees();
                let hours = local_hours(status.world_seconds, longitude_deg);
                let day = BeachDay {
                    hour: hours.rem_euclid(24.0),
                    day: (hours / 24.0).floor() as i64,
                    air_c: weather.temperature_c,
                    rain_mm_h: weather.rain_mm_h,
                    wind_m_s: hypot(weather.wind_east_m_s, weather.wind_north_m_s),
                    flood_m: self.flood_m(),
                };
                let built = self.built.as_ref();
                let fine_m = |latitude, longitude| {
                    let is_fine =
                        terrain.level_at(latitude, longitude) >= Some(bathers::GROUND_FROM_LEVEL);
                    is_fine.then(|| ground_m(latitude, longitude)).flatten()
                };
                self.bathers.make_room(context.snapshot);
                self.bathers.update(context.ports, eye, day, built, &fine_m);
                let water = Water {
                    sea,
                    level_m: self.sea_level_m,
                    surf: &context.session.sea.surf,
                };
                self.swimmers.update(
                    context.ports,
                    context.snapshot,
                    eye,
                    (day, water),
                    built,
                    &fine_m,
                );
                self.kites.update(
                    context.ports,
                    eye,
                    &self.bathers.fliers(),
                    self.wind_m_s(),
                    sea.seconds,
                );
            }
            let telemetry = &mut context.ports.telemetry;
            telemetry.gauge("beach.groups", self.bathers.count() as f64);
            let (swimmers, surfers) = self.swimmers.count();
            telemetry.gauge("sea.swimmers", (swimmers - surfers) as f64);
            telemetry.gauge("sea.surfers", surfers as f64);
            telemetry.gauge("sea.surfers_riding", self.swimmers.riding() as f64);
            telemetry.gauge("beach.kites", self.kites.count() as f64);
            telemetry.gauge("sea.kelp", self.kelp.count() as f64);
            telemetry.gauge("sea.wrack", self.wrack.count() as f64);
            telemetry.gauge("sea.swash", self.swash.count() as f64);
            telemetry.gauge("sea.eelgrass", self.eelgrass.count() as f64);
            telemetry.gauge("sea.floor", self.seabed.count() as f64);
            telemetry.gauge("sea.crawlers", self.crawlers.count() as f64);
            telemetry.gauge("sea.on_rocks", self.tide_pools.count() as f64);
            telemetry.gauge("sea.fish", self.bay.count() as f64);
            telemetry.gauge("sea.shoals", self.shoals.count() as f64);
            telemetry.gauge("sea.grunion", self.grunion.count() as f64);
        }
    }

    /// Everything that burns in sight.
    pub(super) fn fires_now(
        &mut self,
        context: &mut ClientContext<'_>,
        eye: DVec3,
        weather: Option<&Weather>,
    ) -> Vec<Fire> {
        let mut fires = self
            .built
            .as_ref()
            .map(BuiltLayer::fires)
            .unwrap_or_default();
        fires.extend(context.snapshot.entities.iter().filter_map(|entity| {
            let Appearance::Figure {
                kind, size, dents, ..
            } = entity.appearance
            else {
                return None;
            };
            let mut crown = entity.transform.translation;
            if kind == StandIn::OpenHood
                || (kind == StandIn::Car && dents.sides()[0] == Dents::WORST)
            {
                let bonnet = Vec3::new(0.0, size.y * BONNET.0, -size.z * BONNET.1);
                crown += entity.transform.rotation.rotate(bonnet).as_dvec3();
                return Some(Fire {
                    burns: Burns::Engine,
                    crown,
                    radius_m: 1.0,
                });
            }
            Some(Fire {
                burns: match kind {
                    StandIn::GasLeak => Burns::Unlit,
                    StandIn::GasFlame => Burns::Gas,
                    StandIn::CarFire => {
                        // Over the engine, and out of the cabin behind it once it has grown.
                        let radius_m = size.y / CAR_FLAMES;
                        let back = Vec3::new(0.0, 0.0, radius_m * 0.8);
                        let up = LocalFrame::at_ecef(crown).up * ENGINE_UP_M;
                        crown += up + entity.transform.rotation.rotate(back).as_dvec3();
                        return Some(Fire {
                            burns: Burns::Car,
                            crown,
                            radius_m,
                        });
                    }
                    _ => return None,
                },
                crown,
                radius_m: size.y / 3.0,
            })
        }));
        if let (Some(status), Some(built)) = (context.status, &self.built) {
            let longitude_deg = Geodetic::from_ecef(eye).longitude_rad.to_degrees();
            let hours = local_hours(status.world_seconds, longitude_deg);
            let rain_mm_h = weather.map_or(0.0, |weather| weather.rain_mm_h);
            let hot = (built.grills_near(eye, grills::COOKING_WITHIN_M).into_iter())
                .filter(|at| grills::is_hot(*at, hours, rain_mm_h));
            let hot: Vec<Fire> = hot.map(grills::over_grill).collect();
            self.hot_grills = hot.iter().map(|fire| fire.crown).collect();
            fires.extend(hot);
            fires.extend(grills::over_trucks(context.snapshot, eye));
        }
        fires
    }

    /// Footprints, tracks and scorch marks, trodden lawns, puddles and gutters.
    pub(super) fn mark_and_wet_the_ground(
        &mut self,
        context: &mut ClientContext<'_>,
        (eye, elapsed): (DVec3, f64),
        (sea, weather, haze_color): (&SeaDesc, Option<&Weather>, [f32; 3]),
        fires: &[Fire],
    ) {
        if let Some(terrain) = &self.terrain {
            let underfoot = self
                .play
                .as_ref()
                .map_or(Underfoot::Paving, |play| play.surroundings.underfoot());
            let near_m = Geodetic::from_ecef(eye).height_m;
            let ground_m =
                |latitude, longitude| terrain.ground_under_m(latitude, longitude, near_m);
            for noise in context.noises {
                if noise.kind == NoiseKind::Blast {
                    self.marks
                        .goes_off(noise.at, f64::from(noise.energy_j), &ground_m);
                }
            }
            let burning = fires.iter().filter_map(|fire| {
                let reach_m = f64::from(fire.radius_m);
                matches!(fire.burns, Burns::Tree | Burns::Gas | Burns::Car)
                    .then_some((fire.crown, reach_m))
            });
            self.marks.burn(burning, eye, &ground_m);
            let shore = self
                .swash
                .waves()
                .map(|waves| (waves, sea.seconds, self.sea_level_m));
            self.marks.update(
                context.ports,
                (context.status, context.snapshot),
                (underfoot, eye, shore),
                elapsed,
                (&ground_m, &|at| {
                    self.built.as_ref().is_some_and(|built| built.is_paved(at))
                }),
            );
            self.lawn
                .trodden
                .update(context.snapshot, eye, elapsed, &ground_m);
            self.lawn.show_trodden(context.ports.render.as_mut());
            self.puddles.update(
                context.ports,
                eye,
                elapsed,
                weather.map_or((0.0, 0.0, haze_color), |now| {
                    (now.wetness, now.rain_mm_h, haze_color)
                }),
                (
                    // The road under a hill is no reason for a puddle on the hill.
                    &|latitude, longitude| {
                        let deep = Geodetic::new(latitude, longitude, f64::NEG_INFINITY);
                        let is_over = terrain.is_in_tunnel(deep);
                        let height_m = terrain.ground_height_m(latitude, longitude);
                        height_m.filter(|_| !is_over)
                    },
                    &|at| self.built.as_ref().is_some_and(|built| built.is_paved(at)),
                ),
            );
            let place = Geodetic::from_ecef(eye);
            let over_m = terrain
                .ground_height_m(place.latitude_rad, place.longitude_rad)
                .map_or(f64::MAX, |ground| place.height_m - ground);
            self.runoff.update(
                context.ports,
                (eye, over_m),
                elapsed,
                weather.map_or(0.0, |now| now.rain_mm_h),
                || {
                    let near = GeoRect::around(place, runoff::SEEN_M);
                    let built = self.built.iter();
                    built.flat_map(move |built| built.roads_around(near))
                },
                || {
                    let near = GeoRect::around(place, runoff::SEEN_M);
                    let built = self.built.iter();
                    let holes = built.flat_map(move |built| built.potholes_around(near));
                    holes.copied().collect()
                },
            );
            context
                .ports
                .telemetry
                .gauge("gutters run", self.runoff.much());
            let wetness = weather.map_or(0.0, |now| now.wetness);
            if let Some(terrain) = &mut self.terrain {
                terrain.dampen(context.ports.render.as_mut(), wetness);
            }
            if let Some(built) = &mut self.built {
                built.wet_streets(context.ports.render.as_mut(), wetness);
            }
            let puddles = self.puddles.count() as f64;
            context.ports.telemetry.gauge("puddles", puddles);
        }
    }
}
