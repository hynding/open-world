//! The list of tiles a tileset holds.

use ow_geo::TileId;
use std::fmt;

/// The first word of every tileset index, with the format version after it.
const HEADER: &str = "owtiles";
/// The version of the index format this crate reads and writes.
const VERSION: u32 = 1;
/// The most rectangles one level may list, which bounds what a hostile index
/// can make the reader hold.
const MAX_RANGES_PER_LEVEL: usize = 4096;

/// Why a tileset index could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TilesetIndexError {
    /// The line the problem is on, counted from 1.
    pub line: u32,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for TilesetIndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "tileset index line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for TilesetIndexError {}

/// An inclusive rectangle of columns and rows at one level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Range {
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
}

/// What a tileset holds: which tiles exist at each level, and how they were
/// made. The client reads this first, so it never asks for a tile that is
/// not there.
///
/// The format is plain text, one fact per line:
///
/// ```text
/// owtiles 1
/// layer terrain
/// state base
/// samples 65
/// attribution Elevation: USGS 3DEP
/// level 0 0 0 1 0
/// level 1 0 0 3 1
/// ```
///
/// A `level` line gives a level and an inclusive rectangle of tiles as first
/// column, first row, last column, last row. A level may have several lines.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TilesetIndex {
    /// The kind of content, such as `terrain`.
    pub layer: String,
    /// The named version of the world, such as `base`.
    pub state: String,
    /// The number of heights along one side of each tile.
    pub samples: u16,
    /// The credit that must be shown for the data.
    pub attribution: String,
    levels: Vec<Vec<Range>>,
}

impl TilesetIndex {
    /// The most tiles a tileset may have at its coarsest level. A tileset
    /// with more should add a coarser level above them.
    pub const MAX_ROOTS: usize = 4_096;

    /// An empty index for a layer and state.
    pub fn new(layer: &str, state: &str, samples: u16, attribution: &str) -> Self {
        Self {
            layer: layer.to_owned(),
            state: state.to_owned(),
            samples,
            attribution: attribution.to_owned(),
            levels: Vec::new(),
        }
    }

    /// Records that every tile in an inclusive rectangle exists at a level.
    /// Rectangles reaching outside the level are trimmed to it, and levels
    /// beyond the finest are ignored.
    pub fn add_range(&mut self, level: u8, x0: u32, y0: u32, x1: u32, y1: u32) {
        if level > TileId::MAX_LEVEL || x0 > x1 || y0 > y1 {
            return;
        }
        let (x1, y1) = (
            x1.min(TileId::columns(level) - 1),
            y1.min(TileId::rows(level) - 1),
        );
        if x0 > x1 || y0 > y1 {
            return;
        }
        let level = usize::from(level);
        if self.levels.len() <= level {
            self.levels.resize(level + 1, Vec::new());
        }
        if let Some(ranges) = self.levels.get_mut(level) {
            ranges.push(Range { x0, y0, x1, y1 });
        }
    }

    /// Whether the tileset holds a tile.
    pub fn contains(&self, id: TileId) -> bool {
        self.levels
            .get(usize::from(id.level))
            .is_some_and(|ranges| {
                ranges
                    .iter()
                    .any(|r| (r.x0..=r.x1).contains(&id.x) && (r.y0..=r.y1).contains(&id.y))
            })
    }

    /// Whether the tileset holds all four children of a tile, which is what
    /// lets the tile be replaced by them.
    pub fn has_children(&self, id: TileId) -> bool {
        id.children()
            .is_some_and(|children| children.iter().all(|child| self.contains(*child)))
    }

    /// The coarsest level with any tiles, or `None` when the index is empty.
    pub fn min_level(&self) -> Option<u8> {
        self.levels
            .iter()
            .position(|ranges| !ranges.is_empty())
            .and_then(|level| u8::try_from(level).ok())
    }

    /// The tiles of the coarsest level, where streaming starts. For a
    /// tileset that covers the globe these are the two hemispheres; for one
    /// that covers a region they are the region's coarsest tiles. At most
    /// [`TilesetIndex::MAX_ROOTS`] are returned.
    pub fn roots(&self) -> Vec<TileId> {
        let Some(level) = self.min_level() else {
            return Vec::new();
        };
        let mut roots: Vec<TileId> = self
            .levels
            .get(usize::from(level))
            .into_iter()
            .flatten()
            .flat_map(|r| (r.y0..=r.y1).flat_map(move |y| (r.x0..=r.x1).map(move |x| (x, y))))
            .filter_map(|(x, y)| TileId::new(level, x, y))
            .take(Self::MAX_ROOTS)
            .collect();
        roots.sort();
        roots.dedup();
        roots
    }

    /// The finest level with any tiles, or `None` when the index is empty.
    pub fn max_level(&self) -> Option<u8> {
        self.levels
            .iter()
            .rposition(|ranges| !ranges.is_empty())
            .and_then(|level| u8::try_from(level).ok())
    }

    /// The number of tiles listed, counting a tile once for each rectangle
    /// that includes it.
    pub fn tile_count(&self) -> u64 {
        self.levels
            .iter()
            .flatten()
            .map(|r| u64::from(r.x1 - r.x0 + 1) * u64::from(r.y1 - r.y0 + 1))
            .sum()
    }

    /// Writes the index as text.
    pub fn to_text(&self) -> String {
        let mut text = format!(
            "{HEADER} {VERSION}\nlayer {}\nstate {}\nsamples {}\nattribution {}\n",
            self.layer,
            self.state,
            self.samples,
            self.attribution.replace('\n', " ")
        );
        for (level, ranges) in self.levels.iter().enumerate() {
            for r in ranges {
                text.push_str(&format!(
                    "level {level} {} {} {} {}\n",
                    r.x0, r.y0, r.x1, r.y1
                ));
            }
        }
        text
    }

    /// Reads an index from text, rejecting anything malformed.
    pub fn parse(text: &str) -> Result<Self, TilesetIndexError> {
        let mut index = Self::default();
        let mut seen_header = false;
        for (number, line) in text.lines().enumerate() {
            let line_number = u32::try_from(number + 1).unwrap_or(u32::MAX);
            let fail = |message: &str| TilesetIndexError {
                line: line_number,
                message: message.to_owned(),
            };
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, rest) = line.split_once(' ').unwrap_or((line, ""));
            let rest = rest.trim();
            if !seen_header {
                if key != HEADER {
                    return Err(fail("the first line must start with owtiles"));
                }
                if rest.parse::<u32>().ok() != Some(VERSION) {
                    return Err(fail("this version of the index format is not supported"));
                }
                seen_header = true;
                continue;
            }
            match key {
                "layer" => index.layer = rest.to_owned(),
                "state" => index.state = rest.to_owned(),
                "attribution" => index.attribution = rest.to_owned(),
                "samples" => {
                    index.samples = rest
                        .parse()
                        .map_err(|_| fail("samples must be a whole number"))?
                }
                "level" => {
                    let mut numbers = rest.split_whitespace().map(str::parse::<u32>);
                    let mut next = || {
                        numbers
                            .next()
                            .and_then(Result::ok)
                            .ok_or_else(|| fail("a level line needs five whole numbers"))
                    };
                    let (level, x0, y0, x1, y1) = (next()?, next()?, next()?, next()?, next()?);
                    let level = u8::try_from(level)
                        .ok()
                        .filter(|level| *level <= TileId::MAX_LEVEL)
                        .ok_or_else(|| fail("the level is too fine"))?;
                    if x0 > x1 || y0 > y1 || TileId::new(level, x1, y1).is_none() {
                        return Err(fail("the rectangle is not inside the level"));
                    }
                    if index
                        .levels
                        .get(usize::from(level))
                        .is_some_and(|ranges| ranges.len() >= MAX_RANGES_PER_LEVEL)
                    {
                        return Err(fail("too many rectangles for one level"));
                    }
                    index.add_range(level, x0, y0, x1, y1);
                }
                // Unknown keys are skipped so that later versions can add facts.
                _ => {}
            }
        }
        if !seen_header {
            return Err(TilesetIndexError {
                line: 1,
                message: "the index is empty".to_owned(),
            });
        }
        if index.samples < 2 {
            return Err(TilesetIndexError {
                line: 1,
                message: "the index does not give a usable samples count".to_owned(),
            });
        }
        Ok(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> TilesetIndex {
        let mut index = TilesetIndex::new("terrain", "base", 65, "Elevation: USGS 3DEP");
        index.add_range(0, 0, 0, 1, 0);
        index.add_range(1, 0, 0, 3, 1);
        index.add_range(2, 2, 2, 3, 3);
        index
    }

    #[test]
    fn tiles_inside_a_listed_rectangle_exist() {
        let index = sample();
        assert!(index.contains(TileId::ROOTS[1]));
        assert!(index.contains(TileId::new(2, 3, 2).unwrap()));
        assert!(!index.contains(TileId::new(2, 1, 2).unwrap()));
        assert!(!index.contains(TileId::new(3, 0, 0).unwrap()));
        assert_eq!(index.max_level(), Some(2));
        assert_eq!(index.tile_count(), 2 + 8 + 4);
    }

    #[test]
    fn a_tile_has_children_only_when_all_four_exist() {
        let index = sample();
        assert!(index.has_children(TileId::ROOTS[0]));
        assert!(index.has_children(TileId::new(1, 1, 1).unwrap()));
        assert!(!index.has_children(TileId::new(1, 0, 0).unwrap()));
        assert!(!index.has_children(TileId::new(2, 2, 2).unwrap()));
    }

    #[test]
    fn the_text_form_round_trips() {
        let index = sample();
        let text = index.to_text();
        assert!(text.starts_with("owtiles 1\n"));
        assert_eq!(TilesetIndex::parse(&text).unwrap(), index);
        let with_extras = format!("# a comment\n\n{text}future-key something\n");
        assert_eq!(TilesetIndex::parse(&with_extras).unwrap(), index);
    }

    #[test]
    fn malformed_indexes_are_refused() {
        assert!(TilesetIndex::parse("").is_err());
        assert!(TilesetIndex::parse("tiles 1\n").is_err());
        assert!(TilesetIndex::parse("owtiles 2\nsamples 65\n").is_err());
        assert!(
            TilesetIndex::parse("owtiles 1\nlayer terrain\n").is_err(),
            "no samples"
        );
        let error = TilesetIndex::parse("owtiles 1\nsamples 65\nlevel 0 0 0 5 0\n").unwrap_err();
        assert_eq!(error.line, 3);
        assert!(TilesetIndex::parse("owtiles 1\nsamples 65\nlevel 0 0 0\n").is_err());
        assert!(TilesetIndex::parse("owtiles 1\nsamples 65\nlevel 99 0 0 0 0\n").is_err());
    }

    #[test]
    fn ranges_outside_a_level_are_trimmed_or_dropped() {
        let mut index = TilesetIndex::new("terrain", "base", 65, "");
        index.add_range(0, 0, 0, 50, 50);
        index.add_range(0, 9, 0, 10, 0);
        index.add_range(1, 3, 1, 2, 1);
        assert_eq!(index.tile_count(), 2);
    }
}
