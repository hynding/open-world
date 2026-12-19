//! What a player sends to the server and what the server tells that player.

use crate::NetId;
use ow_wire::{ByteReader, ByteWriter, WireError};

const INPUT_MAGIC: [u8; 4] = *b"OWPI";
const STATUS_MAGIC: [u8; 4] = *b"OWPS";
const SNAPSHOT_MAGIC: [u8; 4] = *b"OWSN";
/// The version written after the magic of both messages.
pub const PLAY_FORMAT_VERSION: u32 = 1;
/// The longest text a status carries, in bytes; longer text is refused.
const MAX_TEXT_BYTES: usize = 512;

/// The kinds of message that cross between a client and the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MessageKind {
    /// A [`crate::Snapshot`] of the world.
    Snapshot,
    /// A [`PlayerInput`].
    Input,
    /// A [`PlayerStatus`].
    Status,
}

/// Tells which kind of message some bytes hold from how they begin.
pub fn message_kind(bytes: &[u8]) -> Option<MessageKind> {
    match bytes.get(..4)? {
        magic if magic == SNAPSHOT_MAGIC => Some(MessageKind::Snapshot),
        magic if magic == INPUT_MAGIC => Some(MessageKind::Input),
        magic if magic == STATUS_MAGIC => Some(MessageKind::Status),
        _ => None,
    }
}

/// What a player's controls ask for, sent every frame.
///
/// The same message serves on foot and in a vehicle: forward and back become
/// the accelerator and brake, right and left the steering, jump the handbrake.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlayerInput {
    /// Counts up with every message, so the server can drop late ones.
    pub sequence: u32,
    /// Forward (positive) or back, -1 to 1.
    pub forward: f32,
    /// Right (positive) or left, -1 to 1.
    pub right: f32,
    /// The compass direction the camera looks, in radians clockwise from north.
    pub heading_rad: f32,
    /// How far the camera has turned since the last message, in radians.
    pub looked_rad: f32,
    /// Sprint.
    pub sprint: bool,
    /// Jump, or the handbrake in a vehicle.
    pub jump: bool,
    /// How many times the use control has been pressed since the session
    /// began. The server acts when the count goes up.
    pub use_presses: u32,
}

impl PlayerInput {
    /// Encodes the input to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in INPUT_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(PLAY_FORMAT_VERSION));
        w.varint(u64::from(self.sequence));
        w.f32(self.forward);
        w.f32(self.right);
        w.f32(self.heading_rad);
        w.f32(self.looked_rad);
        w.u8(u8::from(self.sprint) | u8::from(self.jump) << 1);
        w.varint(u64::from(self.use_presses));
        w.into_bytes()
    }

    /// Decodes an input. Values out of range are pulled into range and
    /// anything that is not a number becomes zero, since the sender is not
    /// trusted.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        read_header(&mut r, INPUT_MAGIC)?;
        let sequence = r.varint()?.min(u64::from(u32::MAX)) as u32;
        let axis = |v: f32| {
            if v.is_finite() {
                v.clamp(-1.0, 1.0)
            } else {
                0.0
            }
        };
        let angle = |v: f32| if v.is_finite() { v } else { 0.0 };
        let forward = axis(r.f32()?);
        let right = axis(r.f32()?);
        let heading_rad = angle(r.f32()?);
        let looked_rad = angle(r.f32()?);
        let flags = r.u8()?;
        let use_presses = r.varint()?.min(u64::from(u32::MAX)) as u32;
        Ok(Self {
            sequence,
            forward,
            right,
            heading_rad,
            looked_rad,
            sprint: flags & 1 != 0,
            jump: flags & 2 != 0,
            use_presses,
        })
    }
}

/// What a player is doing, as the server sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PlayerActivity {
    /// Waiting for the world under the player to arrive.
    #[default]
    Waiting,
    /// On foot.
    OnFoot,
    /// In the air.
    Falling,
    /// Afloat.
    Swimming,
    /// At the controls of a vehicle.
    Driving,
}

/// What the server tells one player about themselves, every tick.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlayerStatus {
    /// The server tick this describes.
    pub tick: u64,
    /// The entity the player's camera follows: their body, or their vehicle.
    pub follow: Option<NetId>,
    /// What the player is doing.
    pub activity: PlayerActivity,
    /// Speed over the ground in metres per second.
    pub speed_m_s: f32,
    /// Health left, 0 to 1.
    pub health: f32,
    /// Stamina left, 0 to 1.
    pub stamina: f32,
    /// The gear engaged when driving: -1 reverse, otherwise 1 upward.
    pub gear: i8,
    /// Engine speed when driving, in turns per minute.
    pub engine_rpm: f32,
    /// Footsteps since the session began, for sound.
    pub footsteps: u32,
    /// Landings since the session began, for sound.
    pub landings: u32,
    /// Splashes since the session began, for sound.
    pub splashes: u32,
    /// Something the player can do right now, such as "Press E to drive".
    pub prompt: String,
    /// The name of the scenario being played.
    pub scenario_title: String,
    /// What the scenario asks for now; empty in free play or when done.
    pub scenario_text: String,
    /// How far through the scenario's current step the player is, 0 to 1.
    pub scenario_progress: f32,
    /// The step in progress counted from 1, and the number of steps; both 0
    /// in free play.
    pub scenario_step: (u16, u16),
}

fn read_header(r: &mut ByteReader<'_>, magic: [u8; 4]) -> Result<(), WireError> {
    for expected in magic {
        if r.u8()? != expected {
            return Err(WireError::WrongMagic);
        }
    }
    let version = r.varint()?;
    if version != u64::from(PLAY_FORMAT_VERSION) {
        return Err(WireError::UnsupportedVersion(
            version.min(u64::from(u32::MAX)) as u32,
        ));
    }
    Ok(())
}

fn text(r: &mut ByteReader<'_>) -> Result<String, WireError> {
    let text = r.string()?;
    if text.len() > MAX_TEXT_BYTES {
        return Err(WireError::BlockTooLarge(text.len() as u64));
    }
    Ok(text.to_owned())
}

impl PlayerStatus {
    /// Encodes the status to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in STATUS_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(PLAY_FORMAT_VERSION));
        w.varint(self.tick);
        w.varint(self.follow.map_or(0, |id| id.0.saturating_add(1)));
        w.u8(match self.activity {
            PlayerActivity::Waiting => 0,
            PlayerActivity::OnFoot => 1,
            PlayerActivity::Falling => 2,
            PlayerActivity::Swimming => 3,
            PlayerActivity::Driving => 4,
        });
        w.f32(self.speed_m_s);
        w.f32(self.health);
        w.f32(self.stamina);
        w.signed_varint(i64::from(self.gear));
        w.f32(self.engine_rpm);
        w.varint(u64::from(self.footsteps));
        w.varint(u64::from(self.landings));
        w.varint(u64::from(self.splashes));
        w.string(&self.prompt);
        w.string(&self.scenario_title);
        w.string(&self.scenario_text);
        w.f32(self.scenario_progress);
        w.varint(u64::from(self.scenario_step.0));
        w.varint(u64::from(self.scenario_step.1));
        w.into_bytes()
    }

    /// Decodes a status, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        read_header(&mut r, STATUS_MAGIC)?;
        let tick = r.varint()?;
        let follow = match r.varint()? {
            0 => None,
            id => Some(NetId(id - 1)),
        };
        let activity = match r.u8()? {
            0 => PlayerActivity::Waiting,
            1 => PlayerActivity::OnFoot,
            2 => PlayerActivity::Falling,
            3 => PlayerActivity::Swimming,
            4 => PlayerActivity::Driving,
            other => return Err(WireError::UnknownTag(other)),
        };
        let small = |v: u64| v.min(u64::from(u32::MAX)) as u32;
        Ok(Self {
            tick,
            follow,
            activity,
            speed_m_s: r.f32()?,
            health: r.f32()?,
            stamina: r.f32()?,
            gear: r.signed_varint()?.clamp(-1, 16) as i8,
            engine_rpm: r.f32()?,
            footsteps: small(r.varint()?),
            landings: small(r.varint()?),
            splashes: small(r.varint()?),
            prompt: text(&mut r)?,
            scenario_title: text(&mut r)?,
            scenario_text: text(&mut r)?,
            scenario_progress: r.f32()?,
            scenario_step: (
                r.varint()?.min(u64::from(u16::MAX)) as u16,
                r.varint()?.min(u64::from(u16::MAX)) as u16,
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Snapshot;

    #[test]
    fn input_round_trips_and_is_pulled_into_range() {
        let input = PlayerInput {
            sequence: 77,
            forward: 1.0,
            right: -0.5,
            heading_rad: 2.5,
            looked_rad: -0.01,
            sprint: true,
            jump: false,
            use_presses: 3,
        };
        let bytes = input.encode();
        assert_eq!(message_kind(&bytes), Some(MessageKind::Input));
        assert_eq!(PlayerInput::decode(&bytes).unwrap(), input);

        let wild = PlayerInput {
            forward: 40.0,
            right: f32::NAN,
            heading_rad: f32::INFINITY,
            ..input
        };
        let tamed = PlayerInput::decode(&wild.encode()).unwrap();
        assert_eq!(tamed.forward, 1.0);
        assert_eq!(tamed.right, 0.0);
        assert_eq!(tamed.heading_rad, 0.0);
    }

    #[test]
    fn status_round_trips() {
        let status = PlayerStatus {
            tick: 9_000,
            follow: Some(NetId(0)),
            activity: PlayerActivity::Driving,
            speed_m_s: 13.5,
            health: 0.8,
            stamina: 0.25,
            gear: -1,
            engine_rpm: 2_400.0,
            footsteps: 12,
            landings: 1,
            splashes: 2,
            prompt: "Press E to get out".to_owned(),
            scenario_title: "Controls: driving".to_owned(),
            scenario_text: "Reach 50 km/h.".to_owned(),
            scenario_progress: 0.4,
            scenario_step: (3, 5),
        };
        let bytes = status.encode();
        assert_eq!(message_kind(&bytes), Some(MessageKind::Status));
        assert_eq!(PlayerStatus::decode(&bytes).unwrap(), status);
        let nobody = PlayerStatus::default();
        assert_eq!(PlayerStatus::decode(&nobody.encode()).unwrap(), nobody);
    }

    #[test]
    fn kinds_are_told_apart_and_rubbish_is_refused() {
        assert_eq!(
            message_kind(&Snapshot::default().encode()),
            Some(MessageKind::Snapshot)
        );
        assert_eq!(message_kind(b"OW"), None);
        assert_eq!(message_kind(b"JUNKJUNK"), None);
        assert!(PlayerInput::decode(&PlayerStatus::default().encode()).is_err());
        let mut bytes = PlayerStatus::default().encode();
        bytes.truncate(bytes.len() - 3);
        assert!(PlayerStatus::decode(&bytes).is_err());
        for cut in 0..PlayerInput::default().encode().len() {
            assert!(PlayerInput::decode(&PlayerInput::default().encode()[..cut]).is_err());
        }
    }
}
