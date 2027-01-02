//! Parts of bridges that have come down.
//!
//! A bridge is as many parts as there are spaces between what it stands on. One that is down is
//! no longer in the tile: the road ends where the part began and goes on where it ended, as
//! another road after all others of the tile, so that whatever is worked out from the roads
//! afterwards, be it paint, kerbs, lamps or lanes, ends there by itself. The columns stay where
//! they were.

use crate::bridge::{
    COLUMN_ALONG_M, DECK_M, FOOT_DECK_M, between, columns_along, deck_half_width_m,
};
use crate::paint::{InTheWay, Laid, Plan};
use crate::tile::{BuiltTile, GeoPoint, METRES_PER_DEGREE, Road, RoadKind, RoadPoint};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, hypot};
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::borrow::Cow;

/// A shorter space between two columns than this is no part that falls by itself, in metres.
const PART_FROM_M: f64 = 4.0;
/// How much of the deck stays at an end of the bridge, in metres.
const KEPT_AT_END_M: f64 = 0.4;
/// How much farther than the deck reaches a path beside the road still comes down with it, in
/// metres, and how far over or under it, in metres.
const TAKES_BESIDE_M: f64 = 0.3;
const TAKES_WITHIN_M: f64 = 1.5;
/// Pieces of road nearer to each other than this are not left between two gaps, in metres.
const LEAVES_FROM_M: f64 = 0.5;
/// How far over its edge a part may reach into a tile, in metres.
const REACHES_M: f64 = 12.0;
/// The most points along a part.
const MOST_POINTS: usize = 64;

/// A part of a bridge from one thing it stands on to the next.
#[derive(Debug, Clone, PartialEq)]
pub struct BridgePart {
    /// The middle of its road from end to end, each point with the height of the road there, in
    /// metres above the ellipsoid. There are two at least.
    pub line: Vec<(GeoPoint, f32)>,
    /// How far the deck reaches from there to each side, in metres.
    pub half_wide_m: f32,
    /// How wide the road on it is, in metres.
    pub road_m: f32,
    /// What kind of way goes over it.
    pub kind: RoadKind,
}

/// A place on the plan about some point, in metres east and north.
fn plan_about(middle: GeoPoint) -> impl Fn(GeoPoint) -> Plan {
    let slim = middle.latitude_deg.to_radians().cos().max(0.01);
    move |at| {
        (
            (at.longitude_deg - middle.longitude_deg) * METRES_PER_DEGREE * slim,
            (at.latitude_deg - middle.latitude_deg) * METRES_PER_DEGREE,
        )
    }
}

impl BridgePart {
    /// The same part: it lies between the same ends, to a few centimetres.
    pub fn is_same(&self, other: &Self) -> bool {
        let (Some((from, _)), Some((to, _))) = (self.line.first(), self.line.last()) else {
            return false;
        };
        let (Some((a, _)), Some((b, _))) = (other.line.first(), other.line.last()) else {
            return false;
        };
        let plan = plan_about(*from);
        let apart = |one: GeoPoint, other: GeoPoint| {
            let (one, other) = (plan(one), plan(other));
            hypot(one.0 - other.0, one.1 - other.1)
        };
        apart(*from, *a) < 0.5 && apart(*to, *b) < 0.5
    }

    /// How thick its deck is, in metres.
    pub fn thick_m(&self) -> f64 {
        if self.kind == RoadKind::Path {
            FOOT_DECK_M
        } else {
            DECK_M
        }
    }

    /// Whether it is in a tile, or reaches into it.
    fn is_in(&self, id: TileId) -> bool {
        let bounds = id.bounds();
        let slim = bounds.center().latitude_rad.cos().max(0.01);
        let around = bounds.expanded((REACHES_M / (METRES_PER_DEGREE * slim)).to_radians());
        // Halfway between its ends too, which may lie on both sides of a small tile.
        let middles = self.line.windows(2).filter_map(|pair| {
            let [(a, _), (b, _)] = pair else { return None };
            Some(GeoPoint::new(
                (a.longitude_deg + b.longitude_deg) * 0.5,
                (a.latitude_deg + b.latitude_deg) * 0.5,
            ))
        });
        let mut points = self.line.iter().map(|(at, _)| *at).chain(middles);
        points
            .any(|at| around.contains(at.latitude_deg.to_radians(), at.longitude_deg.to_radians()))
    }

    /// Writes it down.
    pub fn write(&self, w: &mut ByteWriter) {
        w.u8(self.kind as u8);
        w.f32(self.half_wide_m);
        w.f32(self.road_m);
        w.varint(self.line.len() as u64);
        for (at, height_m) in &self.line {
            w.f64(at.longitude_deg);
            w.f64(at.latitude_deg);
            w.f32(*height_m);
        }
    }

    /// Reads what [`BridgePart::write`] wrote.
    pub fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let tag = r.u8()?;
        let kind = KINDS.into_iter().find(|kind| *kind as u8 == tag);
        let kind = kind.ok_or(WireError::UnknownTag(tag))?;
        let (half_wide_m, road_m) = (r.f32()?, r.f32()?);
        let count = r.count(20)?;
        if !(2..=MOST_POINTS).contains(&count) {
            return Err(WireError::BlockTooLarge(count as u64));
        }
        let mut line = Vec::with_capacity(count);
        for _ in 0..count {
            line.push((GeoPoint::new(r.f64()?, r.f64()?), r.f32()?));
        }
        let is_sound = line.iter().all(|(at, height_m)| {
            at.longitude_deg.abs() <= 360.0 && at.latitude_deg.abs() <= 90.0 && height_m.is_finite()
        });
        if !is_sound || !(0.0..50.0).contains(&half_wide_m) || !(0.0..100.0).contains(&road_m) {
            return Err(WireError::UnknownTag(tag));
        }
        Ok(Self {
            line,
            half_wide_m,
            road_m,
            kind,
        })
    }
}

/// The kinds of way that bridges which break carry. Those of railways hold.
const KINDS: [RoadKind; 7] = [
    RoadKind::Motorway,
    RoadKind::Major,
    RoadKind::Minor,
    RoadKind::Residential,
    RoadKind::Service,
    RoadKind::Path,
    RoadKind::Runway,
];

/// The roads of a tile on the plan about its middle.
fn lines_of(tile: &BuiltTile) -> (Vec<Vec<Plan>>, impl Fn(GeoPoint) -> Plan + use<>) {
    let frame = LocalFrame::at(tile.id.bounds().center());
    let local = move |point: GeoPoint| {
        let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
        let at: DVec3 = frame.to_local(at.to_ecef());
        (at.x, -at.z)
    };
    let lines = tile.roads.iter();
    let lines = lines.map(|road| road.points.iter().map(|point| local(point.point)).collect());
    (lines.collect(), local)
}

/// How far along a road, in metres, each of its bridges begins and ends, and where between its
/// columns are.
fn bridges_along(
    road: &Road,
    own: usize,
    laid: &Laid,
    way: &InTheWay,
) -> Vec<(f64, f64, Vec<f64>)> {
    let bridges = road.bridges.iter().filter_map(|(first, last)| {
        let from_m = laid.along_m(usize::from(*first))?;
        let to_m = laid.along_m(usize::from(*last))?;
        let columns = columns_along(road, own, laid, way, (from_m, to_m));
        Some((from_m, to_m, columns))
    });
    bridges.collect()
}

/// The parts of the bridges of a tile that can come down.
pub fn bridge_parts(tile: &BuiltTile) -> Vec<BridgePart> {
    if tile.roads.iter().all(|road| road.bridges.is_empty()) {
        return Vec::new();
    }
    let (lines, local) = lines_of(tile);
    let way = InTheWay::new(tile, &lines, &local);
    let frame = LocalFrame::at(tile.id.bounds().center());
    let on_map = |at: Plan| {
        let at = Geodetic::from_ecef(frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
        GeoPoint::new(at.longitude_deg(), at.latitude_deg())
    };
    let mut parts = Vec::new();
    for (own, (road, line)) in tile.roads.iter().zip(&lines).enumerate() {
        if road.bridges.is_empty() || road.kind == RoadKind::Rail {
            continue;
        }
        let laid = Laid::new(road, line);
        for (from_m, to_m, columns) in bridges_along(road, own, &laid, &way) {
            let mut begins_m = from_m + KEPT_AT_END_M;
            let half_m = COLUMN_ALONG_M * 0.5;
            let ends = columns.iter().map(|at_m| (at_m - half_m, at_m + half_m));
            for (end_m, next_m) in ends.chain([(to_m - KEPT_AT_END_M, to_m)]) {
                if end_m - begins_m >= PART_FROM_M {
                    let along = between(&laid, begins_m, end_m);
                    // A long bend has more points than it needs.
                    let each = along.len().div_ceil(MOST_POINTS - 1).max(1);
                    let last = along.len() - 1;
                    let points = along.iter().enumerate();
                    let line = points
                        .filter(|(index, _)| index % each == 0 || *index == last)
                        .map(|(_, point)| (on_map(point.at), point.height_m as f32));
                    parts.push(BridgePart {
                        line: line.collect(),
                        half_wide_m: deck_half_width_m(road) as f32,
                        road_m: road.width_m,
                        kind: road.kind,
                    });
                }
                begins_m = next_m;
            }
        }
    }
    parts
}

/// The stretch of the way from `a` to `b`, as shares of it, that is within a bar along the way
/// from `from` to `to`, so far to each side.
fn within_bar((a, b): (Plan, Plan), (from, to): (Plan, Plan), half_m: f64) -> Option<(f64, f64)> {
    let (east, north) = (to.0 - from.0, to.1 - from.1);
    let long_m = hypot(east, north);
    if long_m < 1e-6 {
        return None;
    }
    let (east, north) = (east / long_m, north / long_m);
    let turned = |at: Plan| {
        let (x, y) = (at.0 - from.0, at.1 - from.1);
        (x * east + y * north, y * east - x * north)
    };
    let (a, b) = (turned(a), turned(b));
    let (mut enters, mut leaves) = (0.0_f64, 1.0_f64);
    for (at, goes, least, most) in [
        (a.0, b.0 - a.0, 0.0, long_m),
        (a.1, b.1 - a.1, -half_m, half_m),
    ] {
        if goes.abs() < 1e-9 {
            if at < least || at > most {
                return None;
            }
            continue;
        }
        let (one, other) = ((least - at) / goes, (most - at) / goes);
        enters = enters.max(one.min(other));
        leaves = leaves.min(one.max(other));
    }
    (leaves > enters).then_some((enters, leaves))
}

/// What of a road is gone with some parts, as how far along it each gap begins and ends, in
/// metres, in order.
fn gaps_in(
    road: &Road,
    line: &[Plan],
    laid: &Laid,
    parts: &[(Vec<Plan>, &BridgePart)],
) -> Vec<(f64, f64)> {
    let mut gaps: Vec<(f64, f64)> = Vec::new();
    for index in 0..line.len().saturating_sub(1) {
        if !road.is_bridge(index) {
            continue;
        }
        let (Some(a), Some(b)) = (line.get(index), line.get(index + 1)) else {
            continue;
        };
        let (Some(from_m), Some(to_m)) = (laid.along_m(index), laid.along_m(index + 1)) else {
            continue;
        };
        let height_m = |share: f64| road.surface_m(index, share, 0.0);
        for (bar, part) in parts {
            let half_m = f64::from(part.half_wide_m) + TAKES_BESIDE_M;
            for (pair, heights) in bar.windows(2).zip(part.line.windows(2)) {
                let ([from, to], [(_, low), (_, high)]) = (pair, heights) else {
                    continue;
                };
                let Some((enters, leaves)) = within_bar((*a, *b), (*from, *to), half_m) else {
                    continue;
                };
                let apart_m = height_m((enters + leaves) * 0.5) - f64::from(low + high) * 0.5;
                // On a slope its middle is as good as any place, as both are cut alike.
                let steep_m = f64::from((high - low).abs()) * 0.5;
                if apart_m.abs() > TAKES_WITHIN_M + steep_m {
                    continue;
                }
                let long_m = to_m - from_m;
                gaps.push((from_m + long_m * enters, from_m + long_m * leaves));
            }
        }
    }
    gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (from_m, to_m) in gaps {
        match merged.last_mut() {
            Some(last) if from_m <= last.1 + LEAVES_FROM_M => last.1 = last.1.max(to_m),
            _ => merged.push((from_m, to_m)),
        }
    }
    merged
}

/// The piece of a road between two places along it, in metres, with its columns where they are
/// along the whole road.
fn piece_of(road: &Road, laid: &Laid, (from_m, to_m): (f64, f64), columns: &[f64]) -> Option<Road> {
    if to_m - from_m < LEAVES_FROM_M {
        return None;
    }
    let count = road.points.len();
    let along = |index: usize| laid.along_m(index).unwrap_or(0.0);
    // The places of its points in the road, whole numbers for those the road has.
    let place_at = |at_m: f64| {
        let next = (1..count).find(|index| along(*index) >= at_m);
        let next = next.unwrap_or(count - 1);
        let (a_m, b_m) = (along(next - 1), along(next));
        (
            next - 1,
            ((at_m - a_m) / (b_m - a_m).max(1e-9)).clamp(0.0, 1.0),
        )
    };
    let inner = (0..count)
        .filter(|index| along(*index) > from_m + 0.01 && along(*index) < to_m - 0.01)
        .map(|index| (index, 0.0));
    let places: Vec<(usize, f64)> = [place_at(from_m)]
        .into_iter()
        .chain(inner)
        .chain([place_at(to_m)])
        .collect();
    let mixed = |of: &[f32], (index, share): (usize, f64)| {
        let a = of.get(index).copied().unwrap_or(0.0);
        let b = of.get(index + 1).copied().unwrap_or(a);
        a + (b - a) * share as f32
    };
    let points = places.iter().filter_map(|(index, share)| {
        let a = road.points.get(*index)?;
        let b = road.points.get(index + 1).unwrap_or(a);
        let mix = |a: f64, b: f64| a + (b - a) * share;
        Some(RoadPoint {
            point: GeoPoint::new(
                mix(a.point.longitude_deg, b.point.longitude_deg),
                mix(a.point.latitude_deg, b.point.latitude_deg),
            ),
            height_m: mix(f64::from(a.height_m), f64::from(b.height_m)) as f32,
        })
    });
    let all = |of: &[f32]| -> Vec<f32> {
        let held = if of.is_empty() { &[][..] } else { &places };
        held.iter().map(|place| mixed(of, *place)).collect()
    };
    let mut bridges: Vec<(u16, u16)> = Vec::new();
    for (number, (index, _)) in places.iter().enumerate().take(places.len() - 1) {
        if !road.is_bridge(*index) {
            continue;
        }
        let number = number as u16;
        let joins = |first: usize| {
            road.bridges.iter().any(|(from, to)| {
                (usize::from(*from)..usize::from(*to)).contains(&first)
                    && (usize::from(*from)..usize::from(*to)).contains(index)
            })
        };
        let before = (number > 0)
            .then(|| places.get(usize::from(number) - 1))
            .flatten();
        match bridges.last_mut() {
            Some(last) if last.1 == number && before.is_some_and(|(at, _)| joins(*at)) => {
                last.1 = number + 1;
            }
            _ => bridges.push((number, number + 1)),
        }
    }
    let half_m = COLUMN_ALONG_M;
    let columns = columns
        .iter()
        .filter(|at_m| (from_m - half_m..=to_m + half_m).contains(*at_m));
    Some(Road {
        points: points.collect(),
        leans: all(&road.leans),
        crowns: all(&road.crowns),
        bridges,
        columns: Some(columns.map(|at_m| (at_m - from_m) as f32).collect()),
        round: None,
        ..road.clone()
    })
}

/// Those of some parts that are in a tile, or reach into it.
pub(crate) fn parts_in(parts: &[BridgePart], id: TileId) -> impl Iterator<Item = &BridgePart> {
    parts.iter().filter(move |part| part.is_in(id))
}

impl BuiltTile {
    /// Takes the parts of bridges out of the roads that are down. What is left of a road keeps
    /// its number up to the first gap, and what comes after one is a road of its own after all
    /// others.
    pub(crate) fn cut_bridges(&mut self, parts: &[BridgePart]) {
        if parts.is_empty() || self.roads.iter().all(|road| road.bridges.is_empty()) {
            return;
        }
        self.changed.down = parts.to_vec();
        let (lines, local) = lines_of(self);
        let bars: Vec<(Vec<Plan>, &BridgePart)> = parts
            .iter()
            .map(|part| (part.line.iter().map(|(at, _)| local(*at)).collect(), part))
            .collect();
        let way = InTheWay::new(self, &lines, &local);
        let (mut more, mut whole) = (Vec::new(), Vec::new());
        for (own, line) in lines.iter().enumerate() {
            let Some(road) = self.roads.get(own) else {
                continue;
            };
            if road.bridges.is_empty() || road.kind == RoadKind::Rail {
                continue;
            }
            let laid = Laid::new(road, line);
            let gaps = gaps_in(road, line, &laid, &bars);
            if gaps.is_empty() {
                continue;
            }
            let columns: Vec<f64> = bridges_along(road, own, &laid, &way)
                .into_iter()
                .flat_map(|(_, _, columns)| columns)
                .collect();
            let begins = [0.0].into_iter().chain(gaps.iter().map(|gap| gap.1));
            let ends = gaps.iter().map(|gap| gap.0).chain([laid.length_m()]);
            let mut pieces = begins
                .zip(ends)
                .filter_map(|stretch| piece_of(road, &laid, stretch, &columns));
            let first = pieces.next().unwrap_or_else(|| Road {
                points: Vec::new(),
                leans: Vec::new(),
                crowns: Vec::new(),
                bridges: Vec::new(),
                ..road.clone()
            });
            more.extend(pieces);
            if let Some(road) = self.roads.get_mut(own) {
                whole.push((own, std::mem::replace(road, first)));
            }
        }
        if !whole.is_empty() {
            self.changed.cut = (self.roads.len(), whole);
        }
        self.roads.extend(more);
    }

    /// Whether a part of a bridge has been taken out of the tile.
    pub fn is_without(&self, part: &BridgePart) -> bool {
        self.changed.down.iter().any(|down| down.is_same(part))
    }

    /// The tile with its bridges whole, for whoever has to know how its streets run once those
    /// that are down are mended.
    pub fn with_bridges_whole(&self) -> Cow<'_, Self> {
        let (count, cut) = &self.changed.cut;
        if cut.is_empty() {
            return Cow::Borrowed(self);
        }
        let mut whole = self.clone();
        whole.roads.truncate(*count);
        for (own, road) in cut {
            if let Some(held) = whole.roads.get_mut(*own) {
                held.clone_from(road);
            }
        }
        whole.changed.cut = Default::default();
        whole.changed.down.clear();
        Cow::Owned(whole)
    }
}

#[cfg(test)]
mod tests;
