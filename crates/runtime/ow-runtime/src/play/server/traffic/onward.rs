//! Where the cars of the traffic are in their lanes, and how each gets from one into the next.

use super::*;

impl Traffic {
    /// Where every car is, for the drivers near it.
    pub(super) fn placed(&self) -> Vec<Placed> {
        self.cars
            .iter()
            .map(|car| {
                let signals = self.signals_to(car);
                Placed {
                    at: car.place.to_ecef(),
                    heading_rad: car.heading_rad,
                    speed_m_s: car.driver.speed_m_s,
                    stays: car.goes_nowhere() || car.waits_aside(),
                    to_right: signals == Some(Way::Right),
                    to_left: signals == Some(Way::Left),
                    id: car.id,
                    is_over: (self.lanes.get(&car.tile))
                        .and_then(|list| list.get(car.lane))
                        .is_some_and(|lane| car.is_over(lane)),
                    lets_by: car.lets_by,
                    backs: car.backs,
                    half_m: car.half_m,
                    room_m: car.wants_room_m(
                        self.lanes
                            .get(&car.tile)
                            .and_then(|list| list.get(car.lane)),
                    ),
                }
            })
            .collect()
    }

    /// Where every car is in the line of cars along its lane.
    pub(super) fn lined_up(&self) -> Vec<LinedUp> {
        self.cars
            .iter()
            .map(|car| {
                let lane = self.lanes.get(&car.tile).and_then(|l| l.get(car.lane));
                LinedUp {
                    id: car.id,
                    lane: (car.tile, car.lane),
                    next: car.next,
                    turning: car.turn.is_some(),
                    gone_m: lane.map_or(0.0, |lane| lane.gone_m(car.driver.along_m)),
                    left_m: lane.map_or(0.0, |lane| lane.left_m(car.driver.along_m)),
                    speed_m_s: car.driver.speed_m_s,
                    stays: car.goes_nowhere(),
                    half_length_m: car.half_m.1,
                }
            })
            .collect()
    }

    /// Chooses where each car goes next, for those near the end of a lane that do not know yet.
    pub(super) fn choose_ways_on(&mut self) {
        for index in 0..self.cars.len() {
            let Some(car) = self.cars.get(index) else {
                continue;
            };
            let known = car
                .next
                .is_some_and(|(tile, _)| self.lanes.contains_key(&tile));
            let near = self
                .lanes
                .get(&car.tile)
                .and_then(|list| list.get(car.lane))
                .is_some_and(|lane| lane.left_m(car.driver.along_m) < NEXT_WITHIN_M);
            if known || !near || car.turn.is_some() {
                continue;
            }
            let to_line = self.back_to_line(car);
            if let Some((service, car)) = to_line.zip(self.cars.get_mut(index)) {
                car.line = Some(service);
            }
            self.sets_out_for(index);
            let Some(car) = self.cars.get(index) else {
                continue;
            };
            let next = self.next_lane(car);
            if let Some(car) = self.cars.get_mut(index) {
                car.next = next;
            }
        }
    }

    /// Has the cars that are at the end of their lanes carry on along another, or go, and takes
    /// those away that were towed, as the lights are `now`. Answers for each that carries on which junction it is by.
    pub(super) fn carry_on(
        &mut self,
        finished: Vec<usize>,
        towed: Vec<usize>,
        ground: &GroundTiles,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
        now: &LightsNow,
    ) -> Vec<Option<u64>> {
        self.watch.towed += towed.len() as u32;
        let mut leaving: Vec<usize> = towed;
        let mut through: Vec<Option<u64>> = Vec::new();
        for index in finished {
            let next = self.cars.get(index).and_then(|car| {
                car.next
                    .filter(|(tile, _)| self.lanes.contains_key(tile))
                    .or_else(|| self.next_lane(car))
            });
            let came_by = self
                .cars
                .get(index)
                .and_then(|car| self.lanes.get(&car.tile)?.get(car.lane)?.stop);
            let junction = came_by.map(|stop| stop.junction);
            let from = self
                .cars
                .get(index)
                .and_then(|car| self.lanes.get(&car.tile)?.get(car.lane));
            let Some(car) = self.cars.get_mut(index) else {
                continue;
            };
            let Some(lane) = next.and_then(|(tile, number)| {
                self.lanes
                    .get(&tile)
                    .and_then(|list| list.get(number))
                    .map(|lane| (tile, number, lane))
            }) else {
                leaving.push(index);
                continue;
            };
            let (tile, number, lane) = lane;
            let keeps_m = car.ride.keeps_m(lane);
            let enters_m = lane.entry_from_m(from);
            let keeps_m = car.enters_to_m(lane, enters_m, keeps_m);
            let on_or_off = from.is_some_and(|from| from.ring.is_some() != lane.ring.is_some());
            let entry = lane.place(enters_m, car.place.height_m);
            // One who is on the way round something where the road goes
            // straight on stays out: it may stand by the end of the lane.
            let stays_out_m = entry
                .filter(|(_, heading)| {
                    car.rounding
                        && ow_math::wrap_angle(heading - car.heading_rad).abs() < GOES_ON_RAD
                })
                .map(|(place, heading)| {
                    let from = LocalFrame::at(place).to_local(car.place.to_ecef());
                    (from.x * heading.cos() + from.z * heading.sin())
                        .clamp(-ROUND_MOST_M, ROUND_MOST_M)
                });
            let aside_m = stays_out_m.unwrap_or(keeps_m);
            car.goes = entry.map(|(_, to_rad)| Movement {
                from_rad: car.heading_rad,
                to_rad,
            });
            let own_m = from.map_or(0.0, |from| from.side_m + car.aside_m);
            // From a lane in the middle of the street they come out over that.
            let is_in_middle = from.is_some_and(|from| from.pocket_ahead.is_some());
            let middle_m = match came_by.filter(|_| is_in_middle) {
                Some(stop) => own_m + stop.faces_m.max(car.half_m.0 + FROM_MIDDLE_LEAST_M),
                None => own_m,
            };
            car.turn = entry
                .map(|(place, heading)| (moved_aside(place, heading, aside_m), heading))
                .filter(|(place, _)| place.to_ecef().distance(car.place.to_ecef()) > ACROSS_FROM_M)
                .map(|to| Turn::between(junction, (car.place, car.heading_rad), to, aside_m))
                .map(|turn| if on_or_off { turn.of_a_ring() } else { turn });
            car.waits_at_m = car
                .turn
                .filter(|_| came_by.is_some_and(|stop| stop.waits_within()))
                .map(|turn| turn.waits_at_m(car.half_m, middle_m));
            self.watch.crossed += u32::from(junction.is_some());
            self.watch.queued_through += u32::from(car.has_queued);
            let turns_left = (car.goes).is_some_and(|goes| is_left(goes.from_rad, goes.to_rad));
            if is_in_middle && turns_left {
                let arrow = came_by.and_then(|stop| stop.run(&self.dark).arrow(now));
                self.watch.from_left_lane += 1;
                self.watch.by_arrow += u32::from(arrow == Some(Lamp::Green));
            }
            car.has_queued = false;
            through.push(junction);
            // Where the car is already has in it how far out of its lane
            // it was.
            (car.aside_m, car.lean_rad, car.rounding) = (aside_m, 0.0, stays_out_m.is_some());
            car.passing = None;
            car.came_by = came_by;
            car.stuck_s = 0.0;
            car.next = None;
            car.from = Some((car.tile, car.lane));
            car.slowed_s = 0.0;
            car.waited_s = 0.0;
            car.let_go = false;
            car.bus = car.bus.map(|_| BusRun::default());
            car.tile = tile;
            car.lane = number;
            car.lanes_driven += 1;
            car.driver.along_m = enters_m;
            car.driver.forward = lane.forward;
            let moved_m = Self::show(car, lane, ground, world, physics);
            self.watch.largest_step_m = self.watch.largest_step_m.max(moved_m);
        }
        leaving.sort_unstable();
        for index in leaving.into_iter().rev() {
            if index >= self.cars.len() {
                continue;
            }
            let mut car = self.cars.remove(index);
            Self::remove(&mut car, world, physics);
            self.frees_place_of(&car);
        }
        through
    }
}
