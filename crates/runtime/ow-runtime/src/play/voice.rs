//! Speaking to the players nearby, and hearing them.
//!
//! [`VoiceChat`] takes what the microphone hears while the player talks,
//! packs it and sends it a frame at a time, and plays what others say where
//! they stand. Frames arrive unevenly over a network, so each speaker's are
//! held for a moment before they are played, put in order, and made up
//! where one was lost.

use super::echo::EchoPath;
use crate::{ClientContext, VoiceRules};
use ow_math::DVec3;
use ow_port_audio::{AudioBus, AudioPort, PlayDesc, VoiceHandle};
use ow_port_net::Delivery;
use ow_port_telemetry::Severity;
use ow_port_voice::{
    MicrophoneState, VOICE_FRAME_SAMPLES, VOICE_FRAME_SECONDS, VOICE_RATE_HZ, VoiceCodecPort,
    VoiceDecoder, VoiceEncoder,
};
use ow_rules::RuleSet;
use ow_session::{Arrivals, NetId, SPEECH_AGAIN, Snapshot, Speech};
use std::collections::{BTreeMap, VecDeque};

/// How long the microphone stays open once the player has stopped talking,
/// in seconds: some take a moment to open, which would cut off the start
/// of an answer.
const MICROPHONE_KEPT_S: f64 = 20.0;
/// How long after the player lets go of the talk key they are still sent,
/// in seconds, so that a last word is not cut off.
const TALK_TAIL_S: f64 = 0.2;
/// How long after the last loud frame an open microphone is still sent, in
/// seconds.
const OPEN_TAIL_S: f64 = 0.5;
/// The quietest an open microphone's frame can be and be taken for speech,
/// as a root mean square of samples from -1 to 1.
const SPEECH_LEAST: f32 = 0.006;
/// How many times louder than the room speech is.
const SPEECH_OVER_ROOM: f32 = 3.0;
/// How much of the way the measure of a room's noise rises toward each
/// louder frame.
const ROOM_RISES: f32 = 0.005;
/// The most sound waiting to be sent, in samples: a second. More than that
/// has piled up while nothing ran, and the older part is let go.
const UNSENT_MOST: usize = VOICE_RATE_HZ as usize;

/// How many of a speaker's frames are held before the first is played: at least,
/// and at most when they arrive unevenly.
const HELD_AT_FIRST: usize = 4;
const HELD_AT_MOST: usize = 25;
/// How many frames are held over those that are usually late: one that is lost
/// comes again with the second after it.
const HELD_FOR_LOST: usize = SPEECH_AGAIN as usize;
/// After how many frames played it is seen whether too many are held.
const SEEN_AFTER: u32 = 50;
/// How many frames over what is held at first are let wait before the
/// oldest are skipped, so that a speaker is never heard long after they
/// spoke.
const HELD_OVER: usize = 11;
/// How much sound is kept in hand for the device to play, in seconds, at
/// least and at most. Between them it is one and a half frames of the
/// client's own.
const AHEAD_S: (f64, f64) = (0.06, 0.25);
/// How far a frame's number may be from the one expected before it is taken
/// for a new beginning, in frames.
const NEW_BEGINNING: u32 = 250;
/// The most frames in a row that are made up; a longer gap is skipped.
const MADE_UP_MOST: u32 = 5;
/// How long a speaker is silent before their stream is closed, in seconds.
const SILENT_S: f64 = 2.0;
/// How long after a speaker's last frame they still count as speaking, in
/// seconds.
const STILL_SPEAKING_S: f64 = 0.3;
/// How far from a voice it is as loud as it was spoken, in metres.
const VOICE_REFERENCE_M: f32 = 3.0;
/// How far above a person's feet their mouth is, in metres.
const MOUTH_M: f64 = 1.6;

/// When the player is sent to the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoiceMode {
    /// Never, and nobody is heard either.
    Off,
    /// While the talk key is held.
    #[default]
    Hold,
    /// Whenever they speak.
    Open,
}

impl VoiceMode {
    /// The mode named `off`, `hold` or `open`.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "off" => Some(Self::Off),
            "hold" => Some(Self::Hold),
            "open" => Some(Self::Open),
            _ => None,
        }
    }
}

/// Tells speech from the noise of a room.
#[derive(Debug, Clone, Copy)]
struct Gate {
    room: f32,
}

impl Gate {
    fn is_speech(&mut self, frame: &[f32]) -> bool {
        let power = frame.iter().map(|sample| sample * sample).sum::<f32>();
        let level = (power / frame.len().max(1) as f32).sqrt();
        self.room = if level < self.room {
            level
        } else {
            self.room + (level - self.room) * ROOM_RISES
        };
        level > SPEECH_LEAST && level > self.room * SPEECH_OVER_ROOM
    }
}

/// One person heard speaking.
struct Speaker {
    decoder: Box<dyn VoiceDecoder>,
    stream: VoiceHandle,
    /// Frames that have come and are not yet played, by number.
    held: BTreeMap<u32, Vec<u8>>,
    /// The number of the frame to be played next. `None` until the first.
    next: Option<u32>,
    /// Whether frames are being played, not gathered.
    playing: bool,
    /// How many frames were made up.
    made_up: u64,
    /// Seconds since the last frame came.
    silent_s: f64,
    /// Where they were last seen, in Earth-centred metres.
    at: DVec3,
    /// How long this has been a speaker, in seconds.
    now_s: f64,
    /// How unevenly their frames arrive.
    arrivals: Arrivals,
    /// The fewest frames that were held after one was played, of so many played.
    spare: (usize, u32),
}

impl Speaker {
    fn take(&mut self, speech: &Speech) {
        if self.silent_s > STILL_SPEAKING_S {
            // Between two things said no frames are counted.
            self.arrivals.begin_again();
        }
        self.silent_s = 0.0;
        let sent_s = f64::from(speech.sequence) * VOICE_FRAME_SECONDS;
        self.arrivals.came(self.now_s, sent_s);
        self.hold(speech.sequence, &speech.packed);
        if !speech.again.is_empty() {
            let earlier = speech.sequence.wrapping_sub(SPEECH_AGAIN);
            // What was said before this began to be heard is over.
            let is_after = |first: u32| (earlier.wrapping_sub(first) as i32) >= 0;
            if self.next.is_some_and(is_after) {
                self.hold(earlier, &speech.again);
            }
        }
    }

    /// Keeps one frame until its moment comes, unless that is past.
    fn hold(&mut self, sequence: u32, packed: &[u8]) {
        if let Some(next) = self.next {
            let ahead = sequence.wrapping_sub(next) as i32;
            if ahead.unsigned_abs() > NEW_BEGINNING {
                self.held.clear();
                self.next = None;
                self.playing = false;
            } else if ahead < 0 {
                // Its moment has gone by.
                return;
            }
        }
        self.held
            .entry(sequence)
            .or_insert_with(|| packed.to_vec());
    }

    /// How many frames to hold before playing, so that nearly all are in time.
    fn holds(&self, elapsed_seconds: f64) -> usize {
        let late = (self.arrivals.spread_s() / VOICE_FRAME_SECONDS).ceil() as usize;
        let own =
            (elapsed_seconds.min(AHEAD_S.1) * 1.5 / VOICE_FRAME_SECONDS).ceil() as usize;
        HELD_AT_FIRST
            .max(late + HELD_FOR_LOST)
            .min(HELD_AT_MOST)
            .max(own)
    }

    /// The next frame to play: its bytes, or `None` for one that is lost.
    fn next_frame(&mut self) -> Option<Option<Vec<u8>>> {
        let first = *self.held.keys().next()?;
        let next = self
            .next
            .filter(|next| first.wrapping_sub(*next) <= MADE_UP_MOST)
            .unwrap_or(first);
        self.next = Some(next.wrapping_add(1));
        Some(self.held.remove(&next))
    }

    /// Plays what is due, and says how many frames that was.
    fn play(&mut self, audio: &mut dyn AudioPort, elapsed_seconds: f64) -> u64 {
        let mut played = 0;
        let at_first = self.holds(elapsed_seconds);
        if !self.playing {
            // The end of what someone said is played however short it is.
            if self.held.len() < at_first && self.silent_s < STILL_SPEAKING_S {
                return played;
            }
            self.playing = !self.held.is_empty();
            // Whatever is missing before the first held was never waited for.
            self.next = self.held.keys().next().copied().or(self.next);
        }
        while self.held.len() > at_first + HELD_OVER {
            self.held.pop_first();
            self.next = self.held.keys().next().copied();
        }
        let ahead_s = (elapsed_seconds * 1.5).clamp(AHEAD_S.0, AHEAD_S.1);
        let Ok(mut waiting_s) = audio.stream_waiting_seconds(self.stream) else {
            return played;
        };
        while waiting_s < ahead_s {
            let Some(packed) = self.next_frame() else {
                // Nothing left: gather again before playing on.
                self.playing = false;
                return played;
            };
            self.made_up += u64::from(packed.is_none());
            self.spare = (self.spare.0.min(self.held.len()), self.spare.1 + 1);
            if self.spare.1 >= SEEN_AFTER {
                // Even the latest were in good time: one is left out, so that
                // what is heard is not older than it need be.
                if self.spare.0 > at_first
                    && let Some((first, _)) = self.held.pop_first()
                {
                    self.next = Some(first.wrapping_add(1));
                }
                self.spare = (usize::MAX, 0);
            }
            let samples = self
                .decoder
                .decode(packed.as_deref())
                .or_else(|_| self.decoder.decode(None));
            if let Ok(samples) = samples {
                let _ = audio.feed_stream(self.stream, &samples);
            }
            played += 1;
            waiting_s += VOICE_FRAME_SECONDS;
        }
        played
    }
}

/// Plays what others say.
#[derive(Default)]
struct Listening {
    speakers: BTreeMap<NetId, Speaker>,
    /// The forms of speech that came and could not be read, each told once.
    unread: Vec<u8>,
    /// How many frames have been played.
    played: u64,
    /// How many of them were made up.
    made_up: u64,
}

impl Listening {
    /// Takes in the frames that came and plays what is due. Returns
    /// anything the log should be told.
    fn listen(
        &mut self,
        audio: &mut dyn AudioPort,
        codec: &dyn VoiceCodecPort,
        snapshot: &Snapshot,
        speech: &[Speech],
        range_m: f64,
        elapsed_seconds: f64,
    ) -> Vec<String> {
        let mut problems = Vec::new();
        let place = |who: NetId| {
            let entity = snapshot.entities.iter().find(|entity| entity.id == who)?;
            let feet = entity.transform.translation;
            Some(feet + feet.normalize_or(DVec3::Y) * MOUTH_M)
        };
        let desc = |at: DVec3| PlayDesc {
            position: Some(at),
            bus: AudioBus::Voice,
            reference_distance_m: VOICE_REFERENCE_M,
            max_distance_m: range_m as f32,
            ..PlayDesc::default()
        };
        for speaker in self.speakers.values_mut() {
            speaker.silent_s += elapsed_seconds;
            speaker.now_s += elapsed_seconds;
        }
        for frame in speech {
            if frame.format != codec.format().0 {
                if !self.unread.contains(&frame.format) {
                    self.unread.push(frame.format);
                    problems.push(format!(
                        "speech in form {} cannot be read here, only form {}",
                        frame.format,
                        codec.format().0
                    ));
                }
                continue;
            }
            if let Some(speaker) = self.speakers.get_mut(&frame.speaker) {
                speaker.take(frame);
                continue;
            }
            // Someone this player is not shown yet has nowhere to be heard
            // from.
            let Some(at) = place(frame.speaker) else {
                continue;
            };
            let opened = codec
                .decoder()
                .map_err(|error| error.to_string())
                .and_then(|decoder| {
                    let stream = audio
                        .open_stream(VOICE_RATE_HZ, desc(at))
                        .map_err(|error| error.to_string())?;
                    Ok((decoder, stream))
                });
            match opened {
                Ok((decoder, stream)) => {
                    let mut speaker = Speaker {
                        decoder,
                        stream,
                        held: BTreeMap::new(),
                        next: None,
                        playing: false,
                        made_up: 0,
                        silent_s: 0.0,
                        at,
                        now_s: 0.0,
                        arrivals: Arrivals::default(),
                        spare: (usize::MAX, 0),
                    };
                    speaker.take(frame);
                    self.speakers.insert(frame.speaker, speaker);
                }
                Err(error) => problems.push(format!("a speaker cannot be heard: {error}")),
            }
        }
        let (played, made_up) = (&mut self.played, &mut self.made_up);
        self.speakers.retain(|who, speaker| {
            speaker.at = place(*who).unwrap_or(speaker.at);
            // An adapter that ran out of voices may have taken this one.
            let kept = audio.update_voice(speaker.stream, desc(speaker.at)).is_ok();
            if kept {
                *played += speaker.play(audio, elapsed_seconds);
                *made_up += std::mem::take(&mut speaker.made_up);
            }
            let done = speaker.silent_s > SILENT_S;
            if kept && done {
                let _ = audio.stop(speaker.stream, 0.0);
            }
            kept && !done
        });
        problems
    }

    fn stop(&mut self, audio: &mut dyn AudioPort) {
        for (_, speaker) in std::mem::take(&mut self.speakers) {
            let _ = audio.stop(speaker.stream, 0.0);
        }
    }
}

/// One player's part in the talk around them.
#[derive(Default)]
pub struct VoiceChat {
    mode: VoiceMode,
    encoder: Option<Box<dyn VoiceEncoder>>,
    gate: Option<Gate>,
    /// What goes to the loudspeakers and comes back in the microphone.
    echo: EchoPath,
    /// Heard by the microphone and not yet sent.
    unsent: Vec<f32>,
    /// How many frames have been sent.
    sent: u32,
    /// The last frames sent, to be said again.
    said: VecDeque<(u32, Vec<u8>)>,
    /// How much longer the player is sent, in seconds.
    talking_s: f64,
    /// How long the microphone has been open for nothing, in seconds.
    idle_s: f64,
    /// Why the player cannot be heard, or empty.
    problem: String,
    listening: Listening,
    /// How far voices carry on this server, in metres, once it has said.
    range_m: Option<f64>,
}

impl VoiceChat {
    /// Voice in one mode, with nothing said yet.
    pub fn new(mode: VoiceMode) -> Self {
        Self {
            mode,
            ..Self::default()
        }
    }

    /// Whether what the player says is being sent.
    pub fn is_talking(&self) -> bool {
        self.talking_s > 0.0
    }

    /// Why the player cannot be heard though they want to be, or empty.
    pub fn problem(&self) -> &str {
        &self.problem
    }

    /// The entities heard speaking now.
    pub fn speaking(&self) -> impl Iterator<Item = NetId> {
        self.listening
            .speakers
            .iter()
            .filter(|(_, speaker)| speaker.silent_s < STILL_SPEAKING_S)
            .map(|(who, _)| *who)
    }

    /// How many frames of speech have been sent.
    pub fn frames_sent(&self) -> u32 {
        self.sent
    }

    /// How many frames of others' speech have been played, those made up
    /// among them.
    pub fn frames_heard(&self) -> u64 {
        self.listening.played
    }

    /// How many frames of others' speech were made up, because they were lost
    /// or came too late.
    pub fn frames_made_up(&self) -> u64 {
        self.listening.made_up
    }

    /// One frame of the client's: sends what the player says, if `talk` or
    /// the mode asks for it, and plays what others do.
    pub fn frame(&mut self, context: &mut ClientContext<'_>, talk: bool) {
        // How far voices carry is in the rules of the server's welcome, and
        // another server has its own.
        match (&context.session.welcome, self.range_m) {
            (Some(welcome), None) => {
                let mut rules = VoiceRules::default();
                let told = RuleSet::parse(&welcome.rules).and_then(|told| rules.apply(&told));
                self.range_m = Some(if told.is_ok() { rules.range_m } else { 0.0 });
            }
            (None, Some(_)) => {
                self.range_m = None;
                self.listening.stop(context.ports.audio.as_mut());
            }
            _ => {}
        }
        let connected = context.session.ended.is_none() && context.session.refusal.is_none();
        let range_m = self
            .range_m
            .filter(|range_m| *range_m > 0.0 && connected && self.mode != VoiceMode::Off);
        self.speak(context, talk, range_m.is_some());
        let Some(range_m) = range_m else {
            self.listening.stop(context.ports.audio.as_mut());
            if talk && self.range_m == Some(0.0) && self.mode != VoiceMode::Off {
                self.problem = "voices are turned off on this server".to_owned();
            }
            return;
        };
        let problems = self.listening.listen(
            context.ports.audio.as_mut(),
            context.ports.voice_codec.as_ref(),
            context.snapshot,
            context.speech,
            range_m,
            context.real_seconds,
        );
        for problem in problems {
            context
                .ports
                .telemetry
                .log(Severity::Warning, "voice", &problem);
        }
    }

    fn speak(&mut self, context: &mut ClientContext<'_>, talk: bool, may: bool) {
        let elapsed_s = context.real_seconds;
        self.talking_s = (self.talking_s - elapsed_s).max(0.0);
        let wanted = may && (self.mode == VoiceMode::Open || talk);
        let microphone = context.ports.microphone.as_mut();
        if wanted {
            self.idle_s = 0.0;
            if microphone.state() == MicrophoneState::Closed {
                microphone.open();
            }
        } else {
            self.idle_s += elapsed_s;
            self.problem.clear();
        }
        match microphone.state() {
            MicrophoneState::Closed => {
                self.talking_s = 0.0;
                self.echo.stop(context.ports.audio.as_mut());
                return;
            }
            MicrophoneState::Opening => {
                if !may {
                    microphone.close();
                }
                return;
            }
            MicrophoneState::Failed(why) => {
                self.talking_s = 0.0;
                if wanted && self.problem.is_empty() {
                    let line = format!("the microphone cannot be used: {why}");
                    context.ports.telemetry.log(Severity::Info, "voice", &line);
                    self.problem = line;
                }
                if !wanted {
                    // The next press tries again.
                    microphone.close();
                }
                return;
            }
            MicrophoneState::Open => self.problem.clear(),
        }
        if !may || (!self.is_talking() && self.idle_s > MICROPHONE_KEPT_S) {
            microphone.close();
            self.echo.stop(context.ports.audio.as_mut());
            self.unsent.clear();
            self.talking_s = 0.0;
            return;
        }
        let heard = microphone.read();
        if microphone.hears_loudspeakers() {
            let clean = self.echo.take(
                context.ports.audio.as_mut(),
                context.ports.echo.as_mut(),
                heard,
            );
            match clean {
                Ok(clean) => self.unsent.extend(clean),
                Err(error) => self.problem = error.to_string(),
            }
        } else {
            self.unsent.extend(heard);
        }
        let over = self.unsent.len().saturating_sub(UNSENT_MOST);
        self.unsent.drain(..over);
        if talk {
            self.talking_s = TALK_TAIL_S;
        }
        let whole = self.unsent.len() / VOICE_FRAME_SAMPLES * VOICE_FRAME_SAMPLES;
        let heard: Vec<f32> = self.unsent.drain(..whole).collect();
        for frame in heard.as_chunks::<VOICE_FRAME_SAMPLES>().0 {
            if self.mode == VoiceMode::Open {
                let gate = self.gate.get_or_insert(Gate { room: SPEECH_LEAST });
                if gate.is_speech(frame) {
                    self.talking_s = self.talking_s.max(OPEN_TAIL_S);
                }
            }
            if self.is_talking() {
                self.send(context, frame);
            }
        }
    }

    fn send(&mut self, context: &mut ClientContext<'_>, frame: &[f32]) {
        let codec = context.ports.voice_codec.as_ref();
        let packed = match &mut self.encoder {
            Some(encoder) => encoder.encode(frame),
            None => codec.encoder().and_then(|encoder| {
                let encoder = self.encoder.insert(encoder);
                encoder.encode(frame)
            }),
        };
        match packed {
            Ok(packed) => {
                let speech = Speech {
                    // The server knows who this is.
                    speaker: NetId(0),
                    sequence: self.sent,
                    format: codec.format().0,
                    again: self
                        .said
                        .iter()
                        .find(|(sent, _)| sent.wrapping_add(SPEECH_AGAIN) == self.sent)
                        .map(|(_, packed)| packed.clone())
                        .unwrap_or_default(),
                    packed,
                };
                self.said.push_back((self.sent, speech.packed.clone()));
                if self.said.len() > SPEECH_AGAIN as usize {
                    self.said.pop_front();
                }
                self.sent = self.sent.wrapping_add(1);
                let _ = context
                    .ports
                    .net
                    .broadcast(Delivery::Unreliable, speech.encode());
            }
            Err(error) => {
                if self.problem.is_empty() {
                    self.problem = error.to_string();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::{Transform, Vec3};
    use ow_null::{NullAudio, PlainVoiceCodec};
    use ow_session::{Appearance, PrimitiveShape, ReplicatedEntity};

    const ANN: NetId = NetId(5);

    fn snapshot(at: DVec3) -> Snapshot {
        Snapshot {
            entities: vec![ReplicatedEntity {
                id: ANN,
                transform: Transform::from_translation(at),
                appearance: Appearance::Primitive {
                    shape: PrimitiveShape::Cuboid,
                    size: Vec3::ONE,
                    color: [1.0; 4],
                },
                guise: None,
            }],
            ..Snapshot::default()
        }
    }

    /// A frame of one steady value, so that each can be told from the rest.
    fn frame(sequence: u32) -> Speech {
        let value = 0.01 * (1 + sequence % 50) as f32;
        let packed = PlainVoiceCodec
            .encoder()
            .and_then(|mut encoder| encoder.encode(&[value; VOICE_FRAME_SAMPLES]))
            .unwrap();
        Speech {
            speaker: ANN,
            sequence,
            format: PlainVoiceCodec.format().0,
            packed,
            again: Vec::new(),
        }
    }

    /// The same, with the second before it once more.
    fn frame_twice(sequence: u32) -> Speech {
        Speech {
            again: frame(sequence - SPEECH_AGAIN).packed,
            ..frame(sequence)
        }
    }

    /// Plays frames that come `at` each of the client's own frames of
    /// 20 ms, and gives the value each frame fed to the device had.
    fn heard(came: &[&[u32]]) -> Vec<u32> {
        heard_of(came, frame)
    }

    fn heard_of(came: &[&[u32]], frame: fn(u32) -> Speech) -> Vec<u32> {
        let mut audio = NullAudio::new();
        let mut listening = Listening::default();
        let place = DVec3::new(6.4e6, 0.0, 0.0);
        let mut fed = Vec::new();
        for frames in came {
            let speech: Vec<Speech> = frames.iter().map(|number| frame(*number)).collect();
            let problems = listening.listen(
                &mut audio,
                &PlainVoiceCodec,
                &snapshot(place),
                &speech,
                40.0,
                0.02,
            );
            assert!(problems.is_empty(), "{problems:?}");
            if let Some((desc, samples)) = audio.streams().next() {
                assert_eq!(desc.bus, AudioBus::Voice);
                assert_eq!(desc.position, Some(place + DVec3::new(MOUTH_M, 0.0, 0.0)));
                fed = samples.to_vec();
            }
        }
        assert_eq!(audio.streams().count(), 0, "a silent speaker's stream ends");
        fed.chunks(VOICE_FRAME_SAMPLES)
            .map(|samples| (samples[0] * 100.0).round() as u32)
            .collect()
    }

    /// Frames arriving as given, and then nothing for three seconds.
    fn then_silence<'a>(came: &[&'a [u32]]) -> Vec<&'a [u32]> {
        let mut all = came.to_vec();
        all.resize(came.len() + 150, &[]);
        all
    }

    #[test]
    fn frames_out_of_order_are_put_in_order_and_a_lost_one_is_made_up() {
        let came: [&[u32]; 5] = [&[0], &[2, 1], &[], &[3, 5, 6], &[]];
        let heard = heard(&then_silence(&came));
        // The fifth, number 4, was lost: the one before it, quieter.
        assert_eq!(heard, [1, 2, 3, 4, 2, 6, 7]);
    }

    #[test]
    fn two_frames_lost_in_a_row_are_heard_when_each_is_said_twice() {
        let came: [&[u32]; 9] = [&[2], &[3], &[4], &[5], &[], &[], &[8], &[9], &[10]];
        let heard = heard_of(&then_silence(&came), frame_twice);
        assert_eq!(heard, [3, 4, 5, 6, 7, 8, 9, 10, 11]);
    }

    #[test]
    fn a_speaker_whose_frames_come_unevenly_is_held_for_longer() {
        // In every tenth frame of the client's, all that was said since the last.
        let twenty: Vec<Vec<u32>> = (0..20)
            .map(|lot| (lot * 10..lot * 10 + 10).collect())
            .collect();
        let mut came: Vec<&[u32]> = Vec::new();
        for lot in &twenty {
            came.push(lot);
            came.extend([&[][..]; 9]);
        }
        // Louder than this the plain codec does not tell one from the next.
        let heard = heard_of(&then_silence(&came), |sequence| Speech {
            sequence,
            ..frame(sequence % 20)
        });
        let expected: Vec<u32> = (0..200).map(|number| 1 + number % 20).collect();
        let end = |all: &[u32]| all[all.len() - 100..].to_vec();
        assert_eq!(end(&heard), end(&expected));
    }

    #[test]
    fn a_few_words_are_heard_to_the_end_and_late_frames_are_not() {
        assert_eq!(heard(&then_silence(&[&[7], &[8]])), [8, 9]);
        let came: [&[u32]; 3] = [&[0, 1, 2, 3], &[], &[1]];
        assert_eq!(heard(&then_silence(&came)), [1, 2, 3, 4]);
    }

    #[test]
    fn a_speaker_who_starts_over_is_heard_and_old_frames_are_skipped() {
        let came: [&[u32]; 3] = [&[1000, 1001, 1002, 1003], &[], &[0, 1, 2, 3]];
        assert_eq!(heard(&then_silence(&came)), [1, 2, 3, 4, 1, 2, 3, 4]);
        // Forty at once: the last fifteen are played.
        let many: Vec<u32> = (0..40).collect();
        let heard = heard(&then_silence(&[&many]));
        assert_eq!(heard.len(), HELD_AT_FIRST + HELD_OVER);
        // The plain codec rounds a little at this loudness.
        assert!(heard.last().is_some_and(|last| (39..=40).contains(last)));
    }

    #[test]
    fn speech_nobody_here_can_read_is_told_once() {
        let mut listening = Listening::default();
        let strange = Speech {
            format: 99,
            ..frame(0)
        };
        let mut listen = |speech: &[Speech]| {
            listening.listen(
                &mut NullAudio::new(),
                &PlainVoiceCodec,
                &snapshot(DVec3::X),
                speech,
                40.0,
                0.02,
            )
        };
        assert_eq!(listen(std::slice::from_ref(&strange)).len(), 1);
        assert!(listen(&[strange]).is_empty());
    }

    #[test]
    fn a_room_is_not_speech_and_a_voice_over_it_is() {
        let mut gate = Gate { room: SPEECH_LEAST };
        let level = |level: f32| [level; VOICE_FRAME_SAMPLES];
        assert!(!gate.is_speech(&level(0.001)), "a quiet room");
        assert!(gate.is_speech(&level(0.1)));
        // A fan is taken for speech at first and then for the room.
        let fan = (0..2_000).filter(|_| gate.is_speech(&level(0.02))).count();
        assert!(fan < 200, "{fan} frames of a fan");
        assert!(gate.is_speech(&level(0.1)), "a voice over the fan");
        assert_eq!(VoiceMode::named("open"), Some(VoiceMode::Open));
        assert_eq!(VoiceMode::named("loud"), None);
    }
}
