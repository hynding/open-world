//! The shadows the clouds throw on the land.
//!
//! Where the renderer can shine the sun through a picture, that picture is the pattern of
//! the clouds as the sun sees it, and patches of shade move over the land with the wind.
//! Where it cannot, all of the sunlight dims while a cloud stands between the sun and the
//! eye.

use ow_geo::LocalFrame;
use ow_math::{DVec3, Transform};
use ow_port_render::{
    LightMask, RenderError, RenderPort, TextureData, TextureFormat, TextureHandle,
};

/// The picture's side, in pixels.
const PIXELS: usize = 512;
/// How far over the land the picture reaches, in metres.
const ACROSS_M: f64 = 14_000.0;
/// The share of the way from the picture's middle to its edge at which it starts to turn
/// into plain haze, so that no seam shows where it repeats.
const FADES_FROM: f64 = 0.75;
/// How far the eye's part of the clouds gets from the middle of the picture before
/// another is made, in metres.
const MAKES_ANEW_M: f64 = 2_500.0;
/// The cosine of how far the sun moves before another is made: two degrees.
const TURNS_ANEW_COS: f64 = 0.999_39;
/// The sine of the lowest sun that throws shadows of clouds on the land.
const LOWEST_SUN: f64 = 0.12;
/// How long the eye, or the light where all of it dims at once, takes to go most of the
/// way to another brightness, in seconds.
const DIMS_IN_S: f64 = 1.2;
/// How far along its rays the light looks, in metres: only the direction counts.
const AIM_M: f64 = 1_000.0;

/// The clouds as they are over the land.
pub(super) struct Overhead<'a> {
    /// How much of the light a cloud at a point of the pattern takes, 0 to 1, for a point
    /// in metres east and south.
    pub stops: &'a dyn Fn(f64, f64) -> f64,
    /// The share of the light that comes through on average.
    pub average: f64,
    /// What tells one pattern from another.
    pub key: i32,
    /// What the pattern is measured in.
    pub frame: LocalFrame,
    /// How far the pattern has moved from there, in metres east and south.
    pub moved_m: (f64, f64),
    /// The distance at which it repeats, in metres.
    pub repeat_m: f64,
    /// How high the clouds are, in metres above the ellipsoid.
    pub height_m: f64,
}

/// What the sun has to shine through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CloudShade {
    /// The share of its light that reaches the eye.
    pub at_eye: f64,
    /// A picture whose red is the share of the light that comes through, with where the
    /// light must stand, in Earth-centred metres, and how it is turned. `None` where all
    /// of the light is dimmed to what reaches the eye.
    pub picture: Option<(LightMask, Transform)>,
}

/// A picture that has been made.
#[derive(Debug)]
struct Made {
    key: i32,
    texture: TextureHandle,
    /// Its middle, in the pattern's own metres east and south.
    middle_m: (f64, f64),
    /// The way to the sun it was made for, in the local frame.
    toward: DVec3,
    frame: LocalFrame,
}

/// Makes the shadows of clouds.
#[derive(Debug, Default)]
pub(super) struct Shades {
    made: Option<Made>,
    /// The share of the light that reaches the eye.
    share: Option<f64>,
}

/// The way across the light that is level, and the way across it that leans up, for a
/// light from `toward`, all in a local frame with Y up.
fn across(toward: DVec3) -> (DVec3, DVec3) {
    let level = DVec3::Y.cross(toward).normalize_or(DVec3::X);
    (level, toward.cross(level).normalize_or(DVec3::Z))
}

/// Where the sun's ray through a point in a local frame crosses the height `height_m`.
fn crosses(from: DVec3, toward: DVec3, height_m: f64) -> DVec3 {
    from + toward * ((height_m - from.y) / toward.y)
}

/// The picture for a sun at `toward` whose middle lies at `middle_m` of the pattern.
fn picture(overhead: &Overhead<'_>, middle_m: (f64, f64), toward: DVec3) -> TextureData {
    let (level, lean) = across(toward);
    // How far a step up the picture goes along the clouds.
    let up = lean - toward * (lean.y / toward.y);
    let tall_m = ACROSS_M * toward.y;
    let mut pixels = Vec::with_capacity(PIXELS * PIXELS * 4);
    let share = |index: usize| (index as f64 + 0.5) / PIXELS as f64 - 0.5;
    for row in 0..PIXELS {
        // The first row lies toward the light's -Y and the first column toward its +X.
        let y = share(row);
        for column in 0..PIXELS {
            let x = -share(column);
            let over = level * (x * ACROSS_M) + up * (y * tall_m);
            let stops = (overhead.stops)(middle_m.0 + over.x, middle_m.1 + over.z);
            let edge = (x.abs().max(y.abs()) * 2.0 - FADES_FROM) / (1.0 - FADES_FROM);
            let through = 1.0 - stops;
            let shown = through + (overhead.average - through) * edge.clamp(0.0, 1.0);
            let byte = (shown.clamp(0.0, 1.0) * 255.0).round() as u8;
            pixels.extend([byte, byte, byte, u8::MAX]);
        }
    }
    TextureData {
        width: PIXELS as u32,
        height: PIXELS as u32,
        format: TextureFormat::Rgba8Linear,
        pixels,
        repeat: true,
    }
}

impl Shades {
    /// What the sun or the moon in the direction `toward`, in the world's axes, has to
    /// shine through for an eye at `eye`, in Earth-centred metres, `elapsed_seconds` after
    /// the last time. `None` stands for nothing: no cloud, or a light too low.
    pub fn update(
        &mut self,
        render: &mut dyn RenderPort,
        overhead: Option<&Overhead<'_>>,
        eye: DVec3,
        toward: DVec3,
        elapsed_seconds: f64,
    ) -> Result<Option<CloudShade>, RenderError> {
        let lit = overhead.and_then(|overhead| {
            let local = overhead.frame.direction_to_local(toward);
            (local.y > LOWEST_SUN).then_some((overhead, local))
        });
        let Some((overhead, toward)) = lit else {
            self.share = None;
            return Ok(None);
        };
        let here = crosses(overhead.frame.to_local(eye), toward, overhead.height_m);
        let on_pattern = (here.x - overhead.moved_m.0, here.z - overhead.moved_m.1);
        let through = 1.0 - (overhead.stops)(on_pattern.0, on_pattern.1);
        let step = 1.0 - (-elapsed_seconds.max(0.0) / DIMS_IN_S).exp();
        let was = self.share.unwrap_or(through);
        let at_eye = was + (through - was) * step;
        self.share = Some(at_eye);
        if !render.capabilities().light_masks {
            return Ok(Some(CloudShade {
                at_eye,
                picture: None,
            }));
        }
        // The pattern starts over after a whole repeat, and so may the picture's middle.
        let nearest = |middle: f64, here: f64| {
            middle + ((here - middle) / overhead.repeat_m).round() * overhead.repeat_m
        };
        let middle_of = |made: &Made| {
            (
                nearest(made.middle_m.0, on_pattern.0),
                nearest(made.middle_m.1, on_pattern.1),
            )
        };
        let still_good = self.made.as_ref().is_some_and(|made| {
            let middle = middle_of(made);
            made.key == overhead.key
                && made.frame == overhead.frame
                && made.toward.dot(toward) > TURNS_ANEW_COS
                && (middle.0 - on_pattern.0).hypot(middle.1 - on_pattern.1) < MAKES_ANEW_M
        });
        if !still_good {
            let texture = render.create_texture(picture(overhead, on_pattern, toward))?;
            let old = self.made.replace(Made {
                key: overhead.key,
                texture,
                middle_m: on_pattern,
                toward,
                frame: overhead.frame,
            });
            if let Some(old) = old {
                render.destroy_texture(old.texture)?;
            }
        }
        let Some(made) = &self.made else {
            return Ok(None);
        };
        let middle = middle_of(made);
        let at = DVec3::new(
            middle.0 + overhead.moved_m.0,
            overhead.height_m,
            middle.1 + overhead.moved_m.1,
        );
        let frame = &overhead.frame;
        let (_, lean) = across(toward);
        let place = frame.to_world(at);
        let rays = frame.direction_to_world(toward) * -1.0;
        let mask = LightMask {
            picture: made.texture,
            across_m: [ACROSS_M as f32, (ACROSS_M * toward.y) as f32],
        };
        let at = Transform::from_translation(place).looking_at(
            place + rays * AIM_M,
            frame.direction_to_world(lean).as_vec3(),
        );
        Ok(Some(CloudShade {
            at_eye,
            picture: Some((mask, at)),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::Geodetic;
    use ow_null::NullRender;

    /// Cloud over everything more than 2 km east of the frame's middle.
    fn overhead(stops: &dyn Fn(f64, f64) -> f64, moved_m: (f64, f64)) -> Overhead<'_> {
        Overhead {
            stops,
            average: 0.5,
            key: 4,
            frame: LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 0.0)),
            moved_m,
            repeat_m: 9_000.0,
            height_m: 1_500.0,
        }
    }

    fn east_half(east_m: f64, _south_m: f64) -> f64 {
        if east_m > 2_000.0 { 0.9 } else { 0.0 }
    }

    #[test]
    fn the_shade_falls_where_the_sun_shines_through_the_clouds() {
        let toward = DVec3::new(0.6, 0.6, 0.53).normalize_or(DVec3::Y);
        let clouds = overhead(&east_half, (0.0, 0.0));
        let made = picture(&clouds, (0.0, 0.0), toward);
        let (level, lean) = across(toward);
        // Which pixel each point of the ground is lit through.
        for (east_m, south_m) in [(-900.0, 400.0), (300.0, -800.0), (900.0, 700.0)] {
            let from = DVec3::new(east_m, 0.0, south_m);
            let over = crosses(from, toward, 1_500.0);
            let off = from - DVec3::new(0.0, 1_500.0, 0.0);
            let x = off.dot(level) / ACROSS_M;
            let y = off.dot(lean) / (ACROSS_M * toward.y);
            let pixel = |share: f64| ((share + 0.5) * PIXELS as f64) as usize;
            let red = made.pixels[(pixel(y) * PIXELS + pixel(-x)) * 4];
            let is_shaded = over.x > 2_000.0;
            assert_eq!(red < 100, is_shaded, "{east_m} {south_m}: {red}");
        }
        // The edges are even, so that no seam shows.
        assert!((120..=136).contains(&made.pixels[0]), "{}", made.pixels[0]);
    }

    #[test]
    fn all_the_light_dims_under_a_cloud_where_no_picture_can_be_shown() {
        let mut render = NullRender::new();
        let mut shades = Shades::default();
        let clouds = overhead(&east_half, (0.0, 0.0));
        let up = clouds.frame.direction_to_world(DVec3::Y);
        let mut share = |east_m: f64, seconds: f64| {
            let eye = clouds.frame.to_world(DVec3::new(east_m, 0.0, 0.0));
            match shades.update(&mut render, Some(&clouds), eye, up, seconds) {
                Ok(Some(shade)) if shade.picture.is_none() => shade.at_eye,
                other => panic!("{other:?}"),
            }
        };
        assert_eq!(share(0.0, 0.1), 1.0);
        let passing = share(3_000.0, 0.5);
        assert!((0.3..0.9).contains(&passing), "{passing}");
        assert!(share(3_000.0, 30.0) < 0.11);
        // No cloud, and no sun to speak of, shade nothing.
        let eye = clouds.frame.to_world(DVec3::ZERO);
        assert_eq!(shades.update(&mut render, None, eye, up, 0.1), Ok(None));
        let low = clouds.frame.direction_to_world(DVec3::X);
        assert_eq!(
            shades.update(&mut render, Some(&clouds), eye, low, 0.1),
            Ok(None)
        );
    }
}
