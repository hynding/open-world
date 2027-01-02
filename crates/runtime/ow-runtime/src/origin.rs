//! Keeping the renderer's origin near the camera.

use ow_math::DVec3;

/// Decides when to move the renderer's origin.
///
/// Renderers work in 32 bits, which is exact only near zero. The origin is
/// therefore kept within a fixed distance of the camera, and snapped to a grid
/// so that it moves rarely and by whole steps.
#[derive(Debug, Clone, PartialEq)]
pub struct OriginTracker {
    origin: DVec3,
    grid_m: f64,
    initialised: bool,
}

impl OriginTracker {
    /// The default spacing of origin positions, in metres. At this distance a
    /// 32-bit coordinate still resolves about a tenth of a millimetre.
    pub const DEFAULT_GRID_M: f64 = 1024.0;

    /// A tracker whose origin snaps to a grid of `grid_m` metres.
    pub fn new(grid_m: f64) -> Self {
        let grid = if grid_m.is_finite() && grid_m > 0.0 {
            grid_m
        } else {
            Self::DEFAULT_GRID_M
        };
        Self {
            origin: DVec3::ZERO,
            grid_m: grid,
            initialised: false,
        }
    }

    /// The current origin in world metres.
    pub fn origin(&self) -> DVec3 {
        self.origin
    }

    /// Reports the camera position. Returns the new origin when it has to
    /// move, which is when the camera is more than one grid step away from it.
    pub fn update(&mut self, camera: DVec3) -> Option<DVec3> {
        if !camera.is_finite() {
            return None;
        }
        let offset = (camera - self.origin).abs();
        if self.initialised
            && offset.x <= self.grid_m
            && offset.y <= self.grid_m
            && offset.z <= self.grid_m
        {
            return None;
        }
        let snap = |v: f64| (v / self.grid_m).round() * self.grid_m;
        self.origin = DVec3::new(snap(camera.x), snap(camera.y), snap(camera.z));
        self.initialised = true;
        Some(self.origin)
    }
}

impl Default for OriginTracker {
    fn default() -> Self {
        Self::new(Self::DEFAULT_GRID_M)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_origin_snaps_near_the_camera_and_then_holds() {
        let mut tracker = OriginTracker::default();
        let camera = DVec3::new(-2_503_123.4, -4_660_987.6, 3_551_555.5);
        let origin = tracker.update(camera).unwrap();
        assert!((camera - origin).abs().x <= 512.0 && (camera - origin).abs().y <= 512.0);
        assert_eq!(origin.x % 1024.0, 0.0);
        assert_eq!(tracker.update(camera + DVec3::new(300.0, 0.0, 0.0)), None);
        assert_eq!(tracker.origin(), origin);
    }

    #[test]
    fn the_origin_follows_a_camera_that_travels() {
        let mut tracker = OriginTracker::new(100.0);
        tracker.update(DVec3::ZERO);
        let mut moves = 0;
        for step in 0..1_000 {
            let camera = DVec3::new(f64::from(step) * 10.0, 0.0, 0.0);
            if tracker.update(camera).is_some() {
                moves += 1;
            }
            assert!((camera - tracker.origin()).length() <= 200.0);
        }
        assert!((40..=110).contains(&moves), "{moves} moves");
    }

    #[test]
    fn a_camera_that_is_not_finite_is_ignored() {
        let mut tracker = OriginTracker::default();
        assert_eq!(tracker.update(DVec3::new(f64::NAN, 0.0, 0.0)), None);
        assert_eq!(tracker.origin(), DVec3::ZERO);
    }
}
