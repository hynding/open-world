//! How a player's attempt at a timed scenario stands, as they are told.

use ow_scenario::Medal;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The longest name of a scenario that is read, in bytes.
const MAX_ID_BYTES: usize = 128;

/// An attempt that was finished.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Finish {
    /// How long it took, in seconds.
    pub seconds: f32,
    /// The medal it earned.
    pub medal: Option<Medal>,
}

/// A player's attempt at a timed scenario.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AttemptStatus {
    /// The short name of the scenario.
    pub id: String,
    /// A digest of the scenario and of the rules it is played by. Times can
    /// be set against each other only where it is the same.
    pub course: u32,
    /// Whether the player began it themselves, and so can leave it for what
    /// the session is about.
    pub chosen: bool,
    /// How long the attempt has taken, in seconds. Zero until its first step
    /// is done.
    pub clock_s: f32,
    /// How it ended, while the player is told.
    pub finish: Option<Finish>,
}

impl AttemptStatus {
    pub(crate) fn write(&self, w: &mut ByteWriter) {
        w.string(&self.id);
        w.u32(self.course);
        w.bool(self.chosen);
        w.f32(self.clock_s);
        w.u8(u8::from(self.finish.is_some()));
        if let Some(finish) = self.finish {
            w.f32(finish.seconds);
            let medal = Medal::ALL
                .iter()
                .position(|medal| Some(*medal) == finish.medal);
            w.u8(medal.map_or(0, |place| place as u8 + 1));
        }
    }

    pub(crate) fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let id = r.string()?;
        if id.len() > MAX_ID_BYTES {
            return Err(WireError::BlockTooLarge(id.len() as u64));
        }
        let seconds = |v: f32| if v.is_finite() { v.max(0.0) } else { 0.0 };
        Ok(Self {
            id: id.to_owned(),
            course: r.u32()?,
            chosen: r.bool()?,
            clock_s: seconds(r.f32()?),
            finish: if r.u8()? == 0 {
                None
            } else {
                Some(Finish {
                    seconds: seconds(r.f32()?),
                    medal: match r.u8()? {
                        0 => None,
                        place => Some(
                            *Medal::ALL
                                .get(usize::from(place) - 1)
                                .ok_or(WireError::UnknownTag(place))?,
                        ),
                    },
                })
            },
        })
    }
}
