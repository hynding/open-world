//! Matching detail to the device.

/// What is known about the device, gathered from the render and platform
/// adapters at startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DeviceReport {
    /// The device draws on a processor or an integrated, battery-saving chip
    /// rather than a dedicated graphics card.
    pub low_power_graphics: bool,
    /// Graphics memory in bytes, when the device says.
    pub graphics_memory_bytes: Option<u64>,
    /// Main memory in bytes, when the device says.
    pub memory_bytes: Option<u64>,
    /// The number of processor threads available.
    pub worker_threads: u32,
    /// The application runs inside a browser tab.
    pub browser: bool,
}

/// A named level of detail. The player can override the one picked for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum QualityTier {
    /// Phones, old laptops and software rendering.
    Low,
    /// Integrated graphics and browsers on ordinary computers.
    Medium,
    /// The minimum native hardware: a mid-range graphics card.
    High,
    /// A current high-end graphics card.
    Ultra,
}

/// The dials a tier sets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QualitySettings {
    /// A tile is replaced by more detailed ones when its simplification
    /// would be off by more than this many pixels. The main quality dial.
    pub max_screen_error_px: f64,
    /// The memory loaded tiles may take, in bytes, before the least recently
    /// used are dropped.
    pub tile_memory_bytes: u64,
    /// How many tiles may be on request at once.
    pub max_requests_in_flight: usize,
    /// How many arrived tiles may be turned into meshes in one frame.
    pub max_tile_builds_per_frame: usize,
    /// How far from the eye the sun's shadows are drawn, in metres. Zero
    /// draws none.
    pub shadows_to_m: f64,
    /// The most dots of the screen a scene is drawn with; a larger picture is enlarged from
    /// so many.
    pub most_px: f64,
    /// The frame rate to hold, in frames per second.
    pub target_frames_per_second: f64,
}

/// One gibibyte, in bytes.
const GIBIBYTE: u64 = 1 << 30;
/// One mebibyte, in bytes.
const MEBIBYTE: u64 = 1 << 20;

impl QualityTier {
    /// Every tier, from least to most detailed.
    pub const ALL: [Self; 4] = [Self::Low, Self::Medium, Self::High, Self::Ultra];

    /// The tier's name in lower case, as used in settings and on the command line.
    pub fn name(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Ultra => "ultra",
        }
    }

    /// The tier with a given name, ignoring case.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|tier| tier.name().eq_ignore_ascii_case(name.trim()))
    }

    /// Picks a tier from what is known about the device. When little is
    /// known the choice is cautious; the governor relaxes or tightens detail
    /// from there while the application runs.
    pub fn for_device(device: &DeviceReport) -> Self {
        let small_memory = device
            .memory_bytes
            .is_some_and(|bytes| bytes < 6 * GIBIBYTE);
        let few_threads = device.worker_threads < 4;
        let tier = if device.low_power_graphics {
            if small_memory || few_threads {
                Self::Low
            } else {
                Self::Medium
            }
        } else {
            match device.graphics_memory_bytes {
                Some(bytes) if bytes >= 10 * GIBIBYTE => Self::Ultra,
                Some(bytes) if bytes < 3 * GIBIBYTE => Self::Medium,
                _ => Self::High,
            }
        };
        // A browser tab has a tighter memory ceiling than a native program.
        if device.browser {
            tier.min(Self::High)
        } else {
            tier
        }
    }

    /// The dials this tier sets. A browser gets the web frame target and a
    /// smaller memory budget.
    pub fn settings(self, browser: bool) -> QualitySettings {
        let (
            max_screen_error_px,
            memory_mebibytes,
            max_requests_in_flight,
            max_tile_builds_per_frame,
            shadows_to_m,
            most_megapixels,
        ) = match self {
            // A tile's geometric error is about one pixel of its picture, so
            // the allowed error is also how many screen pixels one picture
            // pixel may cover: 1 is as sharp as the data, 3 is soft. A screen of 1920 by
            // 1080 has 2.1 megapixels, one of 2560 by 1440 has 3.7 and one of 3840 by 2160
            // has 8.3.
            Self::Low => (3.0, 192, 8, 3, 0.0, 1.6),
            Self::Medium => (2.0, 384, 12, 4, 120.0, 2.6),
            Self::High => (1.5, 768, 16, 6, 250.0, 3.7),
            Self::Ultra => (1.0, 1536, 24, 8, 500.0, 8.3),
        };
        QualitySettings {
            max_screen_error_px,
            tile_memory_bytes: memory_mebibytes * MEBIBYTE / if browser { 2 } else { 1 },
            max_requests_in_flight,
            shadows_to_m,
            max_tile_builds_per_frame,
            most_px: most_megapixels * 1e6,
            target_frames_per_second: if browser { 30.0 } else { 60.0 },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_follow_the_hardware() {
        let software = DeviceReport {
            low_power_graphics: true,
            worker_threads: 2,
            ..DeviceReport::default()
        };
        assert_eq!(QualityTier::for_device(&software), QualityTier::Low);
        let laptop = DeviceReport {
            low_power_graphics: true,
            worker_threads: 8,
            memory_bytes: Some(16 * GIBIBYTE),
            ..DeviceReport::default()
        };
        assert_eq!(QualityTier::for_device(&laptop), QualityTier::Medium);
        let minimum = DeviceReport {
            graphics_memory_bytes: Some(6 * GIBIBYTE),
            worker_threads: 6,
            ..DeviceReport::default()
        };
        assert_eq!(QualityTier::for_device(&minimum), QualityTier::High);
        let big = DeviceReport {
            graphics_memory_bytes: Some(16 * GIBIBYTE),
            worker_threads: 16,
            ..DeviceReport::default()
        };
        assert_eq!(QualityTier::for_device(&big), QualityTier::Ultra);
        assert_eq!(
            QualityTier::for_device(&DeviceReport {
                browser: true,
                ..big
            }),
            QualityTier::High
        );
    }

    #[test]
    fn higher_tiers_show_more_and_hold_more() {
        for pair in QualityTier::ALL.windows(2) {
            let (lower, higher) = (pair[0].settings(false), pair[1].settings(false));
            assert!(higher.max_screen_error_px < lower.max_screen_error_px);
            assert!(higher.tile_memory_bytes > lower.tile_memory_bytes);
            assert!(higher.most_px > lower.most_px);
        }
        let web = QualityTier::High.settings(true);
        assert_eq!(web.target_frames_per_second, 30.0);
        assert!(web.tile_memory_bytes < QualityTier::High.settings(false).tile_memory_bytes);
    }

    #[test]
    fn tiers_are_named() {
        for tier in QualityTier::ALL {
            assert_eq!(QualityTier::from_name(tier.name()), Some(tier));
        }
        assert_eq!(QualityTier::from_name(" ULTRA "), Some(QualityTier::Ultra));
        assert_eq!(QualityTier::from_name("extreme"), None);
    }
}
