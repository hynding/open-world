//! What one client is told: only what is near it and has changed.
//!
//! A [`Snapshot`] holds every replicated entity. Sending all of it to
//! every client on every tick does not survive a real network or a
//! real town, so the server keeps a [`PeerView`] for each client and
//! sends [`Update`]s: the entities within the client's interest whose
//! state differs from what that client was last sent. Nothing is
//! acknowledged. Instead every entity a client holds is sent again in
//! full at least once in each refresh period, and a client forgets
//! whatever it has not heard of for the keep period, so a lost message
//! is made good within a second and a lost farewell within a few. While
//! nothing comes at all, nothing is forgotten: the line is gone then, not
//! what is at the other end of it.
//!
//! The client keeps a [`ClientView`]: the last few places of each
//! entity, from which it draws the world a little in the past, moving
//! smoothly between what it was told.

use crate::agreement::{
    Agreement, Asked, Check, Checks, PART_SUM_BYTES, PARTS, PARTS_AT_ONCE, PartSum, Sums,
    entity_sum, look_sum, part_of,
};
use crate::{Appearance, Arrivals, Guise, NetId, ReplicatedEntity, Snapshot};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_rules::rule_struct;
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::collections::{BTreeMap, VecDeque};

/// The version of the update wire format.
pub const UPDATE_FORMAT_VERSION: u32 = 3;
/// The four bytes an update begins with.
pub const UPDATE_MAGIC: [u8; 4] = *b"OWUP";

/// The fewest bytes an entry takes on the wire.
const MIN_ENTRY_BYTES: usize = 1 + 1 + 12 + 8;
/// The bytes an update takes before its first entry, at most.
const HEADER_BYTES: usize =
    4 + 5 + 10 + 4 + 10 + 24 + 5 + 5 + 1 + PARTS_AT_ONCE as usize * PART_SUM_BYTES;
/// In how many updates a client is told to forget an entity.
const FAREWELLS: u8 = 3;
/// How many places of an entity a client keeps to move between: enough for the
/// longest it holds the world back.
const SAMPLES_KEPT: usize = 16;
/// How many ticks a client remembers having heard an update of.
const TICKS_KEPT: usize = 16;
/// The longest a client holds the world back so that late updates are in time,
/// in seconds. What comes later still is not waited for.
const HELD_BACK_MOST_S: f64 = 0.6;
/// How quickly the moment that is drawn moves to where it should be, in seconds
/// a second: back, when updates come too late, and forward, when there is no
/// more need to wait so long. Slow enough that nobody sees things walk faster.
const FALLS_BACK: f64 = 0.25;
const CATCHES_UP: f64 = 0.08;
/// How long without any update a client takes its line to have been down, in
/// seconds. That time does not count towards what it forgets.
const LINE_DOWN_S: f64 = 1.0;
/// An error in the moment drawn over which it is put right at once, in seconds.
const JUMPS_OVER_S: f64 = 1.0;
/// The time over which the server's pace is measured, and how often, in seconds.
const PACE_OVER_S: f64 = 5.0;
const PACE_EVERY_S: f64 = 0.5;
/// A server within this share of its pace is taken to keep it.
const KEEPS_PACE: f64 = 0.05;
/// Nothing is led ahead of what was told when that would have it going
/// faster than this, in metres per second: it has been put somewhere
/// else, not moved there.
const LEAD_CAP_M_S: f64 = 150.0;

rule_struct! {
    /// What a client is sent and how often.
    pub struct ViewRules under "net" {
        /// Entities nearer a client's player than this are sent to it,
        /// in metres.
        interest_m: 1000.0,
        /// An entity at least this large is sent however far away it
        /// is, in metres.
        large_m: 30.0,
        /// How many updates a client is sent each second.
        send_hz: 20.0,
        /// Entities farther than this are sent less often, in metres.
        near_m: 150.0,
        /// A far entity that has changed is sent in one update out of
        /// this many.
        far_every: 4.0,
        /// An entity that has moved or turned by less than this since it
        /// was last sent, as seen from the client's player, in radians, is
        /// not sent until it has gone further or is sent in full. A pixel
        /// of a wide screen is about twice as much.
        unseen_rad: 0.0005,
        /// Every entity a client holds is sent again in full at least
        /// this often, in seconds, unless the client has said since that
        /// it holds the same as the server.
        refresh_seconds: 1.0,
        /// How many sixteenths of what a client holds are compared with
        /// each update, up to 8. With 0 nothing is.
        compared: 2.0,
        /// A client forgets an entity it has not heard of for this
        /// long, in seconds.
        keep_seconds: 5.0,
        /// The most a client is sent, in bytes per second.
        budget_bytes_s: 64000.0,
        /// The least a client is sent, however little its line seems to take,
        /// in bytes per second.
        least_bytes_s: 4000.0,
    }
}

impl ViewRules {
    /// The rules for a client in the same process: everything, every
    /// tick, with no budget.
    pub fn local(tick_hz: f64) -> Self {
        Self {
            interest_m: f64::INFINITY,
            send_hz: tick_hz,
            near_m: f64::INFINITY,
            unseen_rad: 0.0,
            far_every: 1.0,
            budget_bytes_s: f64::INFINITY,
            ..Self::default()
        }
    }

    /// How many ticks pass between one update and the next.
    pub fn send_every_ticks(&self, tick_hz: f64) -> u64 {
        if self.send_hz > 0.0 {
            (tick_hz / self.send_hz).round().max(1.0) as u64
        } else {
            1
        }
    }
}

/// One entity in an update.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// The entity.
    pub id: NetId,
    /// Where it is, in metres from the update's origin.
    pub offset_m: Vec3,
    /// Which way it is turned.
    pub rotation: Quat,
    /// Its scale and what it looks like, when this entry carries them:
    /// the first time, on a change and on a refresh.
    pub look: Option<(Vec3, Appearance, Option<Guise>)>,
}

/// What one client is told at one tick.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Update {
    /// The server tick this describes.
    pub tick: u64,
    /// How many ticks the server runs each second.
    pub tick_hz: f32,
    /// How many ticks a client keeps an entity it hears no more of.
    pub keep_ticks: u64,
    /// The place the entries' offsets are measured from, in metres in
    /// the Earth's frame.
    pub origin_m: DVec3,
    /// The entities sent.
    pub entries: Vec<Entry>,
    /// Entities this client should forget now.
    pub gone: Vec<NetId>,
    /// Checksums of parts of what the client holds once it has taken in
    /// everything of this tick.
    pub sums: Vec<PartSum>,
}

fn pack(v: f32) -> u16 {
    (v.clamp(-1.0, 1.0) * 32767.0).round() as i16 as u16
}

fn unpack(v: u16) -> f32 {
    f32::from(v as i16) / 32767.0
}

impl Entry {
    fn write(&self, w: &mut ByteWriter) {
        w.varint(self.id.0);
        w.u8(u8::from(self.look.is_some()));
        for v in self.offset_m.to_array() {
            w.f32(v);
        }
        for v in self.rotation.to_array() {
            w.u16(pack(v));
        }
        if let Some((scale, appearance, guise)) = &self.look {
            for v in scale.to_array() {
                w.f32(v);
            }
            appearance.write(w);
            Guise::write(*guise, w);
        }
    }

    fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let id = NetId(r.varint()?);
        let flags = r.u8()?;
        if flags > 1 {
            return Err(WireError::UnknownTag(flags));
        }
        let offset_m = Vec3::new(r.f32()?, r.f32()?, r.f32()?);
        let rotation = Quat::from_xyzw(
            unpack(r.u16()?),
            unpack(r.u16()?),
            unpack(r.u16()?),
            unpack(r.u16()?),
        )
        .normalize();
        let look = if flags == 1 {
            let scale = Vec3::new(r.f32()?, r.f32()?, r.f32()?);
            Some((scale, Appearance::read(r)?, Guise::read(r)?))
        } else {
            None
        };
        Ok(Self {
            id,
            offset_m,
            rotation,
            look,
        })
    }

    /// The checksum of it for whoever reads it, when it looks as `look` says. Both ends work
    /// it out from what is on the wire, where some of it is rounded.
    fn sum(&self, origin_m: DVec3, look: u64) -> u64 {
        let rounded = |v: f32| unpack(pack(v));
        let [x, y, z, w] = self.rotation.to_array().map(rounded);
        let rotation = Quat::from_xyzw(x, y, z, w).normalize();
        let place_m = origin_m + self.offset_m.as_dvec3();
        entity_sum(self.id, place_m, rotation, look)
    }

    /// How many bytes it takes, written behind what else is in `scratch`.
    fn wire_bytes(&self, scratch: &mut ByteWriter) -> usize {
        let before = scratch.len();
        self.write(scratch);
        scratch.len() - before
    }
}

impl Update {
    /// Encodes the update to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in UPDATE_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(UPDATE_FORMAT_VERSION));
        w.varint(self.tick);
        w.f32(self.tick_hz);
        w.varint(self.keep_ticks);
        for v in self.origin_m.to_array() {
            w.f64(v);
        }
        w.varint(self.entries.len() as u64);
        for entry in &self.entries {
            entry.write(&mut w);
        }
        w.varint(self.gone.len() as u64);
        for id in &self.gone {
            w.varint(id.0);
        }
        w.u8(self.sums.len().min(usize::from(PARTS_AT_ONCE)) as u8);
        for sum in self.sums.iter().take(usize::from(PARTS_AT_ONCE)) {
            sum.write(&mut w);
        }
        w.into_bytes()
    }

    /// Decodes an update, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        for expected in UPDATE_MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic);
            }
        }
        let version = r.varint()?;
        if version != u64::from(UPDATE_FORMAT_VERSION) {
            return Err(WireError::UnsupportedVersion(
                version.min(u64::from(u32::MAX)) as u32,
            ));
        }
        let tick = r.varint()?;
        let tick_hz = r.f32()?;
        let keep_ticks = r.varint()?;
        let origin_m = DVec3::new(r.f64()?, r.f64()?, r.f64()?);
        let count = r.count(MIN_ENTRY_BYTES)?;
        let mut entries = Vec::with_capacity(count);
        for _ in 0..count {
            entries.push(Entry::read(&mut r)?);
        }
        let count = r.count(1)?;
        let mut gone = Vec::with_capacity(count);
        for _ in 0..count {
            gone.push(NetId(r.varint()?));
        }
        let count = r.u8()?;
        if count > PARTS_AT_ONCE {
            return Err(WireError::UnknownTag(count));
        }
        let mut sums = Vec::with_capacity(usize::from(count));
        for _ in 0..count {
            sums.push(PartSum::read(&mut r)?);
        }
        Ok(Self {
            tick,
            tick_hz,
            keep_ticks,
            origin_m,
            entries,
            gone,
            sums,
        })
    }
}

/// Whether any part of an entity is farther than `least_m` metres from where it
/// was when it stood as `before`.
fn is_seen_to_move(before: &Transform, entity: &ReplicatedEntity, least_m: f64) -> bool {
    let now = &entity.transform;
    let went_m = (now.translation - before.translation).length();
    if went_m > least_m {
        return true;
    }
    // Its ends go round its middle by about the angle times half its size.
    let along: f32 = before
        .rotation
        .to_array()
        .iter()
        .zip(now.rotation.to_array())
        .map(|(a, b)| a * b)
        .sum();
    let turned_rad = 2.0 * f64::from((1.0 - along * along).max(0.0).sqrt());
    went_m + turned_rad * extent_m(entity) * 0.5 > least_m
}

/// The least that a machine reaches from its middle, in metres.
const MACHINE_LEAST_M: f64 = 1.5;

/// How large an entity is drawn, in metres across.
fn extent_m(entity: &ReplicatedEntity) -> f64 {
    let size = match &entity.appearance {
        Appearance::Primitive { size, .. }
        | Appearance::Figure { size, .. }
        | Appearance::Carried { size, .. } => *size,
        Appearance::Hidden | Appearance::Model { .. } | Appearance::Chessmen { .. } => Vec3::ONE,
        Appearance::Screen { size, .. } => Vec3::new(size[0], size[1], 0.0),
        // Its arm reaches far over what it stands on.
        Appearance::Machine { joints, .. } => {
            Vec3::splat(joints.joints()[1].abs().max(MACHINE_LEAST_M) as f32 * 2.0)
        }
    };
    let scale = entity.transform.scale;
    f64::from(
        (size.x * scale.x)
            .max(size.y * scale.y)
            .max(size.z * scale.z),
    )
}

struct Sent {
    transform: Transform,
    appearance: Appearance,
    guise: Option<Guise>,
    /// The tick from which it is to be sent in full again.
    refresh_at: u64,
    /// The tick it was last sent at all.
    told: u64,
    /// The tick it was last sent in full.
    shown: u64,
    /// The last tick of which the client has said that it holds it as it was sent.
    held: u64,
    /// The checksums of how it was sent, and of how it looked.
    sum: u64,
    look: u64,
    /// Whether it had moved when it was last sent. Where it comes to
    /// rest is sent twice, in case the first is lost.
    moving: bool,
    /// Whether it is the client's own player and was new to the client,
    /// or looked different, when it was last sent. It is then sent in
    /// full once more, in case the first is lost: a client that has
    /// never been shown its own player has nothing to follow, and would
    /// wait for the next refresh.
    again: bool,
}

/// What the server remembers having sent one client.
#[derive(Default)]
pub struct PeerView {
    sent: BTreeMap<NetId, Sent>,
    /// Bytes this client may still be sent, carried from earlier sends.
    allowance: f64,
    sends: u64,
    /// The entity that is this client's own player, when it has one.
    own: Option<NetId>,
    /// What it is not shown, in the order of the identifiers.
    hidden: Vec<NetId>,
    /// Entities the client is being told to forget, and in how many
    /// more updates it will be told: a farewell is said several times
    /// in case one is lost.
    farewells: BTreeMap<NetId, u8>,
    /// The checksums of all that was sent.
    sums: Sums,
    asked: Asked,
}

struct Due<'a> {
    entity: &'a ReplicatedEntity,
    full: bool,
    /// Whether the client has not been shown it as it now looks.
    fresh: bool,
    /// Lower goes first.
    rank: (u8, u64),
}

/// The distance at which something has to have waited twice as long as
/// something at the client's feet to go before it, in millimetres.
const CLOSE_MM: u64 = 10_000;

/// The place in the queue of something the client already holds: the
/// longer it has waited and the nearer it is, the sooner it goes. When
/// there is room for everything this is nearest first; when there is
/// not, the far things take turns instead of never being sent.
fn turn_rank(waited_ticks: u64, millimetres: u64) -> u64 {
    let urgency = waited_ticks
        .saturating_mul(1_000_000)
        .saturating_mul(CLOSE_MM)
        / (CLOSE_MM + millimetres);
    u64::MAX - urgency
}

/// How many ticks after a client was first shown something it is sent in full
/// again: after that it is every `refresh_ticks`. Each thing has a time of its
/// own, for what comes into view together would otherwise be sent again
/// together for good, and a slow line be full for a moment every time.
fn first_refresh_after(id: NetId, refresh_ticks: u64) -> u64 {
    // Neighbouring numbers come out far apart (Knuth's multiplicative hash).
    let mixed = id.0.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32;
    1 + ((mixed * refresh_ticks.min(u64::from(u32::MAX))) >> 32)
}

impl PeerView {
    /// A view of a client that has been sent nothing.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many entities this client holds, as far as the server knows.
    pub fn held(&self) -> usize {
        self.sent.len()
    }

    /// Says which entity is this client's own player. It is told to
    /// the client twice when it is new, in case the first is lost.
    pub fn set_own(&mut self, own: Option<NetId>) {
        self.own = own;
    }

    /// Says which entities this client is not shown, wherever they are, in the order of their
    /// identifiers. Those it has been told of are gone for it from its next update on.
    pub fn set_hidden(&mut self, hidden: &[NetId]) {
        if self.hidden != hidden {
            self.hidden = hidden.to_vec();
        }
    }

    /// What to send this client now: the entities of `snapshot` within
    /// its interest that it has not been told about as they are. `eye`
    /// is where its player is; with none, everything is of interest.
    /// No update is larger than `max_bytes`. Entities the budget has no
    /// room for wait for a later send.
    pub fn updates(
        &mut self,
        snapshot: &Snapshot,
        eye: Option<DVec3>,
        rules: &ViewRules,
        tick_hz: f64,
        max_bytes: usize,
    ) -> Vec<Update> {
        let tick = snapshot.tick;
        let every = rules.send_every_ticks(tick_hz);
        let refresh_ticks = (rules.refresh_seconds * tick_hz).max(1.0) as u64;
        let far_every = rules.far_every.max(1.0) as u64;
        let keep_ticks = (rules.keep_seconds * tick_hz).max(1.0) as u64;
        self.sends += 1;
        self.allowance = (self.allowance + rules.budget_bytes_s * every as f64 / tick_hz)
            .min(rules.budget_bytes_s.max(0.0));

        // Both are in the order of the identifiers, so one walk along them together finds
        // what was sent of each and which are there no more.
        let mut entities: Vec<&ReplicatedEntity> = snapshot.entities.iter().collect();
        if !entities.is_sorted_by_key(|entity| entity.id) {
            entities.sort_by_key(|entity| entity.id);
        }
        let mut sent = self.sent.iter().peekable();
        let mut gone: Vec<NetId> = Vec::new();
        let mut due: Vec<Due<'_>> = Vec::new();
        for entity in entities {
            if !self.hidden.is_empty() && self.hidden.binary_search(&entity.id).is_ok() {
                continue;
            }
            let distance = eye.map_or(0.0, |eye| (entity.transform.translation - eye).length());
            if distance > rules.interest_m && extent_m(entity) < rules.large_m {
                continue;
            }
            while let Some((id, _)) = sent.next_if(|(id, _)| **id < entity.id) {
                gone.push(*id);
            }
            let known = sent.next_if(|(id, _)| **id == entity.id);
            // Whatever has come back is not to be forgotten after all.
            if known.is_none() && !self.farewells.is_empty() {
                self.farewells.remove(&entity.id);
            }
            let millimetres = (distance * 1000.0).min(1e15) as u64;
            // What has waited so long that the client has forgotten it
            // is new to the client again.
            let held = known
                .map(|(_, sent)| sent)
                .filter(|sent| tick.saturating_sub(sent.told.max(sent.held)) < keep_ticks);
            match held {
                None => due.push(Due {
                    entity,
                    full: true,
                    fresh: true,
                    rank: (0, millimetres),
                }),
                Some(sent) => {
                    let looks = sent.appearance != entity.appearance
                        || sent.guise != entity.guise
                        || sent.transform.scale != entity.transform.scale;
                    let stale = tick >= sent.refresh_at;
                    let moved = sent.transform != entity.transform
                        && is_seen_to_move(&sent.transform, entity, distance * rules.unseen_rad);
                    let turn = distance <= rules.near_m
                        || (self.sends + entity.id.0).is_multiple_of(far_every);
                    if looks {
                        due.push(Due {
                            entity,
                            full: true,
                            fresh: true,
                            rank: (0, millimetres),
                        });
                    } else if sent.again {
                        due.push(Due {
                            entity,
                            full: true,
                            fresh: false,
                            rank: (0, millimetres),
                        });
                    } else if (moved && turn) || (sent.transform == entity.transform && sent.moving)
                    {
                        due.push(Due {
                            entity,
                            full: stale,
                            fresh: false,
                            rank: (1, turn_rank(tick.saturating_sub(sent.told), millimetres)),
                        });
                    } else if stale {
                        due.push(Due {
                            entity,
                            full: true,
                            fresh: false,
                            rank: (1, turn_rank(tick.saturating_sub(sent.told), millimetres)),
                        });
                    }
                }
            }
        }
        due.sort_by_key(|due| (due.rank, due.entity.id));

        gone.extend(sent.map(|(id, _)| *id));
        for id in &gone {
            if let Some(sent) = self.sent.remove(id) {
                self.sums.replace(*id, Some(sent.sum), None);
            }
            self.farewells.insert(*id, FAREWELLS);
        }
        let gone: Vec<NetId> = self.farewells.keys().copied().collect();
        self.farewells.retain(|_, left| {
            *left -= 1;
            *left > 0
        });

        let origin_m = eye
            .or_else(|| snapshot.entities.first().map(|e| e.transform.translation))
            .unwrap_or(DVec3::ZERO);
        let blank = |gone: Vec<NetId>| Update {
            tick,
            tick_hz: tick_hz as f32,
            keep_ticks: (rules.keep_seconds * tick_hz).max(1.0) as u64,
            origin_m,
            entries: Vec::new(),
            gone,
            sums: Vec::new(),
        };
        let room = max_bytes.saturating_sub(HEADER_BYTES + gone.len() * 10);
        let mut updates = vec![blank(gone)];
        let mut used = 0;
        let mut scratch = ByteWriter::new();
        for due in due {
            let entry = Entry {
                id: due.entity.id,
                offset_m: (due.entity.transform.translation - origin_m).as_vec3(),
                rotation: due.entity.transform.rotation,
                look: due.full.then(|| {
                    let entity = due.entity;
                    let scale = entity.transform.scale;
                    (scale, entity.appearance.clone(), entity.guise)
                }),
            };
            let bytes = entry.wire_bytes(&mut scratch);
            if bytes as f64 > self.allowance {
                // The rest wait their turn; nearer things went first.
                break;
            }
            self.allowance -= bytes as f64;
            if used + bytes > room && used > 0 {
                updates.push(blank(Vec::new()));
                used = 0;
            }
            used += bytes;
            let before = self.sent.get(&entry.id);
            let look = match (&entry.look, before) {
                (Some((scale, appearance, guise)), before) => before
                    .filter(|_| !due.fresh)
                    .map_or_else(|| look_sum(*scale, appearance, *guise), |sent| sent.look),
                (None, Some(sent)) => sent.look,
                (None, None) => 0,
            };
            let sum = entry.sum(origin_m, look);
            self.sums
                .replace(entry.id, before.map(|sent| sent.sum), Some(sum));
            let shown = before.filter(|_| !due.full).map_or(tick, |sent| sent.shown);
            let held = before.filter(|_| !due.fresh).map_or(0, |sent| sent.held);
            let moving = before.is_some_and(|sent| sent.transform != due.entity.transform);
            let refresh_at = match before {
                Some(sent) if !due.full => sent.refresh_at,
                Some(_) if !due.fresh => tick + refresh_ticks,
                _ => tick + first_refresh_after(entry.id, refresh_ticks),
            };
            let now = Sent {
                transform: due.entity.transform,
                appearance: due.entity.appearance.clone(),
                guise: due.entity.guise,
                refresh_at,
                told: tick,
                shown,
                held,
                sum,
                look,
                moving,
                again: due.fresh && self.own == Some(entry.id),
            };
            self.sent.insert(entry.id, now);
            if let Some(update) = updates.last_mut() {
                update.entries.push(entry);
            }
        }
        let parts = self.asked.ask(tick, rules.compared.max(0.0) as u8);
        if let Some(update) = updates.last_mut() {
            let sums = parts.into_iter().map(|part| self.sums.of(part));
            update.sums = sums.collect();
        }
        updates
    }

    /// Takes in what the client says of its last checks, at `tick`. What it holds as it was
    /// sent is not sent in full again for a while, and what it does not hold so is at once.
    pub fn heard(&mut self, checks: &Checks, tick: u64, rules: &ViewRules, tick_hz: f64) {
        let refresh_at = tick + (rules.refresh_seconds * tick_hz).max(1.0) as u64;
        // All that was sent is gone through once for all the parts that were answered.
        let mut of_part: [Vec<(u64, bool)>; PARTS as usize] = Default::default();
        for (asked_at, part, same) in self.asked.answers(checks) {
            if let Some(answers) = of_part.get_mut(usize::from(part)) {
                answers.push((asked_at, same));
            }
        }
        if of_part.iter().all(Vec::is_empty) {
            return;
        }
        for (id, sent) in &mut self.sent {
            for (asked_at, same) in of_part.get(part_of(*id)).into_iter().flatten() {
                // What was shown after that is not part of it.
                if sent.shown > *asked_at {
                    continue;
                }
                if *same {
                    sent.held = sent.held.max(*asked_at);
                    sent.refresh_at = sent.refresh_at.max(refresh_at);
                } else {
                    sent.refresh_at = 0;
                }
            }
        }
    }

    /// How often this client has said that it holds what was sent, and how often that it does
    /// not.
    pub fn agreement(&self) -> Agreement {
        self.asked.agreement()
    }
}

#[derive(Debug, Clone, Copy)]
struct Sample {
    tick: u64,
    place_m: DVec3,
    rotation: Quat,
}

struct Held {
    scale: Vec3,
    appearance: Appearance,
    guise: Option<Guise>,
    samples: VecDeque<Sample>,
    /// The checksums of how it was last told to be, and of how it looks.
    sum: u64,
    look: u64,
    /// The tick of the last update that spoke of it.
    heard: u64,
    /// How many ticks went by since then in which nothing came at all.
    silent_ticks: u64,
}

impl Held {
    /// Where the entity is at a tick, moving between what was told.
    /// Past the last place told it stays there, unless `lead_ticks`
    /// lets it carry on as it was going for that many ticks.
    fn at(&self, tick: f64, tick_hz: f64, lead_ticks: f64) -> Option<(DVec3, Quat)> {
        let last = self.samples.back()?;
        if tick >= last.tick as f64 {
            let before = self.samples.iter().rev().nth(1);
            let ahead = (tick - last.tick as f64).min(lead_ticks);
            if let Some(before) = before.filter(|_| ahead > 0.0) {
                let ticks = (last.tick - before.tick) as f64;
                let step = last.place_m - before.place_m;
                if ticks > 0.0 && step.length() * tick_hz / ticks <= LEAD_CAP_M_S {
                    return Some((last.place_m + step * (ahead / ticks), last.rotation));
                }
            }
            return Some((last.place_m, last.rotation));
        }
        let mut after = last;
        for sample in self.samples.iter().rev().skip(1) {
            if tick >= sample.tick as f64 {
                let span = (after.tick - sample.tick) as f64;
                let share = if span > 0.0 {
                    (tick - sample.tick as f64) / span
                } else {
                    1.0
                };
                return Some((
                    sample.place_m + (after.place_m - sample.place_m) * share,
                    sample.rotation.slerp(after.rotation, share as f32),
                ));
            }
            after = sample;
        }
        Some((after.place_m, after.rotation))
    }
}

/// What a client has been told, and the world it draws from that.
pub struct ClientView {
    held: BTreeMap<NetId, Held>,
    newest_tick: u64,
    tick_hz: f64,
    keep_ticks: u64,
    /// Seconds since the newest tick was heard of.
    since_s: f64,
    /// The usual number of ticks between one update and the next.
    gap_ticks: f64,
    updates: u64,
    /// This client's own time, in seconds.
    now_s: f64,
    /// When the newest tick was, in seconds, by a clock that goes as fast as the
    /// server does.
    newest_s: f64,
    /// How fast the server goes, as a share of what it should.
    pace: f64,
    /// The newest tick at some moments of late, from which the pace is told.
    paces: VecDeque<(f64, u64)>,
    arrivals: Arrivals,
    /// The ticks of the last updates.
    ticks: VecDeque<u64>,
    /// How long an update is taken to have been under way, by the two clocks,
    /// and how long the world is held back besides, in seconds: both as they are
    /// drawn with, on their way to what `arrivals` says. `None` until something
    /// has come.
    drawn_with: Option<(f64, f64)>,
    /// The checksums of all that is held.
    sums: Sums,
    /// The newest checksums the server has sent and the tick they are of: compared when something
    /// of a later tick comes, for then all of that tick has come that will.
    asked: Option<(u64, Vec<PartSum>)>,
    checks: Checks,
    agreement: Agreement,
}

impl Default for ClientView {
    fn default() -> Self {
        Self {
            held: BTreeMap::new(),
            newest_tick: 0,
            tick_hz: 60.0,
            keep_ticks: u64::MAX,
            since_s: 0.0,
            gap_ticks: 1.0,
            updates: 0,
            now_s: 0.0,
            newest_s: 0.0,
            pace: 1.0,
            paces: VecDeque::new(),
            arrivals: Arrivals::default(),
            ticks: VecDeque::new(),
            drawn_with: None,
            sums: Sums::default(),
            asked: None,
            checks: Checks::default(),
            agreement: Agreement::default(),
        }
    }
}

impl ClientView {
    /// A view that has been told nothing.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many updates have been taken in.
    pub fn updates(&self) -> u64 {
        self.updates
    }

    /// Whether an update of this tick has arrived lately.
    pub fn has_heard(&self, tick: u64) -> bool {
        self.ticks.contains(&tick)
    }

    /// Where an entity was by a tick, in Earth-centred metres, and how it was
    /// turned: as the server said then, or before if it had not moved since.
    pub fn told_by(&self, id: NetId, tick: u64) -> Option<(DVec3, Quat)> {
        let samples = &self.held.get(&id)?.samples;
        let sample = samples.iter().rev().find(|sample| sample.tick <= tick)?;
        Some((sample.place_m, sample.rotation))
    }

    /// What came of the last checks of whether it holds what the server says it should, for
    /// the next report.
    pub fn checks(&self) -> Checks {
        self.checks
    }

    /// How many of all those checks came out the same, and how many did not.
    pub fn agreement(&self) -> Agreement {
        self.agreement
    }

    /// Compares what is held with the checksums that wait for it, before anything of `tick` is
    /// taken in.
    fn compare(&mut self, tick: u64) {
        let Some((asked_at, asked)) = self.asked.take_if(|(asked_at, _)| *asked_at < tick) else {
            return;
        };
        let mut check = Check {
            tick: asked_at,
            same: 0,
        };
        for (bit, sum) in asked.iter().enumerate() {
            if self.sums.of(sum.part) != *sum {
                self.agreement.different += 1;
                continue;
            }
            self.agreement.same += 1;
            check.same |= 1 << bit;
            // All of it is as it was then, which is as good as having heard of it.
            for (id, held) in &mut self.held {
                if part_of(*id) == usize::from(sum.part) && held.heard < asked_at {
                    (held.heard, held.silent_ticks) = (asked_at, 0);
                }
            }
        }
        self.checks.push(check);
    }

    /// How long ago the newest tick was heard of, in seconds.
    pub fn since_newest_s(&self) -> f64 {
        self.since_s
    }

    /// Where an entity was when the server last spoke of it, in
    /// Earth-centred metres.
    pub fn newest_place(&self, id: NetId) -> Option<DVec3> {
        Some(self.held.get(&id)?.samples.back()?.place_m)
    }

    /// Everything that is held: where it was when the server last spoke of it, in Earth-centred
    /// metres, at which tick that was, and how it looks as a number.
    pub fn newest(&self) -> impl Iterator<Item = (NetId, DVec3, u64, u64)> + '_ {
        let held = self.held.iter();
        held.filter_map(|(id, it)| Some((*id, it.samples.back()?.place_m, it.heard, it.look)))
    }

    /// The server's ticks in a second, as it last said.
    pub fn tick_hz(&self) -> f64 {
        self.tick_hz
    }

    /// The newest server tick heard of.
    pub fn newest_tick(&self) -> u64 {
        self.newest_tick
    }

    /// How many entities are held.
    pub fn len(&self) -> usize {
        self.held.len()
    }

    /// Whether nothing is held.
    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    /// How far in the past the world is drawn, in seconds: nothing
    /// when updates come every tick, otherwise two of their gaps, or longer
    /// when they arrive unevenly.
    pub fn delay_seconds(&self) -> f64 {
        if self.gap_ticks <= 1.5 {
            0.0
        } else {
            self.drawn_with
                .map_or(self.wanted_delay_s(), |(_, held_back_s)| held_back_s)
                * self.pace
        }
    }

    /// Ticks the server makes in a second of this client's.
    fn real_hz(&self) -> f64 {
        self.tick_hz * self.pace
    }

    fn wanted_delay_s(&self) -> f64 {
        let gap_s = self.gap_ticks / self.real_hz();
        (gap_s * 1.5 + self.arrivals.spread_s())
            .min(HELD_BACK_MOST_S)
            .max(gap_s * 2.0)
    }

    /// Takes in one update. Updates may arrive in any order.
    pub fn apply(&mut self, update: &Update) {
        self.updates += 1;
        self.compare(update.tick);
        if !self.ticks.contains(&update.tick) {
            self.ticks.push_back(update.tick);
            if self.ticks.len() > TICKS_KEPT {
                self.ticks.pop_front();
            }
        }
        if update.tick_hz > 0.0 {
            self.tick_hz = f64::from(update.tick_hz);
        }
        self.keep_ticks = update.keep_ticks.max(1);
        if update.tick >= self.newest_tick && !update.sums.is_empty() {
            self.asked = Some((update.tick, update.sums.clone()));
        }
        if update.tick > self.newest_tick {
            let gap_ticks = update.tick - self.newest_tick;
            if gap_ticks as f64 > LINE_DOWN_S * self.tick_hz {
                for held in self.held.values_mut() {
                    held.silent_ticks += gap_ticks;
                }
            }
            if self.newest_tick > 0 {
                let gap = (update.tick - self.newest_tick) as f64;
                // A lost update doubles one gap; the usual gap moves slowly.
                self.gap_ticks += (gap.min(self.gap_ticks * 2.0 + 1.0) - self.gap_ticks) * 0.1;
            }
            if self.newest_tick > 0 {
                self.newest_s += (update.tick - self.newest_tick) as f64 / self.real_hz();
            }
            self.newest_tick = update.tick;
            self.since_s = 0.0;
        }
        let before = (self.newest_tick - update.tick) as f64 / self.real_hz();
        self.arrivals.came(self.now_s, self.newest_s - before);
        for entry in &update.entries {
            let sample = Sample {
                tick: update.tick,
                place_m: update.origin_m + entry.offset_m.as_dvec3(),
                rotation: entry.rotation,
            };
            let held = match (self.held.get_mut(&entry.id), &entry.look) {
                (Some(held), _) => held,
                (None, Some((scale, appearance, guise))) => {
                    self.held.entry(entry.id).or_insert_with(|| Held {
                        scale: *scale,
                        appearance: appearance.clone(),
                        guise: *guise,
                        samples: VecDeque::new(),
                        sum: 0,
                        look: 0,
                        heard: update.tick,
                        silent_ticks: 0,
                    })
                }
                // Not known and not described: its refresh will come.
                (None, None) => continue,
            };
            if update.tick < held.heard {
                // It says nothing new of how it is, but shows the way it went.
                let after = held.samples.partition_point(|held| held.tick < update.tick);
                if after > 0
                    && held
                        .samples
                        .get(after)
                        .is_some_and(|s| s.tick != update.tick)
                {
                    held.samples.insert(after, sample);
                    if held.samples.len() > SAMPLES_KEPT {
                        held.samples.pop_front();
                    }
                }
                continue;
            }
            (held.heard, held.silent_ticks) = (update.tick, 0);
            if let Some((scale, appearance, guise)) = &entry.look {
                (held.scale, held.guise) = (*scale, *guise);
                held.look = look_sum(*scale, appearance, *guise);
                if held.appearance != *appearance {
                    held.appearance = appearance.clone();
                }
            }
            if held
                .samples
                .back()
                .is_none_or(|last| last.tick < update.tick)
            {
                held.samples.push_back(sample);
                if held.samples.len() > SAMPLES_KEPT {
                    held.samples.pop_front();
                }
            }
            let sum = entity_sum(entry.id, sample.place_m, sample.rotation, held.look);
            self.sums.replace(entry.id, Some(held.sum), Some(sum));
            held.sum = sum;
        }
        for id in &update.gone {
            if self
                .held
                .get(id)
                .is_some_and(|held| held.heard <= update.tick)
                && let Some(held) = self.held.remove(id)
            {
                self.sums.replace(*id, Some(held.sum), None);
            }
        }
        let (newest, keep) = (self.newest_tick, self.keep_ticks);
        let sums = &mut self.sums;
        self.held.retain(|id, held| {
            let stays = newest.saturating_sub(held.heard + held.silent_ticks) <= keep;
            if !stays {
                sums.replace(*id, Some(held.sum), None);
            }
            stays
        });
    }

    /// Moves the view's own time on by `seconds`.
    pub fn advance(&mut self, seconds: f64) {
        let seconds = seconds.max(0.0);
        self.since_s += seconds;
        self.now_s += seconds;
        self.measure_pace();
        let Some(way_s) = self.arrivals.soonest_s() else {
            return;
        };
        let wanted = (way_s, self.wanted_delay_s());
        let drawn = self.drawn_with.get_or_insert(wanted);
        let nearer = |from: f64, to: f64| {
            let by = to - from;
            if by.abs() > JUMPS_OVER_S {
                to
            } else {
                from + by.clamp(-CATCHES_UP * seconds, FALLS_BACK * seconds)
            }
        };
        *drawn = (nearer(drawn.0, wanted.0), nearer(drawn.1, wanted.1));
    }

    /// Finds out how fast the server really goes: one with too much to do falls
    /// behind, and is then not to be drawn as if it kept up.
    ///
    /// None goes faster than it should. When more comes than that, what was held
    /// up on the way is catching up, as it does behind the first long message
    /// over a slow line, and says nothing of the server.
    fn measure_pace(&mut self) {
        let last_s = self.paces.back().map(|(at_s, _)| *at_s);
        // Just after something came, so that a line gone quiet is not taken for a
        // server that stands still.
        if self.newest_tick == 0
            || self.since_s > PACE_EVERY_S * 0.2
            || last_s.is_some_and(|last_s| self.now_s - last_s < PACE_EVERY_S)
        {
            return;
        }
        self.paces.push_back((self.now_s, self.newest_tick));
        while self
            .paces
            .front()
            .is_some_and(|(at_s, _)| self.now_s - at_s > PACE_OVER_S)
        {
            self.paces.pop_front();
        }
        let Some((from_s, from)) = self.paces.front().copied() else {
            return;
        };
        if self.now_s - from_s < PACE_OVER_S * 0.4 {
            return;
        }
        let ticks = self.newest_tick.saturating_sub(from) as f64;
        let pace = (ticks / self.tick_hz / (self.now_s - from_s)).clamp(0.1, 1.0);
        self.pace = if (pace - 1.0).abs() < KEEPS_PACE {
            1.0
        } else {
            pace
        };
    }

    /// The server's tick that everyone but the client's own player is
    /// drawn at now, or 0 when nothing is held back.
    pub fn drawn_tick(&self) -> u64 {
        let delay_ticks = self.delay_seconds() * self.tick_hz;
        if delay_ticks <= 0.0 {
            return 0;
        }
        (self.now_tick() - delay_ticks).max(0.0).round() as u64
    }

    /// How many seconds after a tick of the server the moment being drawn
    /// is, negative if it is before it: the moment the client's own player
    /// is drawn at with `own`, and everyone else's without.
    pub fn seconds_after(&self, tick: u64, own: bool) -> f64 {
        let held_back = if own { 0.0 } else { self.delay_seconds() };
        (self.now_tick() - tick as f64) / self.tick_hz.max(1.0) - held_back
    }

    /// The server's time at the moment being drawn, in seconds of play:
    /// the moment the client's own player is drawn at with `own`, and
    /// everyone else's without.
    pub fn seconds(&self, own: bool) -> f64 {
        self.seconds_after(0, own)
    }

    /// The tick the server is taken to have reached when what arrives now
    /// was sent: from when updates arrive that are not held up on the way, so
    /// that one that is late does not hold the world up. If updates
    /// stop, the world stops rather than running on.
    fn now_tick(&self) -> f64 {
        let newest = self.newest_tick as f64;
        let Some((way_s, held_back_s)) = self.drawn_with.filter(|_| self.gap_ticks > 1.5) else {
            return newest + (self.since_s * self.tick_hz).min(self.gap_ticks * 2.0);
        };
        let since_s = self.now_s - way_s - self.newest_s;
        let most = (held_back_s * self.real_hz()).max(self.gap_ticks * 2.0);
        (newest + (since_s * self.real_hz()).min(most)).max(0.0)
    }

    /// The world to draw now. Everything is drawn a little in the past
    /// (see [`Self::delay_seconds`]) except `lead`, the client's own
    /// player, which is drawn where it was last said to be and carried
    /// on from there as it was going.
    pub fn snapshot(&self, lead: Option<NetId>) -> Snapshot {
        let now = self.now_tick();
        let delay_ticks = self.delay_seconds() * self.tick_hz;
        let drawn = now - delay_ticks;
        let entities = self
            .held
            .iter()
            .filter_map(|(id, held)| {
                let (place_m, rotation) = if Some(*id) == lead && delay_ticks > 0.0 {
                    held.at(now, self.tick_hz, self.gap_ticks * 1.5)
                } else {
                    held.at(drawn, self.tick_hz, 0.0)
                }?;
                Some(ReplicatedEntity {
                    id: *id,
                    transform: Transform {
                        translation: place_m,
                        rotation,
                        scale: held.scale,
                    },
                    appearance: held.appearance.clone(),
                    guise: held.guise,
                })
            })
            .collect();
        Snapshot {
            tick: self.newest_tick,
            entities,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PrimitiveShape;

    const HZ: f64 = 60.0;

    fn thing(id: u64, east_m: f64) -> ReplicatedEntity {
        ReplicatedEntity {
            id: NetId(id),
            transform: Transform::from_translation(DVec3::new(east_m, 0.0, 0.0)),
            appearance: Appearance::Primitive {
                shape: PrimitiveShape::Cuboid,
                size: Vec3::ONE,
                color: [1.0, 0.0, 0.0, 1.0],
            },
            guise: None,
        }
    }

    fn world(tick: u64, things: Vec<ReplicatedEntity>) -> Snapshot {
        Snapshot {
            tick,
            entities: things,
        }
    }

    fn remote() -> ViewRules {
        ViewRules::default()
    }

    fn entries(updates: &[Update]) -> usize {
        updates.iter().map(|update| update.entries.len()).sum()
    }

    #[test]
    fn updates_round_trip_and_reject_damage() {
        let update = Update {
            tick: 77,
            tick_hz: 60.0,
            keep_ticks: 300,
            origin_m: DVec3::new(-2.5e6, -4.6e6, 3.5e6),
            entries: vec![
                Entry {
                    id: NetId(3),
                    offset_m: Vec3::new(1.5, -2.25, 900.0),
                    rotation: Quat::IDENTITY,
                    look: None,
                },
                Entry {
                    id: NetId(900),
                    offset_m: Vec3::ZERO,
                    rotation: Quat::IDENTITY,
                    look: Some((Vec3::splat(2.0), thing(1, 0.0).appearance, None)),
                },
            ],
            gone: vec![NetId(5), NetId(6)],
            sums: vec![Sums::default().of(3)],
        };
        let bytes = update.encode();
        assert_eq!(Update::decode(&bytes).unwrap(), update);
        for len in 0..bytes.len() {
            assert!(Update::decode(&bytes[..len]).is_err(), "length {len}");
        }
        let mut rng = ow_math::SeededRng::new(5);
        for _ in 0..2_000 {
            let mut copy = bytes.clone();
            let at = rng.index(copy.len());
            copy[at] = rng.next_u64() as u8;
            let _ = Update::decode(&copy);
        }
    }

    #[test]
    fn a_turned_thing_keeps_its_heading_to_a_tenth_of_a_degree() {
        let turned = Quat::from_yaw_pitch_roll(1.234, 0.3, -0.2);
        let entry = Entry {
            id: NetId(1),
            offset_m: Vec3::ZERO,
            rotation: turned,
            look: None,
        };
        let mut w = ByteWriter::new();
        entry.write(&mut w);
        let bytes = w.into_bytes();
        let back = Entry::read(&mut ByteReader::new(&bytes)).unwrap();
        let dot = turned
            .to_array()
            .iter()
            .zip(back.rotation.to_array())
            .map(|(a, b)| f64::from(*a) * f64::from(b))
            .sum::<f64>()
            .abs();
        // The cosine of half of a tenth of a degree.
        assert!(dot > 1.0 - 3.8e-7, "{dot}");
    }

    #[test]
    fn a_clients_own_player_is_shown_to_it_twice() {
        let mut view = PeerView::new();
        let rules = remote();
        let eye = Some(DVec3::ZERO);
        let things = vec![thing(1, 10.0), thing(2, 20.0)];
        view.set_own(Some(NetId(2)));
        let first = view.updates(&world(3, things.clone()), eye, &rules, HZ, 1 << 20);
        assert_eq!(entries(&first), 2);
        // Nothing moved, and the client's own player is sent in full
        // once more, in case the first was lost.
        let again = view.updates(&world(6, things.clone()), eye, &rules, HZ, 1 << 20);
        assert_eq!(entries(&again), 1);
        assert_eq!(again[0].entries[0].id, NetId(2));
        assert!(again[0].entries[0].look.is_some());
        // And then no more.
        let quiet = view.updates(&world(9, things), eye, &rules, HZ, 1 << 20);
        assert_eq!(entries(&quiet), 0);
    }

    #[test]
    fn only_what_is_near_and_changed_is_sent() {
        let mut view = PeerView::new();
        let rules = remote();
        let eye = Some(DVec3::ZERO);
        let things = vec![thing(1, 10.0), thing(2, 20.0), thing(3, 5_000.0)];
        let first = view.updates(&world(3, things.clone()), eye, &rules, HZ, 1 << 20);
        // The far one is not of interest.
        assert_eq!(entries(&first), 2);
        assert!(first[0].entries.iter().all(|entry| entry.look.is_some()));
        // Nothing moved: nothing is sent.
        let quiet = view.updates(&world(6, things.clone()), eye, &rules, HZ, 1 << 20);
        assert_eq!(entries(&quiet), 0);
        // One moves: it alone is sent, without its look.
        let mut moved = things.clone();
        moved[0] = thing(1, 11.0);
        let next = view.updates(&world(9, moved.clone()), eye, &rules, HZ, 1 << 20);
        assert_eq!(entries(&next), 1);
        assert!(next[0].entries[0].look.is_none());
        // Where it came to rest is sent once more, and then no more.
        let rest = view.updates(&world(12, moved.clone()), eye, &rules, HZ, 1 << 20);
        assert_eq!(entries(&rest), 1);
        let quiet = view.updates(&world(15, moved.clone()), eye, &rules, HZ, 1 << 20);
        assert_eq!(entries(&quiet), 0);
        // After the refresh period everything held is sent again in full.
        let later = view.updates(&world(80, moved.clone()), eye, &rules, HZ, 1 << 20);
        assert_eq!(entries(&later), 2);
        assert!(later[0].entries.iter().all(|entry| entry.look.is_some()));
        // One leaves the world and is said to be gone.
        moved.remove(1);
        let after = view.updates(&world(83, moved.clone()), eye, &rules, HZ, 1 << 20);
        assert_eq!(after[0].gone, vec![NetId(2)]);
        assert_eq!(view.held(), 1);
        // The farewell is said three times in all, in case one is lost.
        let again = view.updates(&world(86, moved.clone()), eye, &rules, HZ, 1 << 20);
        assert_eq!(again[0].gone, vec![NetId(2)]);
        let _ = view.updates(&world(89, moved.clone()), eye, &rules, HZ, 1 << 20);
        let quiet = view.updates(&world(92, moved), eye, &rules, HZ, 1 << 20);
        assert!(quiet[0].gone.is_empty());
    }

    #[test]
    fn what_a_client_is_not_shown_is_gone_for_it_and_comes_back() {
        let mut view = PeerView::new();
        let rules = remote();
        let things = world(3, vec![thing(1, 10.0), thing(2, 20.0)]);
        view.set_hidden(&[NetId(2)]);
        let first = view.updates(&things, Some(DVec3::ZERO), &rules, HZ, 1 << 20);
        let told = |updates: &[Update]| -> Vec<NetId> {
            let entries = updates.iter().flat_map(|update| &update.entries);
            entries.map(|entry| entry.id).collect()
        };
        assert_eq!(told(&first), [NetId(1)]);
        view.set_hidden(&[NetId(1)]);
        let things = world(6, things.entities);
        let next = view.updates(&things, Some(DVec3::ZERO), &rules, HZ, 1 << 20);
        assert_eq!(told(&next), [NetId(2)]);
        assert_eq!(next[0].gone, [NetId(1)]);
    }

    #[test]
    fn what_nobody_sees_move_waits_until_it_has_gone_further() {
        let mut view = PeerView::new();
        let rules = remote();
        let eye = Some(DVec3::ZERO);
        let mut sent = 0;
        // A boat 100 m off that bobs a centimetre, and one that sails.
        for update in 0..10_u32 {
            let bobs = 100.0 + f64::from(update % 2) * 0.01;
            let sails = 100.0 + f64::from(update) * 0.2;
            let things = vec![thing(1, bobs), thing(2, sails)];
            let tick = 3 + u64::from(update) * 3;
            let updates = view.updates(&world(tick, things), eye, &rules, HZ, 1 << 20);
            sent += entries(&updates);
        }
        assert_eq!(sent, 2 + 9);
        // Someone beside it sees it bob.
        let near = Some(DVec3::new(98.0, 0.0, 0.0));
        let things = vec![thing(1, 100.0), thing(2, 101.8)];
        let mut view = PeerView::new();
        let _ = view.updates(&world(3, things.clone()), near, &rules, HZ, 1 << 20);
        let mut bobbed = things;
        bobbed[0] = thing(1, 100.01);
        let updates = view.updates(&world(6, bobbed), near, &rules, HZ, 1 << 20);
        assert_eq!(entries(&updates), 1);
    }

    #[test]
    fn something_large_is_sent_from_far_away_and_far_things_less_often() {
        let rules = remote();
        let eye = Some(DVec3::ZERO);
        let mut sheet = thing(1, 5_000.0);
        sheet.transform.scale = Vec3::splat(3_000.0);
        let mut view = PeerView::new();
        let first = view.updates(&world(3, vec![sheet]), eye, &rules, HZ, 1 << 20);
        assert_eq!(entries(&first), 1);

        // A far thing that moves on every send goes in one send of four;
        // a near one in every send.
        let mut view = PeerView::new();
        let (mut near, mut far) = (0, 0);
        for send in 0..40u64 {
            let things = vec![thing(1, 10.0 + send as f64), thing(2, 500.0 + send as f64)];
            let updates = view.updates(&world(3 * send + 3, things), eye, &rules, HZ, 1 << 20);
            for entry in updates.iter().flat_map(|update| &update.entries) {
                if entry.id == NetId(1) {
                    near += 1;
                } else {
                    far += 1;
                }
            }
        }
        assert_eq!(near, 40);
        assert!((10..=16).contains(&far), "{far}");
    }

    #[test]
    fn what_came_into_view_together_is_not_sent_again_together() {
        let things: Vec<_> = (0..60).map(|i| thing(i * 3 + 1, i as f64)).collect();
        let rules = remote();
        let mut view = PeerView::new();
        let mut most = 0;
        let mut full = BTreeMap::<NetId, Vec<u64>>::new();
        for tick in (0..600).step_by(3) {
            let updates = view.updates(&world(tick, things.clone()), None, &rules, HZ, 1_200);
            // The first two updates show them for the first time, as the budget allows.
            if tick > 3 {
                most = most.max(entries(&updates));
            }
            for entry in updates.iter().flat_map(|update| &update.entries) {
                assert!(entry.look.is_some());
                full.entry(entry.id).or_default().push(tick);
            }
        }
        // Sixty things over twenty updates a second are three in each.
        assert!(most <= 9, "{most} of 60 in one update");
        assert_eq!(full.len(), 60);
        for ticks in full.values() {
            assert!(ticks.windows(2).all(|two| two[1] - two[0] <= 62));
            assert!((10..=12).contains(&ticks.len()), "{ticks:?}");
        }
    }

    #[test]
    fn a_budget_sends_the_nearest_first_and_the_rest_later() {
        let rules = ViewRules {
            budget_bytes_s: 6_000.0,
            ..remote()
        };
        let eye = Some(DVec3::ZERO);
        let things: Vec<_> = (1..=400).map(|i| thing(i, i as f64)).collect();
        let mut view = PeerView::new();
        let first = view.updates(&world(3, things.clone()), eye, &rules, HZ, 1 << 20);
        let sent = entries(&first);
        assert!(sent > 0 && sent < 400, "{sent}");
        // The nearest went first.
        assert_eq!(first[0].entries[0].id, NetId(1));
        // In time everything arrives.
        let mut tick = 3;
        while view.held() < 400 && tick < 3_000 {
            tick += 3;
            view.updates(&world(tick, things.clone()), eye, &rules, HZ, 1 << 20);
        }
        assert_eq!(view.held(), 400);
    }

    #[test]
    fn when_everything_moves_the_far_things_take_turns() {
        // Room for about a quarter of 200 moving things in each send.
        let rules = ViewRules {
            budget_bytes_s: 20_000.0,
            ..remote()
        };
        let eye = Some(DVec3::ZERO);
        let keep_ticks = (rules.keep_seconds * HZ) as u64;
        let mut view = PeerView::new();
        let mut last_told: BTreeMap<NetId, u64> = BTreeMap::new();
        let mut longest_wait: BTreeMap<NetId, u64> = BTreeMap::new();
        let mut tick = 0;
        while tick < 1_200 {
            tick += 3;
            let things: Vec<_> = (1..=200)
                .map(|i| {
                    let mut moved = thing(i, i as f64);
                    moved.transform.translation.z = tick as f64 * 0.01;
                    moved
                })
                .collect();
            for update in view.updates(&world(tick, things), eye, &rules, HZ, 1 << 20) {
                for entry in &update.entries {
                    if let Some(before) = last_told.insert(entry.id, tick)
                        && tick > 600
                    {
                        let wait = longest_wait.entry(entry.id).or_insert(0);
                        *wait = (*wait).max(tick - before);
                    }
                }
            }
        }
        // Nothing is left out, and nothing waits long enough to be forgotten.
        assert_eq!(longest_wait.len(), 200);
        let (nearest, farthest) = (longest_wait[&NetId(1)], longest_wait[&NetId(200)]);
        assert!(farthest < keep_ticks, "{farthest} of {keep_ticks}");
        // The nearest is still told most often.
        assert!(nearest < farthest, "{nearest} {farthest}");
    }

    #[test]
    fn large_sends_are_split_to_fit_the_transport() {
        let rules = ViewRules::local(HZ);
        let things: Vec<_> = (1..=200).map(|i| thing(i, i as f64)).collect();
        let mut view = PeerView::new();
        let updates = view.updates(&world(1, things), None, &rules, HZ, 1_200);
        assert!(updates.len() > 5);
        assert_eq!(entries(&updates), 200);
        assert!(updates.iter().all(|update| update.encode().len() <= 1_200));
    }

    #[test]
    fn a_client_draws_the_past_smoothly_and_forgets_what_it_hears_no_more_of() {
        let rules = remote();
        let eye = Some(DVec3::ZERO);
        let mut server = PeerView::new();
        let mut client = ClientView::new();
        // A thing moving east at 6 m/s, told every third tick.
        for send in 0..30u64 {
            let tick = 3 * send + 3;
            let things = vec![thing(1, tick as f64 * 0.1), thing(2, 50.0)];
            for update in server.updates(&world(tick, things), eye, &rules, HZ, 1 << 20) {
                client.apply(&Update::decode(&update.encode()).unwrap());
            }
            client.advance(3.0 / HZ);
        }
        assert_eq!(client.len(), 2);
        assert!((client.delay_seconds() - 0.1).abs() < 0.01);
        // Drawn frame by frame, it moves evenly: a tenth of a metre a
        // tick, never back and never in jumps.
        let mut last = None;
        let mut view = ClientView::new();
        let mut server = PeerView::new();
        for tick in 1..=240u64 {
            if tick % 3 == 0 {
                let things = vec![thing(1, tick as f64 * 0.1)];
                for update in server.updates(&world(tick, things), eye, &rules, HZ, 1 << 20) {
                    view.apply(&update);
                }
            }
            view.advance(1.0 / HZ);
            let Some(east) = view
                .snapshot(None)
                .entities
                .first()
                .map(|e| e.transform.translation.x)
            else {
                continue;
            };
            if let (Some(before), true) = (last, tick > 60) {
                let step: f64 = east - before;
                assert!((step - 0.1).abs() < 0.02, "tick {tick}: stepped {step}");
            }
            last = Some(east);
        }
        // Six ticks behind what was last told, give or take the tick
        // in hand.
        let behind = 24.0 - last.unwrap();
        assert!((0.3..0.7).contains(&behind), "{behind}");
        // The client's own player is not held back.
        let led = view.snapshot(Some(NetId(1))).entities[0]
            .transform
            .translation
            .x;
        assert!(led > last.unwrap() + 0.4, "{led}");

        // Heard of no more, a thing is forgotten after the keep period.
        for send in 0..120u64 {
            let tick = 300 + 3 * send;
            client.apply(&Update {
                tick,
                tick_hz: 60.0,
                keep_ticks: 300,
                ..Update::default()
            });
        }
        assert!(client.is_empty());
    }

    #[test]
    fn what_waited_behind_a_long_message_does_not_make_the_server_seem_fast() {
        let mut view = ClientView::new();
        // A thing that moves a tenth of a metre a tick, told every third tick. The line is taken
        // for the first 1.2 s, and what waited comes four times as fast as it was sent.
        let mut on_the_way: VecDeque<(f64, u64)> = (1..=160u64)
            .map(|n| {
                let sent_s = (3 * n) as f64 / HZ;
                let drained_s = 1.2 + n as f64 * 3.0 / HZ / 4.0;
                (drained_s.max(sent_s + 0.05), 3 * n)
            })
            .collect();
        let mut last = None;
        for frame in 1..=480u32 {
            let now_s = f64::from(frame) / HZ;
            while let Some((_, tick)) = on_the_way.pop_front_if(|(at_s, _)| *at_s <= now_s) {
                view.apply(&Update {
                    tick,
                    tick_hz: 60.0,
                    keep_ticks: 300,
                    origin_m: DVec3::ZERO,
                    entries: vec![Entry {
                        id: NetId(1),
                        offset_m: Vec3::new(tick as f32 * 0.1, 0.0, 0.0),
                        rotation: Quat::IDENTITY,
                        look: Some((Vec3::ONE, thing(1, 0.0).appearance, None)),
                    }],
                    gone: Vec::new(),
                    sums: Vec::new(),
                });
            }
            view.advance(1.0 / HZ);
            let drawn = view.snapshot(None);
            let east = drawn.entities.first().map(|e| e.transform.translation.x);
            if let (Some(east), Some(before), true) = (east, last, now_s > 3.0) {
                let step: f64 = east - before;
                assert!(
                    (0.07..0.13).contains(&step),
                    "after {now_s:.2} s: stepped {step}"
                );
            }
            last = east;
        }
    }

    #[test]
    fn nobody_is_forgotten_because_the_line_was_down() {
        let mut view = ClientView::new();
        let told = |tick: u64, entries: Vec<Entry>| Update {
            tick,
            tick_hz: 60.0,
            keep_ticks: 300,
            entries,
            ..Update::default()
        };
        let one = Entry {
            id: NetId(1),
            offset_m: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            look: Some((Vec3::ONE, thing(1, 0.0).appearance, None)),
        };
        view.apply(&told(3, vec![one]));
        // Ten seconds of nothing, and the first that comes does not speak of it.
        view.apply(&told(603, Vec::new()));
        assert_eq!(view.len(), 1);
        // Heard of no more while the others come, it is forgotten as ever.
        for tick in (606..=900).step_by(3) {
            view.apply(&told(tick, Vec::new()));
        }
        assert_eq!(view.len(), 1);
        view.apply(&told(906, Vec::new()));
        assert!(view.is_empty());
    }

    #[test]
    fn someone_put_elsewhere_is_not_led_on_at_their_speed_of_arrival() {
        let mut view = ClientView::new();
        for (tick, east) in [(3u64, 0.0), (6, 0.1), (9, 0.2), (12, 900.0)] {
            view.apply(&Update {
                tick,
                tick_hz: 60.0,
                keep_ticks: 300,
                origin_m: DVec3::ZERO,
                entries: vec![Entry {
                    id: NetId(1),
                    offset_m: Vec3::new(east, 0.0, 0.0),
                    rotation: Quat::IDENTITY,
                    look: Some((Vec3::ONE, thing(1, 0.0).appearance, None)),
                }],
                gone: Vec::new(),
                sums: Vec::new(),
            });
        }
        view.advance(0.05);
        let east = view.snapshot(Some(NetId(1))).entities[0]
            .transform
            .translation
            .x;
        assert!((east - 900.0).abs() < 1e-6, "{east}");
    }

    /// Runs a server and a client for some seconds with things that come, go, move and change,
    /// where `is_lost` says which updates do not arrive, and gives the bytes sent in the last
    /// half with what both say of their agreement.
    fn together(
        seconds: u64,
        rules: &ViewRules,
        is_lost: impl Fn(u64) -> bool,
    ) -> (usize, Agreement, Agreement) {
        let (mut view, mut client) = (PeerView::new(), ClientView::new());
        let (mut bytes, mut number) = (0, 0);
        let ticks = seconds * HZ as u64;
        for tick in 1..=ticks {
            client.advance(1.0 / HZ);
            if tick % 3 != 0 {
                continue;
            }
            let mut things: Vec<ReplicatedEntity> = (1..=120)
                .filter(|id| (tick / 400 + id) % 5 != 0)
                .map(|id| thing(id, id as f64))
                .collect();
            for thing in things.iter_mut().filter(|thing| thing.id.0 % 4 == 0) {
                thing.transform.translation.y = (tick as f64 * 0.05).sin();
                thing.transform.rotation = Quat::from_rotation_y(tick as f32 * 0.01);
            }
            for thing in things.iter_mut().filter(|thing| thing.id.0 % 7 == 0) {
                thing.transform.scale = Vec3::ONE * (1.0 + (tick / 150 % 3) as f32);
            }
            let snapshot = world(tick, things);
            for update in view.updates(&snapshot, Some(DVec3::ZERO), rules, HZ, 1_100) {
                let sent = update.encode();
                if tick > ticks / 2 {
                    bytes += sent.len();
                }
                number += 1;
                if !is_lost(number) {
                    client.apply(&Update::decode(&sent).unwrap());
                }
            }
            if tick % 12 == 0 {
                view.heard(&client.checks(), tick, rules, HZ);
            }
        }
        (bytes, view.agreement(), client.agreement())
    }

    #[test]
    fn what_a_client_holds_as_it_was_sent_is_not_sent_again() {
        let before = ViewRules {
            compared: 0.0,
            ..remote()
        };
        let (all, none, _) = together(20, &before, |_| false);
        let (less, server, client) = together(20, &remote(), |_| false);
        assert_eq!((none.same, none.different), (0, 0));
        assert_eq!((server.different, client.different), (0, 0));
        assert!(server.same > 700, "{server:?}");
        assert!(less * 10 < all * 8, "{less} bytes instead of {all}");
    }

    #[test]
    fn what_was_lost_is_found_by_its_checksum_and_mended() {
        let (_, server, client) = together(30, &remote(), |number| number % 9 == 0);
        assert!(client.different > 10, "{client:?}");
        assert!(client.same > client.different, "{client:?}");
        assert!(server.row < 8, "{server:?}");
    }
}
