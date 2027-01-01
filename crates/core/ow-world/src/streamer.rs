//! Which tiles to draw, ask for and drop.

use crate::region::{Eye, TileShape};
use crate::view::Frustum;
use crate::{QualitySettings, TileRegion, TilesetIndex, View};
use ow_geo::{MEAN_RADIUS_M, TileId};
use ow_math::DVec3;
use ow_terrain::geometric_error_m;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Tiles outside the picture are still fetched, so that turning the camera
/// does not fall back to a coarser tile, but at this fraction of the priority.
const HIDDEN_PRIORITY_FACTOR: f32 = 0.25;
/// The priority of the two hemisphere tiles, which everything else hangs from.
const ROOT_PRIORITY: f32 = f32::MAX;

/// What is known about one tile.
#[derive(Debug, Clone, Copy, PartialEq)]
enum TileState {
    /// Asked for, not yet arrived.
    Requested,
    /// Loaded and drawable.
    Ready {
        /// The memory it takes, in bytes.
        bytes: u64,
        /// The lowest height inside it, in metres.
        min_height_m: f64,
        /// The highest height inside it, in metres.
        max_height_m: f64,
        /// The last frame it was drawn or passed through.
        last_used: u64,
    },
    /// The source could not deliver it. It is not asked for again.
    Failed,
}

/// What should happen after a frame's update.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StreamUpdate {
    /// Every tile to draw this frame. Together they cover what is in view
    /// with no gaps and no overlaps.
    pub visible: Vec<TileId>,
    /// Tiles to ask the source for, most urgent first, each with its priority.
    pub requests: Vec<(TileId, f32)>,
    /// Requests to give up on, because the camera has moved on.
    pub cancellations: Vec<TileId>,
    /// Loaded tiles to free, because the memory budget is exceeded.
    pub evictions: Vec<TileId>,
}

/// Counts for a debug display and for tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StreamerStats {
    /// Tiles loaded and drawable.
    pub ready: usize,
    /// Tiles asked for and not yet arrived.
    pub requested: usize,
    /// Tiles the source could not deliver.
    pub failed: usize,
    /// The memory loaded tiles take, in bytes.
    pub ready_bytes: u64,
    /// Loaded tiles that the latest frame drew or passed through. These are
    /// never freed, so they can hold memory above the budget.
    pub in_use: usize,
}

/// The streaming state for one tileset.
///
/// Each frame, call [`TileStreamer::update`] with the camera and act on what
/// it returns; when a requested tile arrives or fails, say so with
/// [`TileStreamer::tile_ready`] or [`TileStreamer::tile_failed`].
#[derive(Debug, Clone)]
pub struct TileStreamer {
    index: TilesetIndex,
    settings: QualitySettings,
    tiles: BTreeMap<TileId, TileState>,
    /// The shapes of the tiles looked at lately, each with the last frame it
    /// was asked for.
    shapes: HashMap<TileId, (TileShape, u64)>,
    frame: u64,
    /// How much coarser than asked the streamer is drawing, because the
    /// tiles in use did not fit the memory budget. 1 when they fit.
    pressure: f64,
    /// True while the pressure is still rising to fit the budget.
    squeezing: bool,
    in_use_bytes: u64,
}

/// The camera of one frame, with what every tile is measured against worked
/// out once.
struct Look<'a> {
    view: &'a View,
    eye: Eye,
    frustum: Frustum,
}

/// Shapes not asked for in this many frames are forgotten.
const KEEP_SHAPES_FRAMES: u64 = 120;

/// How much the allowed screen error grows each frame the tiles in use
/// exceed the memory budget.
const PRESSURE_STEP: f64 = 1.06;
/// The most the allowed screen error is multiplied by to save memory.
const PRESSURE_LIMIT: f64 = 6.0;
/// The share of the budget the tiles in use must fall below before detail
/// is given back. Well under 1 so detail does not swing back and forth.
const PRESSURE_RELIEF_SHARE: f64 = 0.55;

/// The screen error in pixels that is allowed from space whatever the tier: the globe is a
/// few dozen tiles then, so that every device can show it as sharp as a good one does.
const ERROR_FROM_SPACE_PX: f64 = 1.5;
/// The heights of the eye in metres between which the tier's own screen error gives way to
/// that from space.
const SPACE_BEGINS_M: (f64, f64) = (150_000.0, 600_000.0);

/// The screen error in pixels allowed for an eye at a position in Earth-centred metres, where
/// near the ground it is `near_px`.
fn allowed_error_px(near_px: f64, position: DVec3) -> f64 {
    let height_m = position.length() - MEAN_RADIUS_M;
    let (from_m, to_m) = SPACE_BEGINS_M;
    let in_space = ((height_m - from_m) / (to_m - from_m)).clamp(0.0, 1.0);
    near_px + (near_px.min(ERROR_FROM_SPACE_PX) - near_px) * in_space
}

impl TileStreamer {
    /// A streamer for the tiles an index lists, at the detail a tier allows.
    pub fn new(index: TilesetIndex, settings: QualitySettings) -> Self {
        Self {
            index,
            settings,
            tiles: BTreeMap::new(),
            shapes: HashMap::new(),
            frame: 0,
            pressure: 1.0,
            squeezing: false,
            in_use_bytes: 0,
        }
    }

    /// The index this streamer follows.
    pub fn index(&self) -> &TilesetIndex {
        &self.index
    }

    /// Records that a tile that is there takes other memory than it did, in bytes, since it is
    /// drawn in another way.
    pub fn tile_weighs(&mut self, id: TileId, now_bytes: u64) {
        if let Some(TileState::Ready { bytes, .. }) = self.tiles.get_mut(&id) {
            *bytes = now_bytes;
        }
    }

    /// Changes the quality dials, for a tier change while running.
    pub fn set_settings(&mut self, settings: QualitySettings) {
        self.settings = settings;
    }

    /// Records that a requested tile has arrived, with the memory it takes
    /// in bytes and its lowest and highest heights in metres.
    pub fn tile_ready(&mut self, id: TileId, bytes: u64, min_height_m: f64, max_height_m: f64) {
        self.tiles.insert(
            id,
            TileState::Ready {
                bytes,
                min_height_m,
                max_height_m,
                last_used: self.frame,
            },
        );
    }

    /// Records that a requested tile could not be delivered.
    pub fn tile_failed(&mut self, id: TileId) {
        self.tiles.insert(id, TileState::Failed);
    }

    /// Lets a tile that failed be asked for again, if it is still wanted.
    pub fn retry(&mut self, id: TileId) {
        if matches!(self.tiles.get(&id), Some(TileState::Failed)) {
            self.tiles.remove(&id);
        }
    }

    /// Whether a tile is loaded and drawable.
    pub fn is_ready(&self, id: TileId) -> bool {
        matches!(self.tiles.get(&id), Some(TileState::Ready { .. }))
    }

    /// Counts of tiles in each state.
    pub fn stats(&self) -> StreamerStats {
        let mut stats = StreamerStats::default();
        for state in self.tiles.values() {
            match state {
                TileState::Requested => stats.requested += 1,
                TileState::Failed => stats.failed += 1,
                TileState::Ready {
                    bytes, last_used, ..
                } => {
                    stats.ready += 1;
                    stats.ready_bytes += bytes;
                    stats.in_use += usize::from(*last_used == self.frame);
                }
            }
        }
        stats
    }

    /// The space a tile occupies. Until a tile has loaded, its heights are
    /// taken from its nearest loaded ancestor.
    fn region(&self, id: TileId) -> TileRegion {
        let mut ancestor = Some(id);
        while let Some(tile) = ancestor {
            if let Some(TileState::Ready {
                min_height_m,
                max_height_m,
                ..
            }) = self.tiles.get(&tile)
            {
                return TileRegion::new(id, *min_height_m, *max_height_m);
            }
            ancestor = tile.parent();
        }
        TileRegion::new(id, 0.0, 0.0)
    }

    /// How many pixels off a tile's surface would be if it were drawn.
    fn screen_error_px(&self, id: TileId, look: &Look<'_>) -> f64 {
        let distance = self.region(id).distance_from_m(&look.eye);
        look.view
            .screen_space_error_px(geometric_error_m(id.level, self.index.samples), distance)
    }

    /// Whether any of a tile could appear in the picture.
    fn is_visible(&mut self, id: TileId, look: &Look<'_>) -> bool {
        let region = self.region(id);
        let (shape, used) = self
            .shapes
            .entry(id)
            .or_insert_with(|| (TileShape::new(region), 0));
        if shape.region != region {
            *shape = TileShape::new(region);
        }
        *used = self.frame;
        shape.is_visible(&look.eye, &look.frustum)
    }

    fn touch(&mut self, id: TileId) {
        let frame = self.frame;
        if let Some(TileState::Ready { last_used, .. }) = self.tiles.get_mut(&id) {
            *last_used = frame;
        }
    }

    /// Asks for all there is to come under the eye at once, from a tile that it is over down
    /// to the finest. Each tile can only be drawn once the one above it is there. If it was
    /// asked for only then, the ground that somebody stands on would take as many turns to come
    /// as there are levels, and would be among the last.
    fn ask_ahead(
        &mut self,
        root: TileId,
        look: &Look<'_>,
        max_error_px: f64,
        wanted: &mut BTreeMap<TileId, f32>,
    ) {
        let (latitude_rad, longitude_rad) = (look.eye.latitude_rad(), look.eye.longitude_rad());
        let mut under = Some(root);
        while let Some(id) = under.take() {
            let error = self.screen_error_px(id, look);
            let is_refined = error > max_error_px
                && self.index.has_children(id)
                && !matches!(self.tiles.get(&id), Some(TileState::Failed))
                && self.is_visible(id, look);
            let Some(children) = id.children().filter(|_| is_refined) else {
                return;
            };
            for child in children {
                match self.tiles.get(&child) {
                    Some(TileState::Ready { .. }) => self.touch(child),
                    Some(TileState::Failed) => {}
                    Some(TileState::Requested) | None => {
                        let seen = self.is_visible(child, look);
                        let factor = if seen { 1.0 } else { HIDDEN_PRIORITY_FACTOR };
                        wanted.entry(child).or_insert(error as f32 * factor);
                    }
                }
                if child.bounds().contains(latitude_rad, longitude_rad) {
                    under = Some(child);
                }
            }
        }
    }

    /// Decides what to draw for a loaded tile and everything beneath it.
    fn visit(
        &mut self,
        id: TileId,
        look: &Look<'_>,
        max_error_px: f64,
        update: &mut StreamUpdate,
        wanted: &mut BTreeMap<TileId, f32>,
    ) {
        self.touch(id);
        let error = self.screen_error_px(id, look);
        let children = if error > max_error_px && self.index.has_children(id) {
            id.children()
        } else {
            None
        };
        let Some(children) = children else {
            update.visible.push(id);
            return;
        };
        let mut all_ready = true;
        let mut in_view = [false; 4];
        for (child, seen) in children.iter().zip(in_view.iter_mut()) {
            *seen = self.is_visible(*child, look);
            match self.tiles.get(child) {
                Some(TileState::Ready { .. }) => self.touch(*child),
                Some(TileState::Failed) => all_ready &= !*seen,
                Some(TileState::Requested) | None => {
                    let factor = if *seen { 1.0 } else { HIDDEN_PRIORITY_FACTOR };
                    wanted.insert(*child, error as f32 * factor);
                    all_ready &= !*seen;
                }
            }
        }
        if !all_ready || !in_view.contains(&true) {
            // Draw this tile until every child in view can take over, so the
            // ground never shows a hole. If no child seems to be in view the
            // visibility tests disagree with the one that let this tile
            // through; trust the coarser answer and draw the tile.
            update.visible.push(id);
            return;
        }
        for (child, seen) in children.iter().zip(in_view) {
            if seen {
                self.visit(*child, look, max_error_px, update, wanted);
            }
        }
    }

    /// Works out one frame: what to draw, what to ask for, what to give up
    /// on and what to free.
    ///
    /// `error_scale` multiplies the allowed screen error; pass the
    /// governor's scale, or 1 for the tier's own detail.
    pub fn update(&mut self, view: &View, error_scale: f64) -> StreamUpdate {
        self.frame += 1;
        let allowed_px = allowed_error_px(self.settings.max_screen_error_px, view.position);
        let max_error_px = allowed_px * error_scale.max(1.0) * self.pressure;
        let mut update = StreamUpdate::default();
        let mut wanted = BTreeMap::new();
        let look = Look {
            view,
            eye: Eye::new(view.position),
            frustum: view.frustum(),
        };
        // A tileset that covers the globe always has its hemispheres
        // loaded. One that covers a region starts from that region's
        // coarsest tiles, and only where they are in view and near enough
        // that a tile twice as coarse would not have done.
        let regional = self.index.min_level().is_some_and(|level| level > 0);
        for root in self.index.roots() {
            let mut priority = ROOT_PRIORITY;
            if regional {
                let error = self.screen_error_px(root, &look);
                if error * 2.0 <= max_error_px || !self.is_visible(root, &look) {
                    continue;
                }
                priority = error as f32;
            }
            match self.tiles.get(&root) {
                Some(TileState::Ready { .. }) => {
                    self.visit(root, &look, max_error_px, &mut update, &mut wanted)
                }
                Some(TileState::Failed) => {}
                Some(TileState::Requested) | None => {
                    wanted.insert(root, priority);
                }
            }
            if root
                .bounds()
                .contains(look.eye.latitude_rad(), look.eye.longitude_rad())
            {
                self.ask_ahead(root, &look, max_error_px, &mut wanted);
            }
        }
        self.plan_requests(&wanted, &mut update);
        self.plan_evictions(&mut update);
        self.feel_pressure();
        if self.frame.is_multiple_of(KEEP_SHAPES_FRAMES) {
            let oldest = self.frame - KEEP_SHAPES_FRAMES;
            self.shapes.retain(|_, (_, used)| *used > oldest);
        }
        update
    }

    /// How much coarser than asked the streamer is drawing to stay within
    /// its memory budget: 1 when the tiles in use fit.
    pub fn memory_pressure(&self) -> f64 {
        self.pressure
    }

    /// How many bytes the tiles take that were needed at the last update, without those that
    /// are only kept for later.
    pub fn in_use_bytes(&self) -> u64 {
        self.in_use_bytes
    }

    /// True while detail is still being reduced to fit the memory budget, so
    /// the picture is about to change.
    pub fn is_squeezing(&self) -> bool {
        self.squeezing
    }

    /// Draws coarser while the tiles in use exceed the budget, since those
    /// are never freed, and gives the detail back once there is room again.
    fn feel_pressure(&mut self) {
        let in_use: u64 = self
            .tiles
            .values()
            .filter_map(|state| match state {
                TileState::Ready {
                    bytes, last_used, ..
                } if *last_used == self.frame => Some(*bytes),
                _ => None,
            })
            .sum();
        self.in_use_bytes = in_use;
        let budget = self.settings.tile_memory_bytes;
        self.squeezing = in_use > budget && self.pressure < PRESSURE_LIMIT;
        if in_use > budget {
            self.pressure = (self.pressure * PRESSURE_STEP).min(PRESSURE_LIMIT);
        } else if self.pressure > 1.0 && (in_use as f64) < budget as f64 * PRESSURE_RELIEF_SHARE {
            self.pressure = (self.pressure / PRESSURE_STEP).max(1.0);
        }
    }

    /// Cancels requests nobody wants any more and issues new ones, most
    /// urgent first, up to the limit on requests in flight.
    fn plan_requests(&mut self, wanted: &BTreeMap<TileId, f32>, update: &mut StreamUpdate) {
        let stale: Vec<TileId> = self
            .tiles
            .iter()
            .filter(|(id, state)| matches!(state, TileState::Requested) && !wanted.contains_key(id))
            .map(|(id, _)| *id)
            .collect();
        for id in stale {
            self.tiles.remove(&id);
            update.cancellations.push(id);
        }
        let in_flight = self
            .tiles
            .values()
            .filter(|state| matches!(state, TileState::Requested))
            .count();
        let mut fresh: Vec<(TileId, f32)> = wanted
            .iter()
            .filter(|(id, _)| !self.tiles.contains_key(id))
            .map(|(id, priority)| (*id, *priority))
            .collect();
        // Most urgent first; ties go to the coarser tile, then by address so
        // that the order never depends on anything but the input.
        fresh.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        fresh.truncate(
            self.settings
                .max_requests_in_flight
                .saturating_sub(in_flight),
        );
        for (id, _) in &fresh {
            self.tiles.insert(*id, TileState::Requested);
        }
        update.requests = fresh;
    }

    /// Frees the least recently used tiles while the budget is exceeded.
    /// Tiles used this frame, the hemispheres, and tiles with loaded or
    /// requested children are kept.
    fn plan_evictions(&mut self, update: &mut StreamUpdate) {
        let mut total: u64 = self.stats().ready_bytes;
        if total <= self.settings.tile_memory_bytes {
            return;
        }
        let mut parents: BTreeSet<TileId> = self.tiles.keys().filter_map(TileId::parent).collect();
        let mut candidates: Vec<(u64, TileId, u64)> = self
            .tiles
            .iter()
            .filter_map(|(id, state)| match state {
                TileState::Ready {
                    last_used, bytes, ..
                } if *last_used < self.frame && id.level > 0 => Some((*last_used, *id, *bytes)),
                _ => None,
            })
            .collect();
        // Oldest first, and among equals the finest first, so that children
        // go before the parents that would have to stand in for them.
        candidates.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then(b.1.level.cmp(&a.1.level))
                .then(a.1.cmp(&b.1))
        });
        for (_, id, bytes) in candidates {
            if total <= self.settings.tile_memory_bytes {
                break;
            }
            if parents.contains(&id) {
                continue;
            }
            self.tiles.remove(&id);
            update.evictions.push(id);
            total = total.saturating_sub(bytes);
            // Its parent may now be free of children and next in line.
            if let Some(parent) = id.parent()
                && !self
                    .tiles
                    .keys()
                    .any(|other| other.parent() == Some(parent))
            {
                parents.remove(&parent);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::QualityTier;
    use ow_geo::{GeoRect, Geodetic, LocalFrame};

    const TILE_BYTES: u64 = 400_000;

    /// A whole globe down to level 3, then a pyramid over Santa Monica down
    /// to level 12, built the way the pipeline builds one.
    fn index() -> TilesetIndex {
        let mut index = TilesetIndex::new("terrain", "base", 65, "test");
        for level in 0..=3 {
            index.add_range(level, 0, 0, u32::MAX, u32::MAX);
        }
        let area = GeoRect::from_degrees(-118.7, 33.9, -118.3, 34.2);
        for level in 4..=12 {
            let (x0, y0, x1, y1) = TileId::range_covering(level, &area);
            // Whole families of four, so a parent can always be replaced.
            index.add_range(level, x0 & !1, y0 & !1, x1 | 1, y1 | 1);
        }
        index
    }

    fn looking_down(latitude_deg: f64, longitude_deg: f64, height_m: f64) -> View {
        let frame = LocalFrame::at(Geodetic::from_degrees(
            latitude_deg,
            longitude_deg,
            height_m,
        ));
        View {
            position: frame.origin,
            forward: frame.up * -1.0,
            up: frame.north,
            fov_y_rad: 60.0_f64.to_radians(),
            aspect_ratio: 16.0 / 9.0,
            viewport_height_px: 720.0,
        }
    }

    /// Runs frames, delivering every request at once, until nothing changes.
    fn settle(streamer: &mut TileStreamer, view: &View) -> StreamUpdate {
        for _ in 0..200 {
            let update = streamer.update(view, 1.0);
            if update.requests.is_empty() {
                return update;
            }
            for (id, _) in &update.requests {
                streamer.tile_ready(*id, TILE_BYTES, 0.0, 500.0);
            }
        }
        panic!("streaming did not settle");
    }

    fn covers_exactly_once(visible: &[TileId], latitude_deg: f64, longitude_deg: f64) -> bool {
        let (latitude, longitude) = (latitude_deg.to_radians(), longitude_deg.to_radians());
        visible
            .iter()
            .filter(|tile| TileId::containing(tile.level, latitude, longitude) == **tile)
            .count()
            == 1
    }

    /// A layer that covers only Santa Monica, from level 11 to level 15,
    /// with a quarter of the terrain's samples so it refines four times
    /// further away.
    fn regional_index() -> TilesetIndex {
        let mut index = TilesetIndex::new("built", "base", 17, "test");
        let area = GeoRect::from_degrees(-118.6, 33.98, -118.44, 34.13);
        for level in 11..=15 {
            let (x0, y0, x1, y1) = TileId::range_covering(level, &area);
            let shift = level - 11;
            // Whole pyramids under each coarsest tile.
            index.add_range(
                level,
                (x0 >> shift) << shift,
                (y0 >> shift) << shift,
                (((x1 >> shift) + 1) << shift) - 1,
                (((y1 >> shift) + 1) << shift) - 1,
            );
        }
        index
    }

    #[test]
    fn the_globe_is_sharp_from_space_whatever_the_tier() {
        let at = |height_m: f64| DVec3::new(MEAN_RADIUS_M + height_m, 0.0, 0.0);
        assert_eq!(allowed_error_px(3.0, at(1000.0)), 3.0);
        assert_eq!(allowed_error_px(3.0, at(9.0e6)), ERROR_FROM_SPACE_PX);
        let between = allowed_error_px(3.0, at(300_000.0));
        assert!(between > ERROR_FROM_SPACE_PX && between < 3.0);
        // What is sharper already stays so.
        assert_eq!(allowed_error_px(0.5, at(9.0e6)), 0.5);
    }

    #[test]
    fn a_regional_layer_is_ignored_from_far_away_and_refines_close_up() {
        let index = regional_index();
        assert_eq!(index.min_level(), Some(11));
        assert!(!index.roots().is_empty());
        let mut streamer = TileStreamer::new(index, QualityTier::High.settings(false));

        let orbit = looking_down(34.03, -118.5, 5_000_000.0);
        let far = streamer.update(&orbit, 1.0);
        assert!(far.requests.is_empty() && far.visible.is_empty());

        let elsewhere = looking_down(40.0, -100.0, 2_000.0);
        let away = streamer.update(&elsewhere, 1.0);
        assert!(away.requests.is_empty() && away.visible.is_empty());

        let high = looking_down(34.03, -118.5, 50_000.0);
        let coarse = settle(&mut streamer, &high);
        assert!(!coarse.visible.is_empty());
        assert!(
            coarse.visible.iter().all(|tile| tile.level <= 12),
            "{:?}",
            coarse.visible
        );

        let low = looking_down(34.03, -118.5, 600.0);
        let fine = settle(&mut streamer, &low);
        assert!(fine.visible.iter().any(|tile| tile.level == 15));
        assert!(covers_exactly_once(&fine.visible, 34.03, -118.5));

        // Back in orbit the layer asks for nothing and draws nothing.
        let gone = streamer.update(&orbit, 1.0);
        assert!(gone.visible.is_empty() && gone.requests.is_empty());
    }

    #[test]
    fn what_is_under_the_eye_is_asked_for_at_once_and_nothing_more_in_the_end() {
        let settings = QualityTier::Medium.settings(true);
        let view = looking_down(34.0086, -118.4986, 800.0);
        // Each tile takes three frames to come.
        let mut streamer = TileStreamer::new(index(), settings);
        let mut coming = std::collections::VecDeque::new();
        let (latitude, longitude) = (34.0086_f64.to_radians(), (-118.4986_f64).to_radians());
        let finest = TileId::containing(12, latitude, longitude);
        let mut frames = 0;
        while !streamer.is_ready(finest) {
            frames += 1;
            assert!(frames < 40, "one level after the other");
            let update = streamer.update(&view, 1.0);
            coming.push_back(update.requests);
            if coming.len() > 3 {
                for (id, _) in coming.pop_front().into_iter().flatten() {
                    streamer.tile_ready(id, TILE_BYTES, 0.0, 500.0);
                }
            }
        }
        // The ground comes to be the same as when each was asked for in its turn.
        for (id, _) in coming.into_iter().flatten() {
            streamer.tile_ready(id, TILE_BYTES, 0.0, 500.0);
        }
        settle(&mut streamer, &view);
        let all = streamer.update(&view, 1.0);
        assert!(all.visible.contains(&finest));
        assert!(all.cancellations.is_empty());
        // Nothing was asked for that is not near what is drawn.
        let drawn: BTreeSet<TileId> = (all.visible.iter())
            .flat_map(|id| std::iter::successors(Some(*id), TileId::parent))
            .collect();
        let is_near = |id: &TileId| id.parent().is_none_or(|parent| drawn.contains(&parent));
        assert!(streamer.tiles.keys().all(is_near));
    }

    #[test]
    fn nothing_is_drawn_until_the_hemispheres_arrive() {
        let mut streamer = TileStreamer::new(index(), QualityTier::High.settings(false));
        let view = looking_down(34.0086, -118.4986, 20_000_000.0);
        let first = streamer.update(&view, 1.0);
        assert!(first.visible.is_empty());
        let asked: Vec<TileId> = first.requests.iter().map(|(id, _)| *id).collect();
        assert_eq!(asked[..2], TileId::ROOTS);
        let second = streamer.update(&view, 1.0);
        assert!(
            second.requests.iter().all(|(id, _)| !asked.contains(id)),
            "a tile is asked for once"
        );
        streamer.tile_ready(TileId::ROOTS[0], TILE_BYTES, 0.0, 0.0);
        let third = streamer.update(&view, 1.0);
        assert!(third.visible.contains(&TileId::ROOTS[0]));
    }

    #[test]
    fn a_tile_drawn_in_more_detail_weighs_more() {
        let mut streamer = TileStreamer::new(index(), QualityTier::High.settings(false));
        let view = looking_down(34.0086, -118.4986, 20_000_000.0);
        settle(&mut streamer, &view);
        let before = streamer.stats().ready_bytes;
        streamer.tile_weighs(TileId::ROOTS[0], TILE_BYTES + 1_000);
        streamer.update(&view, 1.0);
        assert_eq!(streamer.stats().ready_bytes, before + 1_000);
        // One that is not there weighs nothing.
        let nowhere = TileId {
            level: 9,
            ..TileId::ROOTS[0]
        };
        streamer.tile_weighs(nowhere, 5_000);
        assert_eq!(streamer.stats().ready_bytes, before + 1_000);
    }

    #[test]
    fn detail_follows_the_camera_down_to_the_finest_level() {
        let mut streamer = TileStreamer::new(index(), QualityTier::High.settings(false));
        let from_space = settle(
            &mut streamer,
            &looking_down(34.0086, -118.4986, 20_000_000.0),
        );
        let coarsest = from_space
            .visible
            .iter()
            .map(|tile| tile.level)
            .max()
            .unwrap();
        assert!(
            coarsest <= 3,
            "from 20 000 km the globe needs only coarse tiles, got level {coarsest}"
        );
        assert!(covers_exactly_once(&from_space.visible, 34.0086, -118.4986));

        let low = settle(&mut streamer, &looking_down(34.0086, -118.4986, 800.0));
        let under_camera =
            TileId::containing(12, 34.0086_f64.to_radians(), (-118.4986_f64).to_radians());
        assert!(
            low.visible.contains(&under_camera),
            "the finest tile is drawn under the camera"
        );
        assert!(covers_exactly_once(&low.visible, 34.0086, -118.4986));
        assert!(low.visible.len() < 200, "{} tiles drawn", low.visible.len());
    }

    #[test]
    fn the_ground_never_shows_a_hole_or_an_overlap_while_tiles_arrive() {
        let mut streamer = TileStreamer::new(index(), QualityTier::High.settings(false));
        let view = looking_down(34.0086, -118.4986, 3_000.0);
        let mut frames_with_ground = 0;
        for _ in 0..400 {
            let update = streamer.update(&view, 1.0);
            // Deliver only one tile a frame, the slowest a source could be.
            if let Some((id, _)) = update.requests.first() {
                streamer.tile_ready(*id, TILE_BYTES, 0.0, 500.0);
            }
            for (id, _) in update.requests.iter().skip(1) {
                // The rest stay on request.
                assert!(!streamer.is_ready(*id));
            }
            if update.visible.is_empty() {
                continue;
            }
            frames_with_ground += 1;
            for (latitude, longitude) in [(34.0086, -118.4986), (34.012, -118.49), (34.0, -118.51)]
            {
                assert!(
                    covers_exactly_once(&update.visible, latitude, longitude),
                    "hole or overlap at {latitude} {longitude}"
                );
            }
            // No drawn tile is an ancestor of another drawn tile.
            for tile in &update.visible {
                let mut ancestor = tile.parent();
                while let Some(parent) = ancestor {
                    assert!(!update.visible.contains(&parent));
                    ancestor = parent.parent();
                }
            }
        }
        assert!(frames_with_ground > 300);
    }

    #[test]
    fn requests_are_limited_and_stale_ones_are_cancelled() {
        let settings = QualityTier::Low.settings(false);
        let mut streamer = TileStreamer::new(index(), settings);
        let here = looking_down(34.0086, -118.4986, 2_000.0);
        // Get the coarse tiles in, then leave fine ones on request.
        for _ in 0..12 {
            let update = streamer.update(&here, 1.0);
            assert!(update.requests.len() <= settings.max_requests_in_flight);
            for (id, _) in update.requests.iter().filter(|(id, _)| id.level < 6) {
                streamer.tile_ready(*id, TILE_BYTES, 0.0, 0.0);
            }
        }
        assert!(streamer.stats().requested > 0);
        assert!(streamer.stats().requested <= settings.max_requests_in_flight);
        let elsewhere = looking_down(-20.0, 30.0, 15_000_000.0);
        let update = streamer.update(&elsewhere, 1.0);
        assert!(!update.cancellations.is_empty());
        assert!(
            update
                .cancellations
                .iter()
                .all(|id| !streamer.is_ready(*id))
        );
    }

    #[test]
    fn a_failed_tile_keeps_its_parent_on_screen_until_it_is_tried_again() {
        let mut streamer = TileStreamer::new(index(), QualityTier::High.settings(false));
        let view = looking_down(34.0086, -118.4986, 800.0);
        let broken = TileId::containing(9, 34.0086_f64.to_radians(), (-118.4986_f64).to_radians());
        let mut asked = 0;
        for _ in 0..200 {
            let update = streamer.update(&view, 1.0);
            for (id, _) in &update.requests {
                if *id == broken {
                    asked += 1;
                    streamer.tile_failed(*id);
                } else {
                    streamer.tile_ready(*id, TILE_BYTES, 0.0, 500.0);
                }
            }
        }
        assert_eq!(asked, 1);
        let update = streamer.update(&view, 1.0);
        assert!(update.visible.contains(&broken.parent().unwrap()));
        assert!(covers_exactly_once(&update.visible, 34.0086, -118.4986));
        assert_eq!(streamer.stats().failed, 1);

        streamer.retry(broken.parent().unwrap());
        assert!(
            streamer.is_ready(broken.parent().unwrap()),
            "it had not failed"
        );
        streamer.retry(broken);
        let update = streamer.update(&view, 1.0);
        assert!(update.requests.iter().any(|(id, _)| *id == broken));
        streamer.tile_ready(broken, TILE_BYTES, 0.0, 500.0);
        let update = streamer.update(&view, 1.0);
        assert!(!update.visible.contains(&broken.parent().unwrap()));
        assert_eq!(streamer.stats().failed, 0);
    }

    #[test]
    fn a_view_too_big_for_the_budget_is_drawn_coarser_until_it_fits() {
        let view = looking_down(34.0086, -118.4986, 800.0);
        let roomy = QualityTier::High.settings(false);
        let mut reference = TileStreamer::new(index(), roomy);
        settle(&mut reference, &view);
        reference.update(&view, 1.0);
        let wanted = reference.stats().in_use as u64;
        assert_eq!(reference.memory_pressure(), 1.0);

        // Less than the view holds at full detail, counting the
        // coarser tiles above the ones drawn.
        let mut tight = roomy;
        tight.tile_memory_bytes = wanted * TILE_BYTES * 17 / 20;
        let mut streamer = TileStreamer::new(index(), tight);
        let mut last = StreamUpdate::default();
        for _ in 0..600 {
            last = streamer.update(&view, 1.0);
            for (id, _) in &last.requests {
                streamer.tile_ready(*id, TILE_BYTES, 0.0, 500.0);
            }
        }
        assert!(streamer.memory_pressure() > 1.0);
        assert!(streamer.memory_pressure() <= PRESSURE_LIMIT);
        assert!(
            streamer.stats().ready_bytes <= tight.tile_memory_bytes,
            "{} tiles held, {} in use, pressure {}, {} allowed",
            streamer.stats().ready,
            streamer.stats().in_use,
            streamer.memory_pressure(),
            tight.tile_memory_bytes / TILE_BYTES
        );
        assert!(covers_exactly_once(&last.visible, 34.0086, -118.4986));
        // The picture is steady, not swinging between two levels of detail.
        let pressure = streamer.memory_pressure();
        for _ in 0..120 {
            let update = streamer.update(&view, 1.0);
            assert!(update.requests.is_empty() && update.evictions.is_empty());
        }
        assert_eq!(streamer.memory_pressure(), pressure);

        // From far away the view fits again and the detail comes back.
        let far = looking_down(34.0086, -118.4986, 9_000_000.0);
        for _ in 0..400 {
            let update = streamer.update(&far, 1.0);
            for (id, _) in &update.requests {
                streamer.tile_ready(*id, TILE_BYTES, 0.0, 500.0);
            }
        }
        assert_eq!(streamer.memory_pressure(), 1.0);
    }

    #[test]
    fn memory_stays_within_budget_by_dropping_what_was_used_longest_ago() {
        let mut settings = QualityTier::High.settings(false);
        settings.tile_memory_bytes = 60 * TILE_BYTES;
        let mut streamer = TileStreamer::new(index(), settings);
        settle(&mut streamer, &looking_down(34.0086, -118.4986, 800.0));
        let loaded_low = streamer.stats().ready;
        // Fly away; the fine tiles over Santa Monica are no longer used.
        let mut evicted = Vec::new();
        let away = looking_down(34.15, -118.35, 600.0);
        for _ in 0..200 {
            let update = streamer.update(&away, 1.0);
            for (id, _) in &update.requests {
                streamer.tile_ready(*id, TILE_BYTES, 0.0, 500.0);
            }
            for id in &update.evictions {
                assert!(!update.visible.contains(id), "a drawn tile was freed");
                assert!(id.level > 0);
            }
            evicted.extend(update.evictions);
        }
        assert!(loaded_low > 20);
        assert!(!evicted.is_empty());
        let after = streamer.update(&away, 1.0);
        let stats = streamer.stats();
        assert!(stats.ready <= stats.in_use.max(60), "{stats:?}");
        assert!(!after.visible.is_empty());
        assert!(covers_exactly_once(&after.visible, 34.15, -118.35));
        // Every loaded tile still has its parent, so it can be reached.
        for id in evicted {
            assert!(!streamer.is_ready(id));
        }
    }

    #[test]
    fn a_larger_error_scale_draws_coarser_tiles() {
        let mut fine = TileStreamer::new(index(), QualityTier::High.settings(false));
        let view = looking_down(34.0086, -118.4986, 30_000.0);
        let detailed = settle(&mut fine, &view);
        let coarse = fine.update(&view, 4.0);
        let finest =
            |update: &StreamUpdate| update.visible.iter().map(|tile| tile.level).max().unwrap();
        assert!(finest(&coarse) < finest(&detailed));
        assert!(covers_exactly_once(&coarse.visible, 34.0086, -118.4986));
    }

    #[test]
    fn the_same_inputs_give_the_same_outputs() {
        let run = || {
            let mut streamer = TileStreamer::new(index(), QualityTier::Medium.settings(true));
            let mut log = Vec::new();
            for step in 0..60 {
                let view = looking_down(34.0086, -118.4986, 2_000_000.0 / f64::from(step + 1));
                let update = streamer.update(&view, 1.0);
                for (id, _) in &update.requests {
                    streamer.tile_ready(*id, TILE_BYTES, 0.0, 300.0);
                }
                log.push(update);
            }
            log
        };
        assert_eq!(run(), run());
    }
}
