//! The headless check of mods.
//!
//! A mod puts a wall across the way north with something to use at it, and
//! brings an item and a rule of its own. Whoever joins is greeted by its
//! script, is held up by the wall once the ground under it is known, and
//! gets the item by using the place, with a sound that comes in a file. The
//! files have come by then, as they were. A second mod asks for nothing: what it
//! tries to change is refused, and it is stopped when it runs without end,
//! while the first goes on. A third builds on the first: it has other words at the wall,
//! hears from the script of the first that the wall was used, and shows a panel. What is
//! chosen there begins an event, which everybody near is told of and which ends by itself.
//! Then the recording is played back and must come
//! to the same world.

use super::replay::replay_and_listen;
use super::{Coast, Session, expect, lock};
use crate::play::{ModWatch, Recording};
use crate::{ModSound, ServerPorts};
use ow_mods::{Files, Mod};
use ow_port_physics::PhysicsPort;
use ow_port_script::ScriptPort;
use ow_session::PlayerActivity;
use std::sync::Arc;

/// How far north of the start the wall stands, and how thick it is, in
/// metres.
const WALL_NORTH_M: f64 = 9.0;
const WALL_THICK_M: f64 = 0.6;
/// How near the wall the middle of whoever is stopped by it may be, in
/// metres.
const HELD_OFF_M: std::ops::Range<f64> = 0.1..1.0;
/// How large its model is, in bytes: enough for some parts.
const MODEL_BYTES: usize = 20_000;
/// What the wall's mod pays whoever uses it, in cents.
const PAYS_CENTS: i64 = 1_234;

/// A mod that does what it says it does; the wall's place is filled in. Its
/// script is written for the Rhai adapter.
const WALL: &str = "\
mod check-wall
title Check wall
version 1.0
for 1
may players

rules
traffic.density 0
end rules

items
item token
name Token
mass 0.1
price 1
end items

file wall.glb
file gong.wav a gong

model wall
mesh wall.glb 0 0 0 1
piece box 0 1.5 0 30 3 0.6 0.8 0.5 0.3
end model
";
const WALL_SCRIPT: &str = "
script
fn joined() {
    keep(\"uses\", 0);
    say(\"Mind the wall.\");
}

fn used(place) {
    play_sound_at(place, \"gong.wav\", 20);
    raise(\"used\", place);
    keep(\"uses\", kept(\"uses\") + 1);
    if metres_to(place) < 3.0 && give(\"token\") {
        give_money(1234);
        say(\"Use \" + kept(\"uses\") + \" of the \" + place + \".\");
    }
}

fn used_item(item) {
    if take(item) { say(\"Spent.\"); }
}
end script
";

/// A mod that asks for nothing and tries everything.
const ROGUE: &str = "\
mod check-rogue
title Check rogue
version 1.0
for 1

script
fn joined() {
    give_money(1000000);
}

fn tick(seconds) {
    loop { }
}
end script
";

/// A mod that builds on the one with the wall.
const FAIR: &str = "\
mod check-fair
title Check fair
version 1.0
for 1
needs check-wall 1.0

change check-wall
use wall 2 touch the wall of the fair
end change

panel menu
title Fair
text ?
button open Open the fair
button shut Shut it
end panel

event opening
title Opening
about All are welcome.
lasts 2 seconds
near gate 50
end event

model gate
piece box 0 5 0 0.1 0.1 0.1 1 1 1
end model

script
fn heard(from, name, value) {
    set_words(\"menu\", \"text\", from + \" \" + name + \" \" + value);
    set_words(\"menu\", \"shut\", \"\");
    show_panel(\"menu\");
}

fn pressed(panel, button) {
    if panel == \"menu\" && button == \"open\" && begin_event(\"opening\") {
        show_board(\"The fair is open.\");
    }
}

fn event_ended(event) {
    if !going_on(event) { show_board(\"The fair is over.\"); }
}
end script
";

/// What the check of mods measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModsReport {
    /// How far from the wall of a mod the player was stopped, in metres;
    /// nothing on an adapter without solid walls.
    pub held_off_m: Option<f64>,
    /// How many digests of the replay were compared; none where scripts do
    /// not run.
    pub compared: u64,
}

fn mods(coast: &Coast) -> Result<Vec<Mod>, String> {
    let foot = coast.place(0.0, WALL_NORTH_M);
    let (lat, lon) = (
        foot.latitude_rad.to_degrees(),
        foot.longitude_rad.to_degrees(),
    );
    let wall = format!(
        "{WALL}place wall wall {lat:.8} {lon:.8} 0\nuse wall 2 touch the wall\n{WALL_SCRIPT}"
    );
    // Beside the wall, where the event is, and out of the way.
    let gate = coast.place(-20.0, WALL_NORTH_M);
    let (lat, lon) = (gate.latitude_deg(), gate.longitude_deg());
    let fair = format!("{FAIR}place gate gate {lat:.8} {lon:.8} 0\n");
    let mut mods = Vec::new();
    for (text, files) in [
        (fair.as_str(), Files::new()),
        (wall.as_str(), files()),
        (ROGUE, Files::new()),
    ] {
        let it = Mod::parse(text).and_then(|mut it| it.bring(files).map(|()| it));
        mods.push(it.map_err(|error| error.to_string())?);
    }
    Ok(mods)
}

/// The files of the wall. They only begin as what they are called: a server
/// looks no further into one.
fn files() -> Files {
    let noise = (0..MODEL_BYTES).map(|at| (at % 251) as u8);
    let model = b"glTF".iter().copied().chain(noise).collect();
    let sound = Arc::from(&b"RIFF\0\0\0\0WAVE"[..]);
    [
        ("wall.glb".to_owned(), model),
        ("gong.wav".to_owned(), sound),
    ]
    .into()
}

/// Plays with the two mods on the adapters given and reports what was
/// measured, or says what went wrong. What scripts do is checked where the
/// scripting adapter runs them, whose language has to be the one of Rhai.
pub fn check_mods(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
    script: impl Fn() -> Box<dyn ScriptPort>,
) -> Result<ModsReport, String> {
    let mut ports = ServerPorts::null();
    ports.physics = physics();
    ports.script = script();
    let can = ports.physics.capabilities();
    let solid = can.shape_casts && can.triangle_meshes;
    let runs = ports.script.capabilities().executes;
    let coast = Coast::new()?;
    let mods = mods(&coast)?;
    let mut session = Session::start_on(ports, coast, |config| {
        config.mods = mods;
        config.record = true;
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the script greeting", 0.5)?;
    let status = session.status();
    let had_cents = status.money_cents;
    expect(
        !runs || status.prompt == "Check wall: Mind the wall.",
        || format!("the greeting is not shown: {:?}", status.prompt),
    )?;
    {
        let shared = lock(&session.shared);
        let here = &shared.mods;
        expect(here.mods.len() == 3 && here.feet.len() == 2, || {
            format!("the client was told of {} mods", here.mods.len())
        })?;
        let things = here.mods.first().map(|it| &it.things);
        expect(things.is_some_and(|it| it.places.len() == 1), || {
            "the client was not told of the wall".to_owned()
        })?;
        // They are numbered as the mod names them, and kept by name.
        let sent = files();
        for (number, name) in (0..).zip(["wall.glb", "gong.wav"]) {
            expect(here.files.get(number) == sent.get(name), || {
                format!("{name} did not come as it was: {:?}", here.files.here())
            })?;
        }
    }

    session.set(|input| {
        input.heading_rad = 0.0;
        input.forward = 1.0;
    });
    let stopped = session.run("walking at the wall", 10.0)?;
    let off_m = WALL_NORTH_M - WALL_THICK_M * 0.5 - stopped.north_m;
    expect(!solid || HELD_OFF_M.contains(&off_m), || {
        format!("the wall of the mod did not hold the player: {off_m:.2} m from it")
    })?;
    let report = ModsReport {
        held_off_m: solid.then_some(off_m),
        compared: 0,
    };
    if !solid {
        // They walked through it: back to where it can be reached.
        session.set(|input| input.forward = -1.0);
        session.until("walking back", 20.0, |m| m.north_m < WALL_NORTH_M - 0.5)?;
    }
    session.set(|input| input.forward = 0.0);
    session.run("standing at the wall", 0.5)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("touch the wall of the fair"), || {
        format!("the wall cannot be used: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("using it", 0.5)?;
    if !runs {
        return Ok(report);
    }

    let status = session.status();
    expect(
        status.prompt == "Check wall: Use 1 of the wall."
            && status.money_cents == had_cents + PAYS_CENTS,
        || {
            format!(
                "the script did not do its work: {:?}, {} cents after {had_cents}",
                status.prompt, status.money_cents
            )
        },
    )?;
    let panel = [
        "Check fair: Fair",
        "check-wall used wall",
        "1 Open the fair",
        "0 Close",
    ];
    expect(status.panel == panel, || {
        format!(
            "the panel of the third mod is not shown: {:?}",
            status.panel
        )
    })?;
    session.set(|input| {
        input.choice = 1;
        input.choice_presses += 1;
    });
    session.run("opening the fair", 0.5)?;
    let status = session.status();
    expect(
        status.panel.is_empty()
            && status.prompt == "Check fair: Opening. All are welcome."
            && status.scenario_text == "The fair is open.",
        || {
            format!(
                "the event did not begin: {:?}, {:?}, {:?}",
                status.panel, status.prompt, status.scenario_text
            )
        },
    )?;
    session.run("waiting for the fair to end", 2.5)?;
    let status = session.status();
    expect(status.scenario_text == "The fair is over.", || {
        format!("the event did not end: {:?}", status.scenario_text)
    })?;

    let heard = lock(&session.shared).mod_sounds.clone();
    let gong = ModSound {
        file: 1,
        place: Some(0),
        within_m: 20.0,
    };
    expect(heard == [gong], || {
        format!("the sound of the script is not heard once: {heard:?}")
    })?;
    let server = session.simulation.server().ok_or("no server half")?;
    let watch = server.world().resource::<ModWatch>().cloned();
    let watch = watch.ok_or("the server keeps no account of its mods")?;
    expect(watch.stopped == ["check-rogue"], || {
        format!("only the mod that runs without end should be stopped: {watch:?}")
    })?;

    let recording = server.world().resource::<Recording>().cloned();
    let recording = recording.ok_or("the session kept no recording")?;
    let recording =
        Recording::decode(&recording.encode()).map_err(|error| format!("recording: {error}"))?;
    let (outcome, troubles) = replay_and_listen(&recording, &Coast::new()?, physics(), script())?;
    expect(outcome.matched() && outcome.compared > 0, || {
        format!("a recording with mods did not play back the same: {outcome:?}")
    })?;
    // The rogue one does in the replay what it did in play, and nothing else is amiss.
    let is_of_the_rogue = |trouble: &String| trouble.contains("check-rogue");
    expect(
        !troubles.is_empty() && troubles.iter().all(is_of_the_rogue),
        || format!("the replay should warn of the rogue mod alone: {troubles:?}"),
    )?;
    Ok(ModsReport {
        compared: outcome.compared,
        ..report
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::{PlayConfig, PlayServer};
    use ow_mods::{MOST_TIMES, allowed_rules};
    use ow_null::{NullPhysics, NullScript};
    use ow_rules::RuleSet;

    #[test]
    fn a_mod_puts_a_thing_in_the_world_that_can_be_used() {
        check_mods(
            || Box::new(NullPhysics::new()),
            || Box::new(NullScript::new()),
        )
        .unwrap();
    }

    /// Every rule at one of the ends of what a mod may set, chance saying
    /// which, a few times over. The world may be a strange one and must go on.
    #[test]
    fn no_rules_a_mod_may_set_stop_the_world() {
        let start = ow_geo::Geodetic::new(0.0, 0.0, 0.0);
        let usual = PlayServer::new(PlayConfig::free_play(start, 0.0)).rules_in_force();
        for seed in 0..6 {
            let mut random = ow_math::SeededRng::new(seed);
            let mut asked = RuleSet::new();
            for (name, was) in usual.iter() {
                let ends = if was == 0.0 {
                    [0.0, -1.0, 1.0]
                } else {
                    [0.0, was * MOST_TIMES, was / MOST_TIMES]
                };
                let which = (random.next_f64() * 3.0) as usize;
                // Some of them in one run, nearly all in another.
                if random.next_f64() < [0.05, 0.3, 1.0][seed as usize % 3] {
                    asked.set(name, ends[which]).unwrap();
                }
            }
            let (rules, _) = allowed_rules(&asked, &usual);
            let coast = Coast::with_town().unwrap();
            let physics = Box::new(NullPhysics::new());
            let mut session =
                Session::start(physics, coast, |config| config.rules = rules).unwrap();
            session.set(|input| input.forward = 1.0);
            for _ in 0..200 {
                session.step().unwrap();
            }
        }
    }
}
