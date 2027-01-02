//! What the bucket of a digger takes out of the ground and where it is emptied.
//!
//! A digger digs the same holes and throws up the same heaps as a spade does, only larger and
//! only where a spade goes in as well: see [`crate::play::server::dig`].

use crate::ServerContext;
use crate::play::server::PlayServer;
use crate::play::server::dig::Bucketful;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_vehicles::MachineKind;

/// How far over the ground the teeth of a bucket may be to dig, in metres.
const TEETH_WITHIN_M: f64 = 0.35;

impl PlayServer {
    /// The gear control of somebody at a machine: digs a bucket of earth, or empties it.
    /// Returns false when they are at none.
    pub(in crate::play::server) fn machine_digs(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let index = self.players.get(&peer).and_then(|player| player.riding);
        let Some((index, hand)) = index.and_then(|index| Some((index, self.hand(index, context)?)))
        else {
            return false;
        };
        if hand.machine.kind != MachineKind::Digger {
            return true;
        }
        let Some(teeth) = hand.hangs_from() else {
            return true;
        };
        let worked = (self.crafts.get(index)).and_then(|unit| unit.craft.machine());
        let holds_l = worked.map_or(0.0, |worked| worked.bucket_l);
        let mut color = worked.map_or([0.0; 4], |worked| worked.bucket_color);
        let heading_rad = hand.machine.heading_rad + hand.machine.joints[0];
        let (words, now_l) = if self.machines.held_by(hand.id).is_some() {
            let words = "Let go of what hangs on the bucket first.";
            (words.to_owned(), holds_l)
        } else if holds_l > 0.0 {
            let bucket = Bucketful {
                litres: holds_l,
                color,
            };
            self.empty_bucket(teeth, heading_rad, bucket, context);
            (String::new(), 0.0)
        } else {
            match self.fill_bucket(teeth, heading_rad, context) {
                Ok(bucket) => {
                    color = bucket.color;
                    (String::new(), bucket.litres)
                }
                Err(words) => (words, 0.0),
            }
        };
        if !words.is_empty() {
            self.say_of_machine(Some(peer), &words, context);
        }
        let unit = self.crafts.get_mut(index);
        if let Some(worked) = unit.and_then(|unit| unit.craft.machine_mut()) {
            worked.bucket_l = now_l;
            worked.bucket_color = color;
            worked.curls = now_l > 0.0;
        }
        true
    }

    /// Digs a bucket of earth where the teeth are, and gives how much that is, or
    /// says why there is none.
    fn fill_bucket(
        &mut self,
        teeth: DVec3,
        heading_rad: f64,
        context: &mut ServerContext<'_>,
    ) -> Result<Bucketful, String> {
        let rules = self.gear.machine;
        let at = Geodetic::from_ecef(teeth);
        let ground_m = self.ground.height_m(at.latitude_rad, at.longitude_rad);
        if ground_m.is_none_or(|ground_m| at.height_m - ground_m > TEETH_WITHIN_M) {
            return Err("The bucket is in the air. C lowers the arm.".to_owned());
        }
        let ground = Geodetic {
            height_m: ground_m.unwrap_or(at.height_m),
            ..at
        };
        let spot = self
            .soft_ground_at(&LocalFrame::at(ground), DVec3::ZERO, ground.height_m)
            .ok_or("This ground is too hard to dig in.")?;
        let bucket = self.dig_out(spot, heading_rad, &rules, context)?;
        self.machines.watch.dug += 1;
        let line = "a digger takes a bucket of earth";
        context.ports.telemetry.log(Severity::Info, "play", line);
        Ok(bucket)
    }

    /// Empties the bucket onto the ground under it, or into a hole there.
    fn empty_bucket(
        &mut self,
        teeth: DVec3,
        heading_rad: f64,
        bucket: Bucketful,
        context: &mut ServerContext<'_>,
    ) {
        let at = Geodetic::from_ecef(teeth);
        self.machines.watch.emptied += 1;
        let Some(ground_m) = self.ground.height_m(at.latitude_rad, at.longitude_rad) else {
            return;
        };
        // What falls into the sea is gone.
        if ground_m > self.tide_level_m() {
            let spot = Geodetic {
                height_m: ground_m,
                ..at
            };
            self.heap_up(spot, heading_rad, bucket, context);
        }
        let line = "a digger empties its bucket";
        context.ports.telemetry.log(Severity::Info, "play", line);
    }
}
