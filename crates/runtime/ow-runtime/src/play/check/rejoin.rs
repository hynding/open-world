//! The headless check of coming back when the connection is lost.
//!
//! One server on a slow in-process network, and two players. Bo walks off and is cut
//! off: he comes back by himself, though the server cannot be reached at first, and
//! stands where he was. Then his connection dies without either end being told, as
//! when a phone loses its signal: he comes back again, under his own name, and does
//! not find his own shadow there. Somebody else on the same device is another player,
//! and whoever is put out does not come back.

use super::together::{DELAY_SECONDS, Table, table};
use super::{expect, lock};
use crate::{AdminRequest, AdminRequests, Reached, Rejoin};
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// How long the check allows for a message to go and its answer to come back, in
/// seconds.
const ANSWER_S: f64 = 4.0 * DELAY_SECONDS + 1.0;
/// How many times the server cannot be reached before it can be.
const DOWN_FOR: u32 = 2;
/// The private number of Bo's device.
const BO: u64 = 14;

/// What the check of coming back measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RejoinReport {
    /// How long Bo was away when he was cut off and the server could not be reached
    /// at first, in seconds.
    pub cut_off_for_s: f64,
    /// How long he was away when his connection died in silence, in seconds.
    pub silent_for_s: f64,
    /// How far from his place he came back, at worst, in metres.
    pub back_within_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Bo's seat at the table, and what brings him back to it.
struct Bo {
    rejoin: Rejoin,
    /// The connection he was last given, by the hub's number for it.
    peer: Arc<AtomicU64>,
    /// How many times more the server cannot be reached.
    down: Arc<AtomicU32>,
}

const BO_SITS: usize = 1;

impl Bo {
    fn peer(&self) -> PeerId {
        PeerId(self.peer.load(Ordering::Relaxed))
    }

    fn step(&mut self, table: &mut Table) {
        table.step();
        let seat = &mut table.seats[BO_SITS];
        self.rejoin.poll(&mut seat.client, 1.0 / super::RATE_HZ);
        seat.peer = self.peer();
    }

    fn run(&mut self, table: &mut Table, seconds: f64) {
        for _ in 0..(seconds * super::RATE_HZ) as u32 {
            self.step(table);
        }
    }

    fn until(
        &mut self,
        table: &mut Table,
        what: &str,
        seconds: f64,
        done: impl Fn(&Table) -> bool,
    ) -> Result<f64, String> {
        for frame in 0..(seconds * super::RATE_HZ) as u32 {
            self.step(table);
            if done(table) {
                return Ok(f64::from(frame + 1) / super::RATE_HZ);
            }
        }
        Err(format!(
            "{what} did not happen within {seconds} s; the session: {:?}",
            table.seats[BO_SITS].client.session()
        ))
    }
}

/// Whether Bo is in the world, welcomed as one who came back, with Ada in sight and
/// nobody else.
fn is_back(table: &Table) -> bool {
    let seat = &table.seats[BO_SITS];
    let session = seat.client.session();
    session.ended.is_none()
        && !session.is_coming_back()
        && session
            .welcome
            .as_ref()
            .is_some_and(|welcome| welcome.back && welcome.name == "Bo")
        && seat.activity() == Some(PlayerActivity::OnFoot)
        && table.everyone_sees(1)
}

/// Runs the session on the adapter `physics` makes and reports how it went, or says
/// what went wrong.
pub fn check_rejoin(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<RejoinReport, String> {
    let mut table = table(physics(), |_| {})?;
    table.sit_as("Ada", 11);
    table.sit_as("Bo", BO);
    let peer = Arc::new(AtomicU64::new(table.seats[BO_SITS].peer.0));
    let down = Arc::new(AtomicU32::new(0));
    let (hub, given, refuses) = (table.hub.clone(), peer.clone(), down.clone());
    let mut bo = Bo {
        rejoin: Rejoin::new(Box::new(move |_| {
            if refuses.load(Ordering::Relaxed) > 0 {
                refuses.fetch_sub(1, Ordering::Relaxed);
                return Reached::Down("nobody is there".to_owned());
            }
            let net = hub.join();
            given.store(net.id().0, Ordering::Relaxed);
            Reached::Here(Box::new(net))
        })),
        peer,
        down,
    };
    bo.rejoin.set_address("the bay");
    bo.until(&mut table, "both standing in the world", 30.0, |table| {
        table.everyone_sees(1)
    })?;

    let place = |table: &Table, seat: usize| {
        table.seats[seat]
            .own(&table.frame)
            .ok_or("a player does not know where they are")
    };

    // Bo walks off, away from Ada, is cut off, and the server is not there at first.
    let (ada_at, began_at) = (place(&table, 0)?, place(&table, BO_SITS)?);
    {
        let mut shared = lock(&table.seats[BO_SITS].shared);
        let (east, north) = (began_at.0 - ada_at.0, began_at.1 - ada_at.1);
        shared.input.heading_rad = east.atan2(north) as f32;
        shared.input.forward = 1.0;
    }
    bo.run(&mut table, 3.0);
    lock(&table.seats[BO_SITS].shared).input.forward = 0.0;
    bo.run(&mut table, 1.0);
    let was_at = place(&table, BO_SITS)?;
    expect(
        (was_at.0 - began_at.0).hypot(was_at.1 - began_at.1) > 4.0,
        || format!("Bo did not walk off: {was_at:?}"),
    )?;
    bo.down.store(DOWN_FOR, Ordering::Relaxed);
    let cut = bo.peer();
    table.hub.cut(cut);
    bo.run(&mut table, 0.5);
    let told = table.seats[BO_SITS].client.session().standing();
    expect(told.contains("Trying to join again"), || {
        format!("Bo was cut off and told {told:?}")
    })?;
    let cut_off_for_s = bo.until(&mut table, "Bo coming back", 30.0, is_back)?;
    bo.run(&mut table, 1.0);
    let after_cut = place(&table, BO_SITS)?;

    // The wire dies, and nobody is told.
    let cut = bo.peer();
    table.hub.fall_silent(cut);
    bo.run(&mut table, 1.0);
    expect(is_back(&table), || {
        "a wire silent for a second counts as lost".to_owned()
    })?;
    bo.until(&mut table, "Bo noticing the silence", 15.0, |table| {
        table.seats[BO_SITS].client.session().is_coming_back()
    })?;
    let silent_for_s = bo.until(&mut table, "Bo coming back again", 20.0, is_back)?;
    bo.run(&mut table, 1.0);
    let after_silence = place(&table, BO_SITS)?;
    let back_within_m = [after_cut, after_silence]
        .iter()
        .map(|at| (at.0 - was_at.0).hypot(at.1 - was_at.1))
        .fold(0.0, f64::max);
    expect(back_within_m < 0.5, || {
        format!("Bo came back {back_within_m:.1} m from where he was")
    })?;

    // Somebody else on Bo's device, while Bo is there, is another player.
    table.sit_as("Bo", BO);
    bo.until(
        &mut table,
        "a second player on the device",
        ANSWER_S,
        |table| {
            let name = |seat: usize| {
                let welcome = &table.seats[seat].client.session().welcome;
                welcome.as_ref().map(|welcome| welcome.name.clone())
            };
            name(2).as_deref() == Some("Bo 2") && name(BO_SITS).as_deref() == Some("Bo")
        },
    )?;
    table.leave(2);

    // Put out, Bo stays out.
    table
        .server
        .world_mut()
        .insert_resource(AdminRequests(vec![AdminRequest::Kick("Bo".to_owned())]));
    bo.run(&mut table, 5.0);
    let session = table.seats[BO_SITS].client.session();
    expect(
        session.refusal.is_some() && !session.is_coming_back() && !bo.rejoin.is_trying(),
        || format!("Bo was put out and tried again: {session:?}"),
    )?;
    Ok(RejoinReport {
        cut_off_for_s,
        silent_for_s,
        back_within_m,
        frames: table.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_is_cut_off_comes_back_by_themselves() {
        let report = check_rejoin(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        // Two tries that failed, a second and two apart, and one that did not.
        assert!((6.0..12.0).contains(&report.cut_off_for_s), "{report:?}");
        assert!(report.silent_for_s < 5.0, "{report:?}");
    }
}
