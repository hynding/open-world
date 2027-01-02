//! A view that does not rise and fall with what carries the player.
//!
//! The height the camera looks from follows that of the vehicle slowly enough that a wave, a
//! stride or a bump goes by under it, and learns how fast the vehicle climbs, so that a hill
//! leaves it no lower than before. It is never far off, so the vehicle stays in the picture.

use ow_port_ui::{Anchor, PlacedWidget, Widget};
use ow_session::PlayerActivity;
use std::sync::Arc;

/// How quickly the height follows on water and on land, in radians per second.
const ON_WATER: f64 = 0.45;
const ON_LAND: f64 = 1.6;
/// The farthest it is ever from where it would be, in metres.
const MOST_M: f64 = 0.9;
/// Farther than this in one frame is somewhere else altogether, in metres.
const JUMPS_M: f64 = 4.0;
/// How wide and how high each half of the horizon's line is, how far from the middle it begins,
/// and how wide the dot there is, in logical pixels.
const LINE_PX: (u32, u32) = (190, 2);
const GAP_PX: f32 = 80.0;
const DOT_PX: u32 = 5;
/// The colour of both, in sRGB and alpha.
const COLOR: [u8; 4] = [255, 255, 255, 150];
/// What the pictures are known by, clear of those of other things.
const REVISION: u64 = 3 << 40;

/// How quickly the view follows in height whoever is carried so; `None` where it is all to be
/// seen, as on foot and in the air.
fn follows(activity: PlayerActivity) -> Option<f64> {
    Some(match activity {
        PlayerActivity::Boating
        | PlayerActivity::Sailing
        | PlayerActivity::JetSkiing
        | PlayerActivity::Paddling
        | PlayerActivity::Kayaking
        | PlayerActivity::Windsurfing
        | PlayerActivity::Swimming => ON_WATER,
        PlayerActivity::Driving
        | PlayerActivity::Riding
        | PlayerActivity::Passenger
        | PlayerActivity::OnBus
        | PlayerActivity::DrivingTrain => ON_LAND,
        _ => return None,
    })
}

/// The height the view is kept at.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Level {
    /// The height, in metres, and how fast it changes, in metres per second.
    at: Option<(f64, f64)>,
}

impl Level {
    /// The height to look from for somebody carried at `height_m`, `elapsed_s` after the last
    /// time.
    pub(super) fn follow(
        &mut self,
        height_m: f64,
        activity: PlayerActivity,
        elapsed_s: f64,
    ) -> f64 {
        let Some(quickly) = follows(activity).filter(|_| height_m.is_finite()) else {
            self.at = None;
            return height_m;
        };
        let Some((was_m, climbs_m_s)) = self.at else {
            self.at = Some((height_m, 0.0));
            return height_m;
        };
        let elapsed_s = elapsed_s.clamp(0.0, 0.25);
        let would_m = was_m + climbs_m_s * elapsed_s;
        let off_m = height_m - would_m;
        if off_m.abs() > JUMPS_M {
            self.at = Some((height_m, 0.0));
            return height_m;
        }
        let share = (quickly * elapsed_s).min(1.0);
        let now_m = (would_m + off_m * 2.0 * share).clamp(height_m - MOST_M, height_m + MOST_M);
        let climbs_m_s = climbs_m_s + off_m * share * quickly;
        self.at = Some((now_m, climbs_m_s));
        now_m
    }

    /// Forgets the height, for somebody who has the view move.
    pub(super) fn stop(&mut self) {
        self.at = None;
    }
}

/// The horizon and the middle of a view that looks `pitch_rad` above it and sees `lens_rad`
/// from top to bottom, in a window `high_px` logical pixels high, for somebody who is carried.
pub(crate) fn horizon(
    activity: PlayerActivity,
    pitch_rad: f64,
    lens_rad: f64,
    high_px: f32,
) -> Vec<PlacedWidget> {
    let is_carried = activity.in_vehicle() || activity.airborne();
    if !is_carried && follows(activity).is_none() {
        return Vec::new();
    }
    let solid = |offset_px, (width_px, height_px): (u32, u32)| {
        let rgba: Arc<[u8]> = COLOR.repeat((width_px * height_px) as usize).into();
        PlacedWidget {
            anchor: Anchor::Center,
            offset_px,
            widget: Widget::Image {
                width_px,
                height_px,
                revision: REVISION + u64::from(width_px),
                rgba,
            },
        }
    };
    let half_px = f64::from(high_px) * 0.5;
    let down_px = (pitch_rad.tan() / (lens_rad * 0.5).tan() * half_px) as f32;
    let dot_px = DOT_PX as f32;
    let mut widgets = vec![solid([-dot_px * 0.5, -dot_px * 0.5], (DOT_PX, DOT_PX))];
    if f64::from(down_px.abs()) < half_px {
        let top_px = down_px - LINE_PX.1 as f32 * 0.5;
        for left_px in [-GAP_PX - LINE_PX.0 as f32, GAP_PX] {
            widgets.push(solid([left_px, top_px], LINE_PX));
        }
    }
    widgets
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far a view goes up and down behind something whose height is `height_m` at each
    /// second, once it has settled.
    fn swing_m(activity: PlayerActivity, height_m: impl Fn(f64) -> f64) -> f64 {
        let mut level = Level::default();
        let (mut low_m, mut high_m) = (f64::MAX, f64::MIN);
        for frame in 0..3_600 {
            let seconds = f64::from(frame) / 60.0;
            let at_m = level.follow(height_m(seconds), activity, 1.0 / 60.0);
            if seconds > 30.0 {
                (low_m, high_m) = (low_m.min(at_m), high_m.max(at_m));
            }
        }
        high_m - low_m
    }

    #[test]
    fn waves_and_strides_go_by_under_the_view() {
        let wave = |seconds: f64| 0.5 * (seconds * std::f64::consts::TAU / 4.0).sin();
        assert!(swing_m(PlayerActivity::Boating, wave) < 0.65);
        let stride = |seconds: f64| 0.1 * (seconds * std::f64::consts::TAU * 2.0).sin();
        assert!(swing_m(PlayerActivity::Riding, stride) < 0.07);
        assert!(swing_m(PlayerActivity::OnFoot, stride) > 0.19);
    }

    #[test]
    fn a_hill_leaves_the_view_where_it_was_over_the_car() {
        let mut level = Level::default();
        let mut off_m = 0.0;
        for frame in 0..1_200 {
            let height_m = f64::from(frame) / 60.0 * 1.5;
            off_m = height_m - level.follow(height_m, PlayerActivity::Driving, 1.0 / 60.0);
            assert!(off_m.abs() <= MOST_M + 1e-9);
        }
        assert!(off_m.abs() < 0.03, "{off_m}");
        // Somebody who is put elsewhere takes the view along.
        assert_eq!(level.follow(300.0, PlayerActivity::Driving, 0.01), 300.0);
    }

    #[test]
    fn the_horizon_is_drawn_where_it_is_and_only_for_who_is_carried() {
        assert!(horizon(PlayerActivity::OnFoot, 0.0, 1.0, 720.0).is_empty());
        let level = horizon(PlayerActivity::Boating, 0.0, 1.0, 720.0);
        assert_eq!(level.len(), 3);
        assert_eq!(level[1].offset_px[1], -1.0);
        let down = horizon(PlayerActivity::Boating, -0.25, 1.0, 720.0);
        assert!(
            (-170.0..-165.0).contains(&(down[1].offset_px[1])),
            "{down:?}"
        );
        // Looking at the deck there is only the dot.
        assert_eq!(horizon(PlayerActivity::Boating, -0.9, 1.0, 720.0).len(), 1);
    }
}
