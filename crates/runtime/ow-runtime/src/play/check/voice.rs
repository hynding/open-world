//! The headless check of players speaking to each other.
//!
//! One server on a slow and lossy in-process network and three players
//! with microphones that hear a tone. One speaks: those beside them hear
//! it soon and nearly whole, under the right name, and the speaker does
//! not hear themselves. One listener mutes the speaker and then blocks
//! them, and hears nothing; one walks out of the voice's reach and hears
//! nothing until they are back. A flood of speech is cut down to size, and
//! someone who never said hello is not passed on at all.
//!
//! A second check has two servers sharing the map. Whoever speaks near the
//! edge is heard on the other side of it, can be muted and blocked from
//! there, and is still heard after walking over. A frame that comes without
//! the servers' key is not passed on.

use super::handover::{BEN, CROSSER, CY, Pair, pair_on};
use super::together::{DELAY_SECONDS, Table, table};
use super::{Coast, expect};
use crate::play::{VoiceChat, VoiceMode};
use crate::{ClientContext, ClientModule};
use ow_null::FedMicrophone;
use ow_port_net::{Delivery, NetPort};
use ow_port_physics::PhysicsPort;
use ow_port_voice::{VOICE_FRAME_SECONDS, VOICE_RATE_HZ};
use ow_session::{NetId, Speech, SpeechAcross};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// How far voices carry in the check, in metres.
const RANGE_M: f64 = 15.0;
/// How long each thing said lasts, in seconds.
const SPEAKS_S: f64 = 3.0;
/// How long to wait for the last of it to arrive and fade, in seconds.
const SETTLES_S: f64 = 1.5;
/// How long a line typed to the server takes to be answered, in seconds.
const ANSWER_S: f64 = 4.0 * DELAY_SECONDS + 1.0;
/// How many frames of speech are sent at once in the flood.
const FLOOD: u32 = 1_000;
/// How far voices carry in the check of two servers, in metres: from one
/// server's start to the other's and some way on.
const ACROSS_RANGE_M: f64 = 60.0;

/// What the check of voices measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoiceReport {
    /// How long after one player began to speak the next heard them, in
    /// seconds.
    pub heard_after_s: f64,
    /// How much of what was said was played to the listener, as a share of
    /// one: what was lost on the way is made up.
    pub heard_share: f64,
    /// How far apart two players were when one was no longer heard, in
    /// metres.
    pub out_of_reach_m: f64,
    /// How many of a thousand frames sent at once were passed on.
    pub flood_passed_on: u64,
    /// How many frames the session took.
    pub frames: u32,
}

/// What passes between the check and a player's voice.
#[derive(Default)]
pub(super) struct Said {
    pub(super) talk: bool,
    pub(super) sent: u32,
    pub(super) heard: u64,
    /// Those of them that were made up in place of what never came.
    pub(super) made_up: u64,
    /// Who is heard speaking now, by name.
    pub(super) speaking: Vec<String>,
    /// How far the tone has got, in samples.
    at: u64,
}

struct Talker {
    chat: VoiceChat,
    microphone: FedMicrophone,
    said: Arc<Mutex<Said>>,
}

pub(super) fn lock(said: &Mutex<Said>) -> MutexGuard<'_, Said> {
    said.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ClientModule for Talker {
    fn name(&self) -> &str {
        "talker"
    }

    fn frame(&mut self, context: &mut ClientContext<'_>) {
        let mut said = lock(&self.said);
        let samples = (context.elapsed_seconds * f64::from(VOICE_RATE_HZ)).round() as u64;
        let tone: Vec<f32> = (said.at..said.at + samples)
            .map(|at| (at as f32 / VOICE_RATE_HZ as f32 * 1_382.0).sin() * 0.3)
            .collect();
        said.at += samples;
        self.microphone.speak(&tone);
        self.chat.frame(context, said.talk);
        said.sent = self.chat.frames_sent();
        said.heard = self.chat.frames_heard();
        said.made_up = self.chat.frames_made_up();
        said.speaking = self
            .chat
            .speaking()
            .filter_map(|who| context.session.roster.name_of(who))
            .map(str::to_owned)
            .collect();
    }
}

/// Gives the player in the last seat a voice.
pub(super) fn give_voice(table: &mut Table) -> Arc<Mutex<Said>> {
    let said = Arc::new(Mutex::new(Said::default()));
    if let Some(seat) = table.seats.last_mut() {
        let microphone = FedMicrophone::new();
        seat.client.ports_mut().microphone = Box::new(microphone.clone());
        seat.client.add_module(Box::new(Talker {
            chat: VoiceChat::new(VoiceMode::Hold),
            microphone,
            said: Arc::clone(&said),
        }));
    }
    said
}

/// Has one player speak for a while, and says how many frames were sent
/// and how many each player was played.
fn speaks(table: &mut Table, voices: &[Arc<Mutex<Said>>], speaker: usize) -> (u64, Vec<u64>) {
    let sent = lock(&voices[speaker]).sent;
    let before: Vec<u64> = voices.iter().map(|said| lock(said).heard).collect();
    lock(&voices[speaker]).talk = true;
    table.run(SPEAKS_S);
    lock(&voices[speaker]).talk = false;
    table.run(SETTLES_S);
    let heard = voices
        .iter()
        .zip(before)
        .map(|(said, before)| lock(said).heard - before)
        .collect();
    (u64::from(lock(&voices[speaker]).sent - sent), heard)
}

/// How far apart two players are where the server has them, in metres.
fn apart_m(table: &Table, one: usize, other: usize) -> Option<f64> {
    let eyes = table.server.world().resource::<crate::Eyes>()?;
    let place = |seat: usize| eyes.of(table.seats.get(seat)?.peer);
    Some((place(one)? - place(other)?).length())
}

/// Runs the session and reports how it went, or says what went wrong.
pub fn check_voice(physics: Box<dyn PhysicsPort>) -> Result<VoiceReport, String> {
    let mut table = table(physics, |config| {
        let _ = config.rules.set("voice.range_m", RANGE_M);
    })?;
    let mut voices = Vec::new();
    for (name, token) in [("Ann", 21), ("Ben", 22), ("Cat", 23)] {
        table.sit_as(name, token);
        voices.push(give_voice(&mut table));
    }
    table.until("three standing in the world", 40.0, |table| {
        table.everyone_sees(2)
    })?;
    table.run(1.0);

    // Ann speaks, and both others hear her, by name; she does not.
    lock(&voices[0]).talk = true;
    let ears = Arc::clone(&voices[1]);
    let heard_after_s = table.until("Ben hearing Ann", ANSWER_S, |_| lock(&ears).heard > 0)?;
    expect(lock(&ears).speaking == ["Ann"], || {
        format!("Ben hears {:?} speak, not Ann", lock(&ears).speaking)
    })?;
    lock(&voices[0]).talk = false;
    table.run(SETTLES_S);
    expect(lock(&ears).speaking.is_empty(), || {
        "Ann is still marked as speaking after she stopped".to_owned()
    })?;
    let (sent, heard) = speaks(&mut table, &voices, 0);
    let most = (SPEAKS_S / VOICE_FRAME_SECONDS) as u64;
    expect(sent >= most * 9 / 10 && sent <= most * 12 / 10, || {
        format!("{sent} frames were sent of {SPEAKS_S} s of speech")
    })?;
    let heard_share = heard[1].min(heard[2]) as f64 / sent as f64;
    expect(heard[0] == 0 && (0.9..=1.1).contains(&heard_share), || {
        format!("of {sent} frames Ann sent, she, Ben and Cat were played {heard:?}")
    })?;

    // Ben mutes her, then hears her again, then blocks her: neither hears
    // the other, and Cat hears both.
    let silent = |table: &mut Table, speaker: usize, deaf: usize| {
        let (sent, heard) = speaks(table, &voices, speaker);
        let other = 3 - speaker - deaf;
        expect(heard[deaf] == 0 && heard[other] * 10 >= sent * 9, || {
            format!("player {speaker} spoke to be unheard by {deaf}: {heard:?} of {sent} played")
        })
    };
    table.seats[1].say("/mute ann");
    table.run(ANSWER_S);
    silent(&mut table, 0, 1)?;
    table.seats[1].say("/unmute ann");
    table.run(ANSWER_S);
    let (_, heard) = speaks(&mut table, &voices, 0);
    expect(heard[1] > 0, || "Ben does not hear Ann again".to_owned())?;
    table.seats[1].say("/block ann");
    table.run(ANSWER_S);
    silent(&mut table, 0, 1)?;
    silent(&mut table, 1, 0)?;
    table.seats[1].say("/unblock ann");
    table.run(ANSWER_S);

    // Cat walks off until Ann's voice does not carry to her, and back.
    walk(&table, 2, 1.0);
    table.until("Cat walking out of reach", 40.0, |table| {
        apart_m(table, 0, 2).is_some_and(|apart_m| apart_m > RANGE_M + 1.0)
    })?;
    walk(&table, 2, 0.0);
    table.run(1.0);
    let out_of_reach_m = apart_m(&table, 0, 2).ok_or("Cat is nowhere")?;
    silent(&mut table, 0, 2)?;
    walk(&table, 2, -1.0);
    table.until("Cat walking back", 40.0, |table| {
        apart_m(table, 0, 2).is_some_and(|apart_m| apart_m < RANGE_M - 3.0)
    })?;
    walk(&table, 2, 0.0);
    table.run(1.0);
    let (_, heard) = speaks(&mut table, &voices, 0);
    expect(heard[2] > 0, || {
        "Cat does not hear Ann from nearby again".to_owned()
    })?;

    // A client that sends a thousand frames at once is not passed on whole,
    // and neither is anyone who never said hello. Whoever is spoken for,
    // the server says who it was.
    let flood = |table: &mut Table, seat: usize| {
        let before = lock(&voices[1]).heard;
        for sequence in 0..FLOOD {
            let speech = Speech {
                speaker: NetId(1),
                sequence: 1_000_000 + sequence,
                format: 1,
                packed: vec![0x55; 480],
                again: Vec::new(),
            };
            let _ = table.seats[seat]
                .client
                .ports_mut()
                .net
                .broadcast(Delivery::Unreliable, speech.encode());
        }
        table.run(SETTLES_S);
        lock(&voices[1]).heard - before
    };
    let flood_passed_on = flood(&mut table, 0);
    expect((1..=60).contains(&flood_passed_on), || {
        format!("{flood_passed_on} of {FLOOD} frames sent at once were played")
    })?;
    table.sit_silent();
    table.run(1.0);
    let stranger = flood(&mut table, 3);
    expect(stranger == 0, || {
        format!("{stranger} frames of someone who never joined were played")
    })?;
    Ok(VoiceReport {
        heard_after_s,
        heard_share,
        out_of_reach_m,
        flood_passed_on,
        frames: table.frames,
    })
}

/// Has a player walk forward (1), back (-1) or not at all (0).
fn walk(table: &Table, seat: usize, forward: f32) {
    super::lock(&table.seats[seat].shared).input.forward = forward;
}

/// What the check of voices over an edge between servers measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoiceAcrossReport {
    /// How long after a player on one server began to speak a player on the
    /// other heard them, in seconds.
    pub heard_after_s: f64,
    /// How much of what was said was played on the other server, as a share
    /// of one.
    pub heard_share: f64,
    /// The same, after the speaker walked over to that server.
    pub heard_share_after_crossing: f64,
}

/// Has one player on a pair of servers speak for a while, and says how many
/// frames were sent and how many each player was played.
fn speaks_on(pair: &mut Pair, voices: &[Arc<Mutex<Said>>], speaker: usize) -> (u64, Vec<u64>) {
    let sent = lock(&voices[speaker]).sent;
    let before: Vec<u64> = voices.iter().map(|said| lock(said).heard).collect();
    lock(&voices[speaker]).talk = true;
    pair.run(SPEAKS_S);
    lock(&voices[speaker]).talk = false;
    pair.run(SETTLES_S);
    let heard = voices
        .iter()
        .zip(before)
        .map(|(said, before)| lock(said).heard - before)
        .collect();
    (u64::from(lock(&voices[speaker]).sent - sent), heard)
}

/// Runs two servers with players speaking over the edge between them, and
/// reports how it went, or says what went wrong.
pub fn check_voice_across(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<VoiceAcrossReport, String> {
    let (mut pair, _) = pair_on(&Coast::new()?, physics, |config| {
        let _ = config.rules.set("voice.range_m", ACROSS_RANGE_M);
    })?;
    // Ada and Cy are on the first server and Ben is on the second.
    let mut voices = Vec::new();
    for (server, name, token) in [(0, "Ada", CROSSER), (0, "Cy", CY), (1, "Ben", BEN)] {
        pair.servers[server].sit_as(name, token);
        voices.push(give_voice(&mut pair.servers[server]));
    }
    let (ada, cy, ben) = (0, 1, 2);
    pair.until("everyone seeing over the edge", 30.0, |pair| {
        pair.servers[0].everyone_sees(2) && pair.servers[1].everyone_sees(2)
    })?;
    pair.run(1.0);

    lock(&voices[ada]).talk = true;
    let ears = Arc::clone(&voices[ben]);
    let heard_after_s = pair.until("Ben hearing Ada over the edge", ANSWER_S, |_| {
        lock(&ears).heard > 0
    })?;
    expect(lock(&ears).speaking == ["Ada"], || {
        format!("Ben hears {:?} speak, not Ada", lock(&ears).speaking)
    })?;
    lock(&voices[ada]).talk = false;
    pair.run(SETTLES_S);
    let (sent, heard) = speaks_on(&mut pair, &voices, ada);
    let heard_share = heard[ben] as f64 / sent as f64;
    expect(
        heard[ada] == 0 && heard[cy] * 10 >= sent * 9 && (0.9..=1.1).contains(&heard_share),
        || format!("of {sent} frames Ada sent, she, Cy and Ben were played {heard:?}"),
    )?;

    // Ben mutes her, and then blocks her, by the name he heard her under.
    let says = |pair: &mut Pair, words: &str| {
        pair.servers[1].seats[0].say(words);
        pair.run(ANSWER_S);
    };
    let unheard = |pair: &mut Pair, speaker: usize, deaf: usize| {
        let (sent, heard) = speaks_on(pair, &voices, speaker);
        expect(heard[deaf] == 0 && heard[cy] * 10 >= sent * 9, || {
            format!("player {speaker} spoke to be unheard by {deaf}: {heard:?} of {sent} played")
        })
    };
    says(&mut pair, "/mute ada");
    unheard(&mut pair, ada, ben)?;
    says(&mut pair, "/unmute ada");
    says(&mut pair, "/block ada");
    unheard(&mut pair, ada, ben)?;
    unheard(&mut pair, ben, ada)?;
    says(&mut pair, "/unblock ada");

    // Nobody without the servers' key speaks for a neighbour.
    let figure = pair.servers[1]
        .server
        .world()
        .resource::<crate::Handovers>()
        .and_then(|handovers| handovers.known_as.keys().next().cloned())
        .ok_or("the second server knows nobody on the first")?;
    let at = pair.servers[1]
        .server
        .world()
        .resource::<crate::Eyes>()
        .and_then(|eyes| eyes.of(pair.servers[1].seats[0].peer))
        .ok_or("Ben is nowhere")?;
    let mut stranger = pair.servers[1].hub.join();
    let before = lock(&voices[ben]).heard;
    for sequence in 0..50 {
        let forged = SpeechAcross {
            from: figure.0.clone(),
            token: 5,
            blocked: Vec::new(),
            at,
            speech: Speech {
                speaker: figure.1,
                sequence,
                format: 1,
                packed: vec![0x55; 480],
                again: Vec::new(),
            },
        };
        let _ = stranger.broadcast(Delivery::Unreliable, forged.encode(1));
        let _ = stranger.poll();
        pair.step();
    }
    pair.run(SETTLES_S);
    let forged = lock(&voices[ben]).heard - before;
    expect(forged == 0, || {
        format!("{forged} frames without the servers' key were played")
    })?;

    // Ada mutes Ben and walks over. She is heard there as anyone else is, and
    // still does not hear him.
    pair.servers[0].seats[0].say("/mute ben");
    pair.run(ANSWER_S);
    pair.cross(1, std::f32::consts::FRAC_PI_2)?;
    pair.set_heading(std::f32::consts::FRAC_PI_2, 0.0);
    pair.run(SETTLES_S);
    let (sent, heard) = speaks_on(&mut pair, &voices, ada);
    let after = heard[ben] as f64 / sent as f64;
    expect(
        heard[ada] == 0 && heard[cy] * 10 >= sent * 9 && (0.9..=1.1).contains(&after),
        || format!("after crossing, of {sent} frames of Ada's she, Cy and Ben had {heard:?}"),
    )?;
    let (sent, heard) = speaks_on(&mut pair, &voices, ben);
    expect(heard[ada] == 0 && heard[cy] * 10 >= sent * 9, || {
        format!("muted before Ada crossed, Ben was still heard: {heard:?} of {sent}")
    })?;
    Ok(VoiceAcrossReport {
        heard_after_s,
        heard_share,
        heard_share_after_crossing: after,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn those_nearby_hear_who_speaks_and_nobody_else_does() {
        let report = check_voice(Box::new(NullPhysics::new())).unwrap();
        assert!(report.heard_after_s < 0.6, "{report:?}");
    }

    #[test]
    fn voices_carry_over_the_edge_between_two_servers() {
        let report = check_voice_across(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.heard_after_s < 0.8, "{report:?}");
    }
}
