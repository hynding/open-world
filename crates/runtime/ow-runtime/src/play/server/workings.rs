//! What is heard of cars that are filled up, charged and put right: work that goes on for a
//! while, and is said anew each second as long as it does.

use super::PlayServer;
use super::noise::winches_sound;
use crate::ServerContext;
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_sound::NoiseKind;

/// How long petrol is heard to run when a player fills up at a pump, and when they pour out a
/// can, in seconds. The tank itself is full at once.
const PUMPS_FOR_S: u32 = 4;
const POURS_FOR_S: u32 = 3;
/// How long somebody takes who changes a wheel in no time: turns of the jack up, turns of the
/// wrench, and turns of the jack down, in seconds.
const CHANGES_S: [u32; 3] = [3, 2, 2];
/// How long whoever changes a wheel for a driver turns the jack, at the beginning and at the
/// end, as shares of the time it takes.
const JACKS_SHARE: (f64, f64) = (0.3, 0.8);

impl PlayServer {
    /// Says what goes on at the pumps, at charging posts and at the roadside.
    pub(super) fn hear_work_on_cars(&mut self, context: &mut ServerContext<'_>) {
        if !winches_sound(context.clock) {
            return;
        }
        let mut heard: Vec<(NoiseKind, DVec3)> = Vec::new();
        let pumps = self.traffic.filling_up();
        heard.extend(pumps.map(|at| (NoiseKind::Pump, at)));
        let kerb = self.kerb.being_charged();
        let own = self.cars.iter().filter(|unit| unit.charging.is_some());
        let charged = kerb.chain(own.map(|unit| unit.place.to_ecef()));
        let grid = self.grid();
        let charged = charged.filter(|at| grid.is_on_at(Geodetic::from_ecef(*at)));
        heard.extend(charged.map(|at| (NoiseKind::Charges, at)));
        heard.extend(self.heard_at_the_roadside(JACKS_SHARE));
        for (kind, at) in heard {
            self.noise.make(kind, at, 0.0);
        }
    }

    /// A player fills up what stands at a pump, at a place in Earth-centred metres.
    pub(super) fn hear_filling_up(&mut self, at: DVec3) {
        self.noise.goes_on(NoiseKind::Pump, at, 0, PUMPS_FOR_S);
    }

    /// A player empties a can into a tank there.
    pub(super) fn hear_pouring(&mut self, at: DVec3) {
        self.noise.goes_on(NoiseKind::Pours, at, 0, POURS_FOR_S);
    }

    /// A player changes a wheel there.
    pub(super) fn hear_wheel_changed(&mut self, at: DVec3) {
        let [up, turns, down] = CHANGES_S;
        self.noise.goes_on(NoiseKind::Jack, at, 0, up);
        self.noise.goes_on(NoiseKind::Ratchet, at, up, turns);
        self.noise.goes_on(NoiseKind::Jack, at, up + turns, down);
    }
}
