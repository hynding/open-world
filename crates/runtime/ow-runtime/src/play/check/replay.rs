//! The headless check for scripted scenarios and replays.

use super::{Coast, RATE_HZ, Session, expect};
use crate::play::{PlayServer, Recording, ReplayOutcome};
use crate::{Server, ServerPorts};
use ow_port_physics::PhysicsPort;
use ow_port_script::ScriptPort;
use ow_port_telemetry::{Severity, SpanId, TelemetryPort};
use ow_scenario::Scenario;
use ow_session::PlayerActivity;
use ow_weather::WeatherKind;
use std::sync::mpsc::{Sender, channel};

/// A scenario with a script: the script sets the hour, brings on a storm
/// twelve seconds in, decides two of the three steps and pays the player
/// as each is done. It is written for the Rhai adapter.
pub const STORM_RUN: &str = "\
scenario storm-run
title Before the storm
rule time.speed 60
script
fn start() {
    set_hour(15.0);
    say(\"A storm is coming. Walk north to the street.\");
}

fn tick(seconds) {
    if seconds >= 12 && weather() != \"a storm\" {
        set_weather(\"a storm\");
        log(\"the storm breaks\");
    }
}

fn on_the_move() {
    speed() > 2.0
}

fn storm_seen() {
    rain() > 5.0
}

fn step_done(number) {
    give_money(1000);
}

fn finished() {
    give(\"water\");
    say(\"Soaked, but you made it.\");
}
end script
step travel 10 | Walk north to the street.
step script on_the_move | Break into a run.
step script storm_seen | Wait for the storm to break.
";

/// What recording a scripted session and playing it back measured.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplayReport {
    /// How many ticks were recorded.
    pub ticks: u64,
    /// How many digests of the world the recording carries.
    pub digests: u64,
    /// The size of the recording as bytes.
    pub bytes: usize,
    /// The money the player ended with, in cents: the starting money
    /// and what the script paid.
    pub money_cents: i64,
    /// The hour of the local day at the end of the session.
    pub hour_at_end: f64,
    /// The number of ticks run when a replay of the recording with a few
    /// of its controls changed was found to differ.
    pub change_noticed_after: u64,
}

/// Passes on each warning and error that is logged, and nothing else.
struct Troubles(Sender<String>);

impl TelemetryPort for Troubles {
    fn log(&mut self, severity: Severity, subject: &str, message: &str) {
        if matches!(severity, Severity::Warning | Severity::Error) {
            // Nobody may be listening any more, and then nothing is missed.
            let _ = self.0.send(format!("{subject}: {message}"));
        }
    }
    fn gauge(&mut self, _name: &str, _value: f64) {}
    fn count(&mut self, _name: &str, _amount: u64) {}
    fn begin_span(&mut self, _name: &str) -> SpanId {
        SpanId(0)
    }
    fn end_span(&mut self, _span: SpanId) {}
    fn frame_mark(&mut self) {}
}

/// Plays a recording back on a fresh headless server and says what it
/// found. A warning on the way is a failure, unless it is that the worlds
/// differ: nobody is there to be told anything.
pub(super) fn replay(
    recording: &Recording,
    coast: &Coast,
    physics: Box<dyn PhysicsPort>,
    script: Box<dyn ScriptPort>,
) -> Result<ReplayOutcome, String> {
    let (outcome, troubles) = replay_and_listen(recording, coast, physics, script)?;
    // That it came to another world is warned of too, and is for the caller to judge.
    match troubles.first() {
        Some(trouble) if outcome.first_difference.is_none() => {
            Err(format!("the replay warned of this: {trouble}"))
        }
        _ => Ok(outcome),
    }
}

/// Plays a recording back as [`replay`] does, and gives each warning on the way beside what it
/// found: for play in which something is meant to go wrong, which then goes wrong again.
pub(super) fn replay_and_listen(
    recording: &Recording,
    coast: &Coast,
    physics: Box<dyn PhysicsPort>,
    script: Box<dyn ScriptPort>,
) -> Result<(ReplayOutcome, Vec<String>), String> {
    let mut ports = ServerPorts::null();
    ports.physics = physics;
    ports.script = script;
    ports.geodata = Box::new(coast.geodata());
    let (troubles, heard) = channel();
    ports.telemetry = Box::new(Troubles(troubles));
    let mut server = Server::new(ports, recording.tick_rate_hz);
    server.add_module(Box::new(PlayServer::replaying(recording, "", |_| ())?));
    for _ in 0..recording.ticks.len() {
        server.tick();
    }
    let outcome = (server.world().resource::<ReplayOutcome>())
        .cloned()
        .ok_or_else(|| "the replay left no outcome".to_owned())?;
    Ok((outcome, heard.try_iter().collect()))
}

/// Records a session of [`STORM_RUN`] in the made-up town on `physics`
/// with the scenario's script run by `script`, then plays the recording
/// back twice on fresh headless servers: the script must have done its
/// work, both replays must come to the same world as the recording at
/// every digest, and a replay with a second of its controls changed must
/// be found out.
pub fn check_replay(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
    script: impl Fn() -> Box<dyn ScriptPort>,
) -> Result<ReplayReport, String> {
    check_replay_of(STORM_RUN, physics, script)
}

/// [`check_replay`] with the scenario given as text, for a scripting
/// adapter whose language is not the one [`STORM_RUN`] is written in.
/// The scenario must have the steps of [`STORM_RUN`] and its script must
/// do what that one does, in the adapter's own language.
pub fn check_replay_of(
    scenario: &str,
    physics: impl Fn() -> Box<dyn PhysicsPort>,
    script: impl Fn() -> Box<dyn ScriptPort>,
) -> Result<ReplayReport, String> {
    use PlayerActivity::OnFoot;
    let scenario = Scenario::parse(scenario)
        .map_err(|error| format!("the scenario does not read: {error}"))?;
    let mut ports = ServerPorts::null();
    ports.physics = physics();
    ports.script = script();
    let mut session = Session::start_on(ports, Coast::with_town()?, |config| {
        config.scenario = scenario;
        config.record = true;
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the script starting", 0.5)?;
    let told = session.status();
    expect(told.prompt.starts_with("A storm is coming"), || {
        format!("the script's first line is not shown: {:?}", told.prompt)
    })?;
    let hour = (told.world_seconds / 3_600.0 - 118.5 / 15.0).rem_euclid(24.0);
    expect((hour - 15.0).abs() < 0.2, || {
        format!("the script set the hour to 15 and it is {hour:.2}")
    })?;

    // Walk north, then run, then stand and wait for the storm.
    session.set(|input| input.forward = 1.0);
    for _ in 0..(30.0 * RATE_HZ) as u32 {
        session.step()?;
        if session.status().scenario_step.0 >= 2 {
            break;
        }
    }
    // The script hears of a finished step on the tick after.
    session.run("the script paying", 0.1)?;
    let walked = session.status();
    expect(
        walked.scenario_step.0 >= 2 && walked.money_cents >= 26_000,
        || format!("walking ten metres should finish the first step and pay for it: {walked:?}"),
    )?;
    session.set(|input| input.sprint = true);
    session.run("running", 2.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.sprint = false;
        input.jump = true;
    });
    session.run("a jump", 0.3)?;
    session.set(|input| input.jump = false);
    let mut done = false;
    for _ in 0..(40.0 * RATE_HZ) as u32 {
        session.step()?;
        let status = session.status();
        if status.scenario_step.1 == 3 && status.scenario_step.0 == 0 {
            done = true;
            break;
        }
    }
    let end = session.status();
    expect(done, || format!("the scenario did not finish: {end:?}"))?;
    session.run("the script's last word", 0.5)?;
    let end = session.status();
    expect(
        end.weather.kind == WeatherKind::Storm && end.weather.rain_mm_h > 5.0,
        || format!("the script's storm did not come: {:?}", end.weather),
    )?;
    expect(end.money_cents == 28_000, || {
        format!(
            "the script should have paid $10 for each of three steps: {}",
            end.money_cents
        )
    })?;
    expect(end.prompt.starts_with("Soaked"), || {
        format!("the script's last line is not shown: {:?}", end.prompt)
    })?;
    session.set(|input| input.bag_presses += 1);
    session.run("opening the bag", 0.3)?;
    let bag = session.status();
    expect(bag.panel.iter().any(|line| line.contains("water")), || {
        format!(
            "the script's bottle of water is not in the bag: {:?}",
            bag.panel
        )
    })?;
    session.run("a little longer", 2.0)?;
    let hour_at_end = (session.status().world_seconds / 3_600.0 - 118.5 / 15.0).rem_euclid(24.0);

    let recording = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<Recording>())
        .cloned()
        .ok_or("the session kept no recording")?;
    expect(
        recording.ticks.len() as u32 == session.frames && recording.digests.len() >= 10,
        || {
            format!(
                "the recording has {} ticks and {} digests after {} frames",
                recording.ticks.len(),
                recording.digests.len(),
                session.frames
            )
        },
    )?;
    let bytes = recording.encode();
    let read = Recording::decode(&bytes)
        .map_err(|error| format!("the recording does not read back: {error}"))?;
    expect(read == recording, || {
        "the recording read back differs from the one written".to_owned()
    })?;

    let coast = Coast::with_town()?;
    for run in 1..=2 {
        let outcome = replay(&read, &coast, physics(), script())?;
        expect(outcome.matched(), || {
            format!("replay {run} did not match the recording: {outcome:?}")
        })?;
        expect(outcome.compared == recording.digests.len() as u64, || {
            format!(
                "replay {run} compared {} of {} digests",
                outcome.compared,
                recording.digests.len()
            )
        })?;
    }

    // The same recording with one second of walking turned round.
    let mut changed = read.clone();
    let from = changed.ticks.len() / 3;
    for tick in changed.ticks.iter_mut().skip(from).take(RATE_HZ as usize) {
        for (_, input) in tick.iter_mut() {
            if let Some(input) = input {
                input.forward = -1.0;
                input.right = 1.0;
            }
        }
    }
    let outcome = replay(&changed, &coast, physics(), script())?;
    let Some((change_noticed_after, _, _)) = outcome.first_difference else {
        return Err(format!(
            "a replay with changed controls still matched: {outcome:?}"
        ));
    };
    expect(change_noticed_after > from as u64, || {
        format!("the change at tick {from} was noticed at tick {change_noticed_after}")
    })?;

    Ok(ReplayReport {
        ticks: recording.ticks.len() as u64,
        digests: recording.digests.len() as u64,
        bytes: bytes.len(),
        money_cents: end.money_cents,
        hour_at_end,
        change_noticed_after,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;
    use ow_port_script::{ScriptCapabilities, ScriptError, ScriptHandle, ScriptHost, ScriptValue};

    /// A stand-in for a scripting engine: it does not read the script,
    /// it does what [`STORM_RUN`]'s script does, through the same host
    /// functions. The real engine is checked against the same scenario
    /// where its adapter lives.
    struct StormScript;

    impl ScriptPort for StormScript {
        fn capabilities(&self) -> ScriptCapabilities {
            ScriptCapabilities {
                adapter_name: "storm stand-in".to_owned(),
                language: "none".to_owned(),
                executes: true,
            }
        }

        fn load(&mut self, _name: &str, _source: &str) -> Result<ScriptHandle, ScriptError> {
            Ok(ScriptHandle(1))
        }

        fn unload(&mut self, _script: ScriptHandle) -> Result<(), ScriptError> {
            Ok(())
        }

        fn has_function(&self, _script: ScriptHandle, function: &str) -> bool {
            matches!(
                function,
                "start" | "tick" | "on_the_move" | "storm_seen" | "step_done" | "finished"
            )
        }

        fn call(
            &mut self,
            _script: ScriptHandle,
            function: &str,
            arguments: &[ScriptValue],
            host: &mut dyn ScriptHost,
            _operation_budget: u64,
        ) -> Result<ScriptValue, ScriptError> {
            use ScriptValue::{Bool, Float, Int, Text, Unit};
            let mut ask = |name: &str, with: &[ScriptValue]| {
                host.call_host(name, with).map_err(ScriptError::Runtime)
            };
            match function {
                "start" => {
                    ask("set_hour", &[Float(15.0)])?;
                    ask(
                        "say",
                        &[Text(
                            "A storm is coming. Walk north to the street.".to_owned(),
                        )],
                    )
                }
                "tick" => {
                    let late = matches!(arguments.first(), Some(Int(seconds)) if *seconds >= 12);
                    if late && ask("weather", &[])? != Text("a storm".to_owned()) {
                        ask("set_weather", &[Text("a storm".to_owned())])?;
                        ask("log", &[Text("the storm breaks".to_owned())])?;
                    }
                    Ok(Unit)
                }
                "on_the_move" => Ok(Bool(
                    matches!(ask("speed", &[])?, Float(speed) if speed > 2.0),
                )),
                "storm_seen" => Ok(Bool(matches!(ask("rain", &[])?, Float(rain) if rain > 5.0))),
                "step_done" => ask("give_money", &[Int(1_000)]),
                "finished" => {
                    ask("give", &[Text("water".to_owned())])?;
                    ask("say", &[Text("Soaked, but you made it.".to_owned())])
                }
                other => Err(ScriptError::UnknownFunction(other.to_owned())),
            }
        }
    }

    #[test]
    fn a_scripted_session_replays_to_the_same_world() {
        let report = check_replay(|| Box::new(NullPhysics::new()), || Box::new(StormScript))
            .expect("the session replays");
        assert_eq!(report.money_cents, 28_000);
        assert!(report.digests >= 10);
    }
}
