//! Music of the world's own, which follows what happens to the player.
//!
//! What it follows is worked out here from what the server says of them anyway, so nothing is
//! sent for it, and friends side by side can each hear other music. It gives way to any music
//! there is in the world: a radio, a band, an organ.

use super::mixer::Mixer;
use super::scene::SoundScene;
use ow_port_audio::{AudioBus, AudioPort, PlayDesc, VoiceHandle};
use ow_session::{PlayerActivity, PlayerStatus, Police};
use ow_sound::{Follows, Mood, NoiseKind, SCORE_HZ, Score, Turn};

/// How loud it is played beside the world, as a gain.
const GAIN: f32 = 0.5;
/// What is left of it while somebody speaks near by, how long after, in seconds, how near, in
/// metres, and how fast it goes down and comes back, in shares a second.
const UNDER_SPEECH: f32 = 0.42;
const SPOKEN_FOR_S: f64 = 2.6;
const SPOKEN_WITHIN_M: f64 = 15.0;
const DUCKS_A_S: f32 = 2.5;
/// How far ahead of what is heard it is made, in seconds, and the most that is made in one frame.
const AHEAD_S: f64 = 0.12;
const MOST_IN_FRAME_S: f64 = 0.5;
/// How long it takes to go when it is ended, in seconds.
const ENDS_S: f32 = 0.3;
/// How long the music stays with each of these after it is over, in seconds: it would change too
/// often otherwise.
const CHASED_FOR_S: f64 = 5.0;
const SHAKEN_FOR_S: f64 = 9.0;
const IN_AIR_FOR_S: f64 = 2.5;
/// Ground that shakes faster than this is felt, in metres per second.
const SHAKES_FROM_M_S: f32 = 0.05;
/// Ground that shakes this fast presses as hard as anything can, in metres per second.
const SHAKES_MOST_M_S: f32 = 0.6;
/// Somebody in a machine this far over the ground is in the air, in metres.
const ALOFT_M: f32 = 45.0;
/// How fast one goes in the air for the music to press hardest, in metres per second.
const FAST_ALOFT_M_S: f32 = 60.0;
/// Less of their health or of their breath than this makes the music uneasy, 0 to 1.
const WEAK_BELOW: f32 = 0.3;
/// What lessons are called. Nobody wants music while they read one.
const LESSONS: &str = "Controls:";
/// The sun lower than this leaves it dark, in radians.
const DARK_BELOW_RAD: f64 = -0.05;
/// Mixed into who the player is to choose their music.
const SEED: u64 = 0x6d75_7369;

/// What of a status tells how something turned out.
#[derive(Debug, Clone, PartialEq, Default)]
struct Before {
    is_down: bool,
    title: String,
    step: (u16, u16),
    is_finished: bool,
}

impl Before {
    fn of(status: &PlayerStatus) -> Self {
        Self {
            is_down: status.activity == PlayerActivity::Down,
            title: status.scenario_title.clone(),
            step: status.scenario_step,
            is_finished: (status.attempt.as_ref()).is_some_and(|attempt| attempt.finish.is_some()),
        }
    }
}

/// How something turned out between two statuses, if anything did.
fn turned(before: &Before, status: &PlayerStatus) -> Option<Turn> {
    let now = Before::of(status);
    if now.is_down && !before.is_down {
        return Some(Turn::Down);
    }
    if now.title != before.title || now.title.starts_with(LESSONS) {
        return None;
    }
    let (was, steps) = before.step;
    let is_done = was > 0 && now.step.0 == 0;
    if now.is_finished && !before.is_finished || is_done && steps > 0 {
        Some(Turn::Won)
    } else if is_done && status.scenario_progress >= 1.0 {
        // The end of a mission, which may be a sad one.
        Some(Turn::Over)
    } else if now.step.0 > 0 && now.step.0 < was {
        // Back to an earlier step.
        Some(Turn::Lost)
    } else {
        None
    }
}

/// The music of one player. See the module.
#[derive(Default)]
pub(super) struct Music {
    score: Option<Score>,
    stream: Option<VoiceHandle>,
    samples: Vec<[f32; 2]>,
    flat: Vec<f32>,
    before: Option<Before>,
    /// How long ago each of these was, in seconds.
    since_chased_s: Option<f64>,
    since_shaken_s: Option<f64>,
    since_in_air_s: Option<f64>,
    since_spoken_s: Option<f64>,
    /// How hard the last of these pressed, 0 to 1.
    push: f32,
    /// What of it is left under speech, 0 to 1.
    ducked: f32,
    /// What was last said to be playing.
    told: Mood,
}

/// Counts on from when something last was so. `None` once it is longer ago than `for_s`.
fn since(was: Option<f64>, is_so: bool, for_s: f64, elapsed_s: f64) -> Option<f64> {
    if is_so {
        return Some(0.0);
    }
    was.map(|was| was + elapsed_s).filter(|was| *was < for_s)
}

impl Music {
    /// What the music is to follow in this frame.
    fn follows(&mut self, scene: &SoundScene<'_>) -> Follows {
        let status = scene.status;
        let activity = status.activity;
        let elapsed_s = scene.elapsed_s;
        let is_seen = matches!(status.police, Police::Sought { is_seen: true, .. });
        self.since_chased_s = since(self.since_chased_s, is_seen, CHASED_FOR_S, elapsed_s);
        let shakes = status.shaking_m_s > SHAKES_FROM_M_S;
        self.since_shaken_s = since(self.since_shaken_s, shakes, SHAKEN_FOR_S, elapsed_s);
        let in_air = match activity {
            PlayerActivity::Freefall
            | PlayerActivity::Wingsuit
            | PlayerActivity::Parachute
            | PlayerActivity::Jetpack => true,
            PlayerActivity::Flying | PlayerActivity::Helicopter => status.above_m > ALOFT_M,
            _ => false,
        };
        self.since_in_air_s = since(self.since_in_air_s, in_air, IN_AIR_FOR_S, elapsed_s);
        if shakes {
            self.push = (0.4 + 0.6 * status.shaking_m_s / SHAKES_MOST_M_S).min(1.0);
        } else if let Police::Sought {
            wanted,
            is_seen: true,
        } = status.police
        {
            let wanted = f32::from(wanted) / f32::from(Police::MOST_WANTED);
            self.push = 0.25 + 0.75 * wanted;
        } else if in_air {
            self.push = (status.speed_m_s.abs() / FAST_ALOFT_M_S).min(1.0);
        }
        let weakest = status.health.min(status.air);
        let (step, steps) = status.scenario_step;
        let (mood, push) = if matches!(activity, PlayerActivity::Waiting | PlayerActivity::Down) {
            (Mood::Still, 0.0)
        } else if self.since_shaken_s.is_some() {
            (Mood::Peril, self.push)
        } else if self.since_chased_s.is_some() && status.police != Police::Calm {
            (Mood::Chase, self.push)
        } else if let Police::Sought { wanted, .. } = status.police {
            (Mood::Wary, 0.4 + 0.2 * f32::from(wanted))
        } else if status.health > 0.0 && weakest < WEAK_BELOW {
            (Mood::Wary, 1.0 - 0.6 * weakest / WEAK_BELOW)
        } else if self.since_in_air_s.is_some() {
            (Mood::Soaring, self.push)
        } else if step > 0 && !status.scenario_title.starts_with(LESSONS) {
            // Where nobody knows how many steps there are, each presses a little harder.
            let steps = if steps > 0 { steps } else { step + 3 };
            (Mood::Task, f32::from(step) / f32::from(steps))
        } else if matches!(activity, PlayerActivity::Sleeping | PlayerActivity::AtGame) {
            (Mood::Still, 0.0)
        } else {
            (Mood::Calm, 0.0)
        };
        Follows {
            mood,
            push,
            is_dark: scene.sun_rad < DARK_BELOW_RAD,
        }
    }

    /// Plays what comes next in this frame. `gives_way` says whether there is other music.
    pub(super) fn sound(
        &mut self,
        scene: &SoundScene<'_>,
        gives_way: bool,
        audio: &mut dyn AudioPort,
        mixer: &mut Mixer,
    ) {
        let elapsed_s = scene.elapsed_s.clamp(0.0, 1.0);
        let mut follows = self.follows(scene);
        if gives_way {
            follows.mood = Mood::Still;
        }
        let before = self.before.replace(Before::of(scene.status));
        let turn = before
            .and_then(|before| turned(&before, scene.status))
            .filter(|_| !gives_way);
        let score = self
            .score
            .get_or_insert_with(|| Score::new(SEED ^ scene.own.0));
        score.follow(follows);
        if let Some(turn) = turn {
            score.strike(turn);
        }
        let plays = score.plays();
        if plays != self.told {
            self.told = plays;
            if let Some(words) = plays.caption() {
                mixer.says(words);
            }
        }

        let is_spoken = scene.noises.iter().any(|noise| {
            let speaks = matches!(
                noise.kind,
                NoiseKind::Says | NoiseKind::Asks | NoiseKind::Help | NoiseKind::Shout
            );
            speaks && noise.at.distance(scene.ear.translation) < SPOKEN_WITHIN_M
        });
        self.since_spoken_s = since(self.since_spoken_s, is_spoken, SPOKEN_FOR_S, elapsed_s);
        let to = if self.since_spoken_s.is_some() {
            1.0
        } else {
            0.0
        };
        let most = DUCKS_A_S * elapsed_s as f32;
        self.ducked += (to - self.ducked).clamp(-most, most);

        if score.is_silent() {
            score.wait(elapsed_s);
            self.close(audio);
            return;
        }
        let desc = PlayDesc {
            gain: GAIN * (1.0 - self.ducked * (1.0 - UNDER_SPEECH)),
            bus: AudioBus::Music,
            ..PlayDesc::default()
        };
        let kept = (self.stream).filter(|stream| audio.update_voice(*stream, desc).is_ok());
        let Some(stream) = kept.or_else(|| audio.open_wide_stream(SCORE_HZ, desc).ok()) else {
            self.stream = None;
            return;
        };
        self.stream = Some(stream);
        let waits_s = audio.stream_waiting_seconds(stream).unwrap_or(0.0).max(0.0);
        let short_s = (AHEAD_S + elapsed_s * 1.5 - waits_s).clamp(0.0, MOST_IN_FRAME_S);
        let many = (short_s * f64::from(SCORE_HZ)) as usize;
        if many > 0 {
            self.samples.resize(many, [0.0; 2]);
            score.play(&mut self.samples);
            self.flat.clear();
            self.flat.extend(self.samples.iter().flatten());
            let _ = audio.feed_stream(stream, &self.flat);
        }
    }

    fn close(&mut self, audio: &mut dyn AudioPort) {
        if let Some(stream) = self.stream.take() {
            let _ = audio.stop(stream, ENDS_S);
        }
    }

    /// Ends it. What comes after begins from silence.
    pub(super) fn end(&mut self, audio: &mut dyn AudioPort) {
        if self.score.is_some() {
            self.close(audio);
            *self = Self::default();
        }
    }

    /// What is played now.
    #[cfg(test)]
    pub(super) fn plays(&self) -> Mood {
        self.told
    }

    /// Whether a stream of it is open.
    #[cfg(test)]
    pub(super) fn is_open(&self) -> bool {
        self.stream.is_some()
    }

    /// How loud it is beside how loud it can be, 0 to 1.
    #[cfg(test)]
    pub(super) fn ducked(&self) -> f32 {
        self.ducked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_a_task_turns_out_is_heard_in_the_music() {
        let mut status = PlayerStatus::default();
        let mut before = Before::default();
        let mut told = |title: &str, step, progress, activity| {
            title.clone_into(&mut status.scenario_title);
            status.scenario_step = step;
            status.scenario_progress = progress;
            status.activity = activity;
            let turn = turned(&before, &status);
            before = Before::of(&status);
            turn
        };
        let (on_foot, down) = (PlayerActivity::OnFoot, PlayerActivity::Down);
        assert_eq!(told("Race", (2, 3), 0.0, on_foot), None);
        assert_eq!(told("Race", (3, 3), 0.5, on_foot), None);
        assert_eq!(told("Race", (0, 3), 1.0, on_foot), Some(Turn::Won));
        assert_eq!(told("Race", (0, 3), 1.0, on_foot), None);
        assert_eq!(told("Letter", (4, 0), 0.0, on_foot), None);
        assert_eq!(told("Letter", (1, 0), 0.0, on_foot), Some(Turn::Lost));
        assert_eq!(told("Letter", (0, 0), 1.0, on_foot), Some(Turn::Over));
        // What is given up is not an end.
        assert_eq!(told("Letter", (1, 0), 0.0, on_foot), None);
        assert_eq!(told("Free play", (0, 0), 0.0, on_foot), None);
        assert_eq!(told("Free play", (0, 0), 0.0, down), Some(Turn::Down));
        assert_eq!(told("Free play", (0, 0), 0.0, down), None);
        assert_eq!(told("Controls: driving", (5, 5), 0.0, on_foot), None);
        assert_eq!(told("Controls: driving", (0, 5), 1.0, on_foot), None);
    }
}
