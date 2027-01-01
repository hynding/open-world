//! How the game and the device it runs on are doing: what each part of a frame takes, memory
//! and battery, and what is left behind when the game stops by itself.

use crate::settings::read_now;
use ow_port_platform::{DevicePort, FAULT_NAME, PlatformCapabilities, Vitals};
use ow_port_storage::StoragePort;
use ow_session::PlayerStatus;
use ow_speed::{Measured, Recent, SpeedRecord};
use std::fmt::Write;
use std::sync::Arc;

/// How often the device is asked how it is doing, in seconds.
const ASKED_EVERY_S: f64 = 1.0;
/// How often what the game does is left with the device, in seconds.
const NOTED_EVERY_S: f64 = 10.0;
/// The longest report that is read, in bytes. More was not written by this game.
const LONGEST_REPORT: usize = 64 * 1024;
/// What the player is told when they begin after the game stopped by itself.
const IT_STOPPED: &str = "The game stopped by itself last time. The menu has a report of it, which stays on this computer";
const NOT_MEASURED: &str = "Nothing was measured yet. Show the speed first, and play for a while";

/// All that is told of it.
#[cfg(test)]
pub(crate) const TOLD: [&str; 2] = [IT_STOPPED, NOT_MEASURED];

/// What the client knows of how things are, and what it was asked to do about them.
#[derive(Default)]
pub(crate) struct Health {
    device: Option<Box<dyn DevicePort>>,
    /// Which version of the program this is, for what is written down.
    version: String,
    /// How the device was when it was last asked.
    vitals: Vitals,
    /// How long ago that was, in seconds; nothing before the first time.
    asked_s: Option<f64>,
    noted_s: Option<f64>,
    /// What the steps of the world took in the last second, where they are made here.
    world: Arc<Recent>,
    /// Whether the speed is to be written down.
    asks: bool,
    /// Where the report of a stop is.
    store: Option<Box<dyn StoragePort>>,
    /// The report the last run left, if it stopped by itself.
    report: Option<String>,
    told: bool,
}

/// What of a session goes into a note and a record.
pub(crate) struct Session<'a> {
    /// What the player was last told of themselves.
    pub(crate) status: Option<&'a PlayerStatus>,
    /// Where they are, in degrees north and east.
    pub(crate) at_deg: Option<(f64, f64)>,
    /// What draws.
    pub(crate) drawn_by: &'a str,
    /// What it runs on.
    pub(crate) platform: &'a PlatformCapabilities,
    /// How long the game has run, in seconds.
    pub(crate) running_s: f64,
}

impl Session<'_> {
    fn machine(&self) -> String {
        let memory = self.platform.memory_bytes;
        let memory = memory.map_or(String::new(), |bytes| {
            format!(", {:.0} GB of memory", bytes as f64 / 1e9)
        });
        format!(
            "{}, {} threads{memory}, drawn by {}",
            self.platform.adapter_name, self.platform.worker_threads, self.drawn_by
        )
    }
}

impl Health {
    /// Asks the device from now on, and says which version this is.
    pub(crate) fn watch(&mut self, device: Box<dyn DevicePort>, version: &str) {
        self.device = Some(device);
        version.clone_into(&mut self.version);
    }

    /// Looks in a store for the report of a stop.
    pub(crate) fn look_for_report(&mut self, mut store: Box<dyn StoragePort>) {
        self.report = read_now(store.as_mut(), FAULT_NAME)
            .filter(|bytes| !bytes.is_empty() && bytes.len() <= LONGEST_REPORT)
            .and_then(|bytes| String::from_utf8(bytes).ok());
        self.store = Some(store);
    }

    /// How the device is doing.
    pub(crate) fn vitals(&self) -> &Vitals {
        &self.vitals
    }

    /// What the steps of the world took in the last second.
    pub(crate) fn world(&self) -> &Recent {
        &self.world
    }

    /// Takes in what the steps of the world took in the last second.
    pub(crate) fn know_world(&mut self, recent: Arc<Recent>) {
        self.world = recent;
    }

    /// What is to be told of the last stop, once.
    pub(crate) fn news(&mut self) -> Option<&'static str> {
        let is_due = self.report.is_some() && !self.told;
        self.told |= is_due;
        is_due.then_some(IT_STOPPED)
    }

    /// The report of the last stop, until the player has said what is to become of it.
    pub(crate) fn report(&self) -> Option<&str> {
        self.report.as_deref()
    }

    /// Forgets the report, here and in the store, and gives it back.
    pub(crate) fn take_report(&mut self) -> Option<String> {
        if let Some(store) = &mut self.store {
            store.write(FAULT_NAME, Vec::new());
            store.poll();
        }
        self.report.take()
    }

    /// Has the speed written down at the end of the frame.
    pub(crate) fn ask_to_write(&mut self) {
        self.asks = true;
    }

    /// Whether the speed is to be written down, asked once.
    pub(crate) fn is_asked_to_write(&mut self) -> bool {
        std::mem::take(&mut self.asks)
    }

    /// Asks the device how it is when it is time, and says whether it is time to leave a note
    /// with it.
    pub(crate) fn step(&mut self, real_seconds: f64) -> bool {
        let Some(device) = &mut self.device else {
            return false;
        };
        let is_due = |since: &mut Option<f64>, every_s: f64| {
            let now = since.map_or(every_s, |since_s| since_s + real_seconds.max(0.0));
            let is_due = now >= every_s;
            *since = Some(if is_due { 0.0 } else { now });
            is_due
        };
        if is_due(&mut self.asked_s, ASKED_EVERY_S) {
            self.vitals = device.vitals();
        }
        is_due(&mut self.noted_s, NOTED_EVERY_S)
    }

    /// Leaves with the device what the game does, for the case that it stops by itself.
    pub(crate) fn leave_note(&mut self, frame_ms: f64, session: &Session<'_>) {
        if let Some(device) = &mut self.device {
            device.note(&note(&self.vitals, frame_ms, session));
        }
    }

    /// The name and the text of a file that says how fast the game was, or why there is none.
    pub(crate) fn written(
        &self,
        halves: &[&Measured],
        session: &Session<'_>,
    ) -> Result<(String, String), &'static str> {
        if halves.iter().all(|half| half.spans.is_empty()) {
            return Err(NOT_MEASURED);
        }
        let record = SpeedRecord::new(&self.version, &session.machine(), "played", halves);
        let name = format!("speed-{:.0}.txt", session.running_s);
        let text = format!(
            "# How long the parts of a frame took, in milliseconds (ms), and how much there was\n\
             # of what (gauge): how often it was seen, the mean, what half, 95 and 99 in a hundred\n\
             # were no larger than, the largest, and the name.\n{}",
            record.to_text()
        );
        Ok((name, text))
    }
}

/// What the game does, for a report. Nothing in it says who plays.
fn note(vitals: &Vitals, frame_ms: f64, session: &Session<'_>) -> String {
    let mut text = format!("machine: {}\n", session.machine());
    let _ = writeln!(text, "running: {:.0} s", session.running_s);
    let _ = writeln!(text, "frame: {frame_ms:.1} ms");
    if let Some(bytes) = vitals.memory_used_bytes {
        let _ = writeln!(text, "memory: {:.0} MB", bytes as f64 / 1e6);
    }
    let _ = writeln!(text, "power: {}", vitals.power);
    match session.status {
        Some(status) => {
            let _ = writeln!(text, "doing: {:?}", status.activity);
            let _ = writeln!(text, "world time: {:.0}", status.world_seconds);
        }
        None => text.push_str("doing: looking from outside\n"),
    }
    if let Some((latitude, longitude)) = session.at_deg {
        let _ = writeln!(text, "at: {latitude:.5}, {longitude:.5}");
    }
    text
}

/// The name of the file a report is given to the player in: another one for each report, and
/// the same for the same.
pub(crate) fn report_name(report: &str) -> String {
    let hash = report
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("stop-report-{:08x}.txt", hash >> 32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::{MemoryStorage, NullDevice};
    use ow_port_platform::Power;

    fn platform() -> PlatformCapabilities {
        PlatformCapabilities {
            adapter_name: "a test".to_owned(),
            worker_threads: 4,
            memory_bytes: Some(16_000_000_000),
            local_files: true,
            touch: false,
            tilt: false,
            browser: false,
        }
    }

    fn session(platform: &PlatformCapabilities) -> Session<'_> {
        Session {
            status: None,
            at_deg: Some((34.0, -118.5)),
            drawn_by: "nothing",
            platform,
            running_s: 75.0,
        }
    }

    #[test]
    fn the_device_is_asked_every_second_and_told_what_the_game_does() {
        let device = NullDevice::new();
        let mut health = Health::default();
        health.watch(Box::new(device.clone()), "1");
        device.set(Vitals {
            memory_used_bytes: Some(900_000_000),
            power: Power::Battery { charge: 0.5 },
        });
        let platform = platform();
        assert!(health.step(0.1));
        health.leave_note(16.7, &session(&platform));
        assert_eq!(health.vitals().power.running_down(), Some(0.5));
        let noted = device.noted();
        for part in ["a test, 4 threads", "900 MB", "battery at 50%", "34.00000"] {
            assert!(noted.contains(part), "{part} in {noted}");
        }
        device.set(Vitals::default());
        assert!(!health.step(0.5));
        assert!(health.vitals().power.running_down().is_some());
        assert!(!health.step(0.6));
        assert_eq!(*health.vitals(), Vitals::default());
        assert!(health.step(9.0));
    }

    #[test]
    fn a_report_is_told_of_once_and_gone_when_it_was_taken() {
        let mut store = MemoryStorage::new();
        store.write(FAULT_NAME, b"stopped at: a line".to_vec());
        let mut health = Health::default();
        assert_eq!(health.news(), None);
        health.look_for_report(Box::new(store));
        assert_eq!(health.news(), Some(IT_STOPPED));
        assert_eq!(health.news(), None);
        let report = health.take_report().unwrap();
        assert_eq!(report, "stopped at: a line");
        assert_eq!(health.report(), None);
        let store = health.store.take().unwrap();
        health.look_for_report(store);
        assert_eq!(health.report(), None);
        assert!(ow_port_platform::is_plain_file_name(&report_name(&report)));
        assert_ne!(report_name(&report), report_name("another"));
    }

    #[test]
    fn what_was_measured_is_written_so_that_it_can_be_held_against_another() {
        let health = Health::default();
        let platform = platform();
        let nothing = Measured::default();
        assert!(health.written(&[&nothing], &session(&platform)).is_err());
        let mut measured = Measured::default();
        measured.span("game.frame", 5.0, 0.0);
        let (name, text) = health
            .written(&[&measured, &nothing], &session(&platform))
            .unwrap();
        assert_eq!(name, "speed-75.txt");
        let read = ow_speed::read_records(&text).unwrap();
        assert!((read[0].spans["game.frame"].half - 5.0).abs() < 0.11);
    }
}
