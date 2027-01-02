//! Choosing which place names to show and where on the screen.

use crate::earth::guide::ShopSign;
use crate::earth::pins::covers;
use ow_built::{Label, LabelKind};
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_platform::Viewport;
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use ow_world::View;

/// The distance, in metres, from which the most important names (rank 0)
/// are shown.
const RANK_ZERO_DISTANCE_M: f64 = 400_000.0;
/// Each rank is shown from this many times nearer than the rank before.
const DISTANCE_STEP_PER_RANK: f64 = 3.0;
/// From this height above the ground, in metres, names are shown from their full distance.
const FULL_REACH_HEIGHT_M: f64 = 150.0;
/// The share of their full distance names are shown from at eye height.
const GROUND_REACH: f64 = 0.12;
/// The farthest name shown to somebody in a street, in metres, and how many metres farther each
/// metre above the ground lets one see.
const IN_STREETS_M: f64 = 600.0;
const FARTHER_PER_M: f64 = 100.0;
/// The most names on screen at once.
pub const MAX_LABELS: usize = 48;
/// The height of the largest names, in logical pixels.
const LARGEST_TEXT_PX: f32 = 22.0;
/// The height of the smallest names, in logical pixels.
const SMALLEST_TEXT_PX: f32 = 12.0;
/// How much smaller each rank's text is, in logical pixels.
const TEXT_STEP_PX: f32 = 2.0;
/// The width of an average letter as a fraction of the text height.
pub(super) const LETTER_WIDTH: f32 = 0.55;
/// Empty space kept around each name, in logical pixels.
const PADDING_PX: f32 = 6.0;
/// How far above its place a name floats, in metres, so it clears roofs.
const LIFT_M: f64 = 30.0;
/// How far away a shop's name is shown from, in metres.
pub(super) const SIGN_REACH_M: f64 = 45.0;
/// Nearer than this, in metres, the name painted on the shop's awning is read instead.
const PAINT_READS_M: f64 = 10.0;
/// The most shop names shown at once.
const MAX_SIGNS: usize = 12;
/// The height of a shop's name, in logical pixels.
const SIGN_TEXT_PX: f32 = 13.0;
/// The colour of a shop's name: warm white.
const SIGN_COLOR: [f32; 4] = [1.0, 0.95, 0.8, 1.0];

/// How far away another player's name is shown from, in metres.
const NAME_REACH_M: f64 = 80.0;
/// How far above a player's feet their name floats, in metres.
const NAME_LIFT_M: f64 = 2.15;
/// The height of a player's name close by, in logical pixels.
const NAME_TEXT_PX: f32 = 15.0;
/// The height of a player's name at the edge of its reach, in logical pixels.
const NAME_TEXT_FAR_PX: f32 = 10.0;
/// The colour of a player's name: pale green, unlike any place name.
pub(super) const NAME_COLOR: [f32; 4] = [0.75, 1.0, 0.8, 1.0];

/// Writes each player's name over their head: those within 80 m, the
/// text smaller with distance. `players` gives each name and where that
/// player's feet are, in Earth-centred metres.
pub fn place_names<'a>(
    players: impl Iterator<Item = (&'a str, DVec3)>,
    view: &View,
    viewport: Viewport,
) -> Vec<PlacedWidget> {
    players
        .filter_map(|(name, feet_m)| {
            let up = feet_m.try_normalize()?;
            let (screen, distance) = project(view, viewport, feet_m + up * NAME_LIFT_M)?;
            if distance > NAME_REACH_M || name.is_empty() {
                return None;
            }
            let near = (1.0 - distance / NAME_REACH_M) as f32;
            // In whole pixels: a renderer keeps a set of letters for each size it is asked for.
            let size_px = (NAME_TEXT_FAR_PX + (NAME_TEXT_PX - NAME_TEXT_FAR_PX) * near).round();
            let width = name.chars().count() as f32 * size_px * LETTER_WIDTH;
            Some(PlacedWidget {
                anchor: Anchor::TopLeft,
                offset_px: [screen[0] - width / 2.0, screen[1] - size_px],
                widget: Widget::Text {
                    text: name.to_owned(),
                    size_px,
                    color: NAME_COLOR,
                },
            })
        })
        .collect()
}

/// The distance from which a name of a rank is shown, in metres.
pub fn visible_distance_m(rank: u8) -> f64 {
    RANK_ZERO_DISTANCE_M / DISTANCE_STEP_PER_RANK.powi(i32::from(rank))
}

fn color(kind: LabelKind) -> [f32; 4] {
    match kind {
        LabelKind::City | LabelKind::Neighbourhood => [1.0, 1.0, 1.0, 1.0],
        LabelKind::Landmark => [1.0, 0.92, 0.6, 1.0],
        LabelKind::Road => [0.9, 0.9, 0.9, 1.0],
        LabelKind::Water => [0.65, 0.85, 1.0, 1.0],
        LabelKind::Peak => [0.85, 1.0, 0.8, 1.0],
    }
}

/// Where a point in the world falls on the screen, in logical pixels from
/// the top-left corner, with its distance in metres. `None` when it is
/// behind the camera or off the screen.
pub fn project(view: &View, viewport: Viewport, point: DVec3) -> Option<([f32; 2], f64)> {
    let forward = view.forward.try_normalize()?;
    let right = forward.cross(view.up).try_normalize()?;
    let up = right.cross(forward);
    let to_point = point - view.position;
    let depth = to_point.dot(forward);
    if depth <= 0.0 {
        return None;
    }
    let half_height = (view.fov_y_rad / 2.0).tan();
    let half_width = half_height * view.aspect_ratio;
    let x = to_point.dot(right) / (depth * half_width);
    let y = to_point.dot(up) / (depth * half_height);
    if x.abs() > 1.0 || y.abs() > 1.0 {
        return None;
    }
    let scale = f64::from(viewport.scale_factor.max(0.1));
    let width = f64::from(viewport.width_px) / scale;
    let height = f64::from(viewport.height_px) / scale;
    Some((
        [
            ((x + 1.0) / 2.0 * width) as f32,
            ((1.0 - y) / 2.0 * height) as f32,
        ],
        to_point.length(),
    ))
}

/// Shows the names of shops over their doors, the nearest first: those
/// within 45 m, at most twelve of them, and none over a nearer one. Right before a shop its name
/// is read on its awning.
pub fn place_signs<'a>(
    signs: impl Iterator<Item = &'a ShopSign>,
    view: &View,
    viewport: Viewport,
) -> Vec<PlacedWidget> {
    let mut near: Vec<(&ShopSign, [f32; 2], f64)> = signs
        .filter_map(|sign| {
            let (screen, distance) = project(view, viewport, sign.at.to_ecef())?;
            (PAINT_READS_M..=SIGN_REACH_M)
                .contains(&distance)
                .then_some((sign, screen, distance))
        })
        .collect();
    near.sort_by(|a, b| a.2.total_cmp(&b.2).then_with(|| a.0.name.cmp(&b.0.name)));
    let mut taken: Vec<[f32; 4]> = Vec::new();
    let mut widgets = Vec::new();
    for (sign, screen, _) in near {
        if widgets.len() >= MAX_SIGNS {
            break;
        }
        let width = sign.name.chars().count() as f32 * SIGN_TEXT_PX * LETTER_WIDTH;
        let (left, top) = (screen[0] - width / 2.0, screen[1] - SIGN_TEXT_PX / 2.0);
        let rect = [
            left - PADDING_PX,
            top - PADDING_PX,
            left + width + PADDING_PX,
            top + SIGN_TEXT_PX + PADDING_PX,
        ];
        // A nearer shop's name is not written over.
        if taken
            .iter()
            .any(|t| rect[0] < t[2] && t[0] < rect[2] && rect[1] < t[3] && t[1] < rect[3])
        {
            continue;
        }
        taken.push(rect);
        widgets.push(PlacedWidget {
            anchor: Anchor::TopLeft,
            offset_px: [left, top],
            widget: Widget::Text {
                text: sign.name.clone(),
                size_px: SIGN_TEXT_PX,
                color: SIGN_COLOR,
            },
        });
    }
    widgets
}

/// Adds names that go before those already placed: whatever they would be
/// written over is left out.
pub(super) fn put_before(placed: &mut Vec<PlacedWidget>, first: Vec<PlacedWidget>) {
    let taken: Vec<[f32; 4]> = first.iter().filter_map(covers).collect();
    placed.retain(|name| {
        covers(name).is_none_or(|[left, top, right, bottom]| {
            !taken.iter().any(|t| {
                left - PADDING_PX < t[2]
                    && t[0] < right + PADDING_PX
                    && top - PADDING_PX < t[3]
                    && t[1] < bottom + PADDING_PX
            })
        })
    });
    placed.extend(first);
}

/// From how far away names of places are shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LabelReach {
    /// The share of their full distance: 1 is normal and a map uses more.
    pub share: f64,
    /// No name is shown from farther than this, however important, in metres.
    pub most_m: f64,
}

impl LabelReach {
    /// On a map drawn from so many times as far.
    pub fn on_map(share: f64) -> Self {
        let most_m = f64::INFINITY;
        Self { share, most_m }
    }

    /// Whether it is that of an eye among the houses.
    pub(super) fn is_in_streets(&self) -> bool {
        self.most_m.is_finite()
    }

    /// For an eye so many metres above the ground. In a street, where walls fill the view,
    /// only names of what is close by are shown, and not those of the districts and cities
    /// behind the walls.
    pub fn from_height(above_ground_m: f64) -> Self {
        let most_m = if above_ground_m < FULL_REACH_HEIGHT_M {
            (above_ground_m * FARTHER_PER_M).max(IN_STREETS_M)
        } else {
            f64::INFINITY
        };
        let share = (above_ground_m / FULL_REACH_HEIGHT_M).clamp(GROUND_REACH, 1.0);
        Self { share, most_m }
    }
}

/// Where the name of a place floats.
pub(super) fn floats_at(label: &Label) -> Geodetic {
    Geodetic::from_degrees(
        label.point.latitude_deg,
        label.point.longitude_deg,
        f64::from(label.height_m) + LIFT_M,
    )
}

/// Picks the names to show for a view and places them as text widgets.
///
/// Names are taken most important first and nearest first among equals; a
/// name that would overlap one already placed is left out. `reach` says how far away names are
/// shown. None is over what is `covered`, as left, top, right and bottom edges in logical
/// pixels. `is_seen` is asked last, and only of names that there is room for: whether a wall
/// stands before one takes far longer to find out than all the rest.
pub fn place_labels<'a>(
    labels: impl Iterator<Item = &'a Label>,
    is_seen: &dyn Fn(&Label) -> bool,
    view: &View,
    viewport: Viewport,
    (reach, covered): (LabelReach, Vec<[f32; 4]>),
) -> Vec<PlacedWidget> {
    let mut candidates: Vec<(&Label, [f32; 2], f64)> = labels
        .filter_map(|label| {
            let point = floats_at(label).to_ecef();
            let (screen, distance) = project(view, viewport, point)?;
            (distance <= (visible_distance_m(label.rank) * reach.share).min(reach.most_m))
                .then_some((label, screen, distance))
        })
        .collect();
    candidates.sort_by(|a, b| {
        a.0.rank
            .cmp(&b.0.rank)
            .then(a.2.total_cmp(&b.2))
            .then_with(|| a.0.text.cmp(&b.0.text))
    });
    let names = candidates.iter().map(|(label, screen_px, _)| Named {
        text: &label.text,
        screen_px: *screen_px,
        size_px: (LARGEST_TEXT_PX - TEXT_STEP_PX * f32::from(label.rank)).max(SMALLEST_TEXT_PX),
        color: color(label.kind),
    });
    fit_names(names, covered, viewport, &|index| {
        (candidates.get(index)).is_some_and(|(label, _, _)| is_seen(label))
    })
}

/// A name to be written on the screen.
pub(super) struct Named<'a> {
    pub text: &'a str,
    /// The middle of it, in logical pixels from the top left.
    pub screen_px: [f32; 2],
    pub size_px: f32,
    pub color: [f32; 4],
}

/// Writes names, the first ones first. One that would overlap another already there is
/// left out, and so is one over what is `taken` before, as the left, top, right and bottom
/// edges in logical pixels, and what comes once there are enough. One that would run off a side
/// of the `viewport` is moved in until all of it can be read. `is_seen` is asked of each there
/// is room for, by its number.
pub(super) fn fit_names<'a>(
    names: impl Iterator<Item = Named<'a>>,
    mut taken: Vec<[f32; 4]>,
    viewport: Viewport,
    is_seen: &dyn Fn(usize) -> bool,
) -> Vec<PlacedWidget> {
    let wide_px = viewport.width_px as f32 / viewport.scale_factor.max(0.1);
    let mut widgets = Vec::new();
    for (index, name) in names.enumerate() {
        if widgets.len() >= MAX_LABELS {
            break;
        }
        let width = name.text.chars().count() as f32 * name.size_px * LETTER_WIDTH;
        let most_left = (wide_px - width - PADDING_PX).max(PADDING_PX);
        let left = (name.screen_px[0] - width / 2.0).clamp(PADDING_PX, most_left);
        let top = name.screen_px[1] - name.size_px / 2.0;
        let rect = [
            left - PADDING_PX,
            top - PADDING_PX,
            left + width + PADDING_PX,
            top + name.size_px + PADDING_PX,
        ];
        let overlaps = taken
            .iter()
            .any(|t| rect[0] < t[2] && t[0] < rect[2] && rect[1] < t[3] && t[1] < rect[3]);
        if overlaps || !is_seen(index) {
            continue;
        }
        taken.push(rect);
        widgets.push(PlacedWidget {
            anchor: Anchor::TopLeft,
            offset_px: [left, top],
            widget: Widget::Text {
                text: name.text.to_owned(),
                size_px: name.size_px,
                color: name.color,
            },
        });
    }
    widgets
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::GeoPoint;

    fn view_down_at(latitude_deg: f64, longitude_deg: f64, height_m: f64) -> View {
        let eye = Geodetic::from_degrees(latitude_deg, longitude_deg, height_m).to_ecef();
        let ground = Geodetic::from_degrees(latitude_deg, longitude_deg, 0.0).to_ecef();
        View {
            position: eye,
            forward: (ground - eye).normalize_or(DVec3::X),
            up: DVec3::Z,
            fov_y_rad: 1.0,
            aspect_ratio: 1.5,
            viewport_height_px: 600.0,
        }
    }

    fn viewport() -> Viewport {
        Viewport {
            width_px: 900,
            height_px: 600,
            scale_factor: 1.0,
        }
    }

    fn label(text: &str, latitude_deg: f64, longitude_deg: f64, rank: u8) -> Label {
        Label {
            point: GeoPoint {
                longitude_deg,
                latitude_deg,
            },
            height_m: 0.0,
            text: text.to_owned(),
            kind: LabelKind::Neighbourhood,
            rank,
        }
    }

    #[test]
    fn a_far_city_has_no_name_in_a_street_and_one_from_a_hill() {
        let from = |up_m: f64| {
            let eye = Geodetic::from_degrees(34.0, -118.48, up_m).to_ecef();
            let city = Geodetic::from_degrees(34.04, -118.48, LIFT_M).to_ecef();
            let view = View {
                position: eye,
                forward: (city - eye).normalize_or(DVec3::X),
                up: eye.normalize_or(DVec3::Z),
                fov_y_rad: 1.0,
                aspect_ratio: 1.5,
                viewport_height_px: 600.0,
            };
            let names = [
                label("Far", 34.04, -118.48, 0),
                label("Near", 34.003, -118.48, 0),
            ];
            let reach = (LabelReach::from_height(up_m), Vec::new());
            place_labels(names.iter(), &|_| true, &view, viewport(), reach).len()
        };
        assert_eq!(from(2.0), 1);
        assert_eq!(from(60.0), 2);
        assert_eq!(LabelReach::from_height(200.0), LabelReach::on_map(1.0));
    }

    #[test]
    fn players_names_are_written_over_those_close_by() {
        let view = view_down_at(34.0, -118.48, 40.0);
        let feet = |latitude_deg: f64, height_m: f64| {
            Geodetic::new(
                latitude_deg.to_radians(),
                (-118.48f64).to_radians(),
                height_m,
            )
            .to_ecef()
        };
        let players = [
            ("Ada", feet(34.0, 0.0)),
            ("", feet(34.0, 0.0)),
            ("Far", feet(34.0, -200.0)),
            ("Behind", feet(34.0, 90.0)),
        ];
        let widgets = place_names(
            players.iter().map(|(name, at)| (*name, *at)),
            &view,
            viewport(),
        );
        assert_eq!(widgets.len(), 1, "{widgets:?}");
        let Widget::Text { text, size_px, .. } = &widgets[0].widget else {
            panic!("not text");
        };
        assert_eq!(text, "Ada");
        assert!(*size_px > NAME_TEXT_FAR_PX && *size_px < NAME_TEXT_PX);
        assert_eq!(size_px.fract(), 0.0, "a size of its own for every distance");
        let width = 3.0 * size_px * LETTER_WIDTH;
        assert!((widgets[0].offset_px[0] + width / 2.0 - 450.0).abs() < 12.0);
    }

    #[test]
    fn a_name_at_a_side_of_the_screen_is_moved_in() {
        let wide_px = viewport().width_px as f32 / viewport().scale_factor;
        let named = |x| Named {
            text: "Sea of Cortez",
            screen_px: [x, 100.0],
            size_px: 14.0,
            color: [1.0; 4],
        };
        let width = 13.0 * 14.0 * LETTER_WIDTH;
        for (x, left) in [
            (2.0, PADDING_PX),
            (wide_px / 2.0, (wide_px - width) / 2.0),
            (wide_px - 2.0, wide_px - width - PADDING_PX),
        ] {
            let widgets = fit_names([named(x)].into_iter(), Vec::new(), viewport(), &|_| true);
            assert!((widgets[0].offset_px[0] - left).abs() < 0.01, "{widgets:?}");
        }
    }

    #[test]
    fn a_districts_name_gives_way_to_a_shops_sign() {
        let text = |text: &str, left: f32, top: f32| PlacedWidget {
            anchor: Anchor::TopLeft,
            offset_px: [left, top],
            widget: Widget::Text {
                text: text.to_owned(),
                size_px: 20.0,
                color: SIGN_COLOR,
            },
        };
        let mut placed = vec![
            text("Under the sign", 110.0, 105.0),
            text("Well away", 100.0, 200.0),
        ];
        put_before(&mut placed, vec![text("Books", 120.0, 100.0)]);
        let left: Vec<f32> = placed.iter().map(|name| name.offset_px[1]).collect();
        assert_eq!(left, [200.0, 100.0], "{placed:?}");
    }

    #[test]
    fn a_name_under_the_camera_is_drawn_in_the_middle_of_the_screen() {
        let labels = [label("Ocean Park", 34.0, -118.48, 2)];
        let widgets = place_labels(
            labels.iter(),
            &|_| true,
            &view_down_at(34.0, -118.48, 2_000.0),
            viewport(),
            (LabelReach::on_map(1.0), Vec::new()),
        );
        assert_eq!(widgets.len(), 1);
        let Widget::Text { size_px, text, .. } = &widgets[0].widget else {
            panic!("not text");
        };
        let width = text.len() as f32 * size_px * LETTER_WIDTH;
        assert!((widgets[0].offset_px[0] + width / 2.0 - 450.0).abs() < 12.0);
        assert!((widgets[0].offset_px[1] - 300.0).abs() < 20.0);
    }

    #[test]
    fn names_behind_the_camera_off_screen_or_too_far_for_their_rank_are_left_out() {
        let view = view_down_at(34.0, -118.48, 20_000.0);
        let labels = [
            label("Elsewhere", -34.0, 61.52, 0),
            label("Far East", 34.0, -117.0, 0),
            label("Side Street", 34.0, -118.48, 6),
            label("Santa Monica", 34.0, -118.48, 1),
        ];
        let widgets = place_labels(
            labels.iter(),
            &|_| true,
            &view,
            viewport(),
            (LabelReach::on_map(1.0), Vec::new()),
        );
        assert_eq!(widgets.len(), 1);
        assert!(matches!(&widgets[0].widget, Widget::Text { text, .. } if text == "Santa Monica"));
        // A map view reaches further, so the minor name appears, but it
        // overlaps the important one and is still left out.
        assert_eq!(
            place_labels(
                labels.iter(),
                &|_| true,
                &view,
                viewport(),
                (LabelReach::on_map(100.0), Vec::new())
            )
            .len(),
            1
        );
    }

    #[test]
    fn overlapping_names_keep_the_most_important_and_the_count_is_capped() {
        let view = view_down_at(34.0, -118.48, 3_000.0);
        let near = [
            label("Minor", 34.0, -118.48, 3),
            label("Major", 34.0, -118.48001, 1),
        ];
        let widgets = place_labels(
            near.iter(),
            &|_| true,
            &view,
            viewport(),
            (LabelReach::on_map(1.0), Vec::new()),
        );
        assert_eq!(widgets.len(), 1);
        assert!(matches!(&widgets[0].widget, Widget::Text { text, .. } if text == "Major"));
        // What is behind a wall takes no room, and what has none is not looked for.
        let asked = std::cell::RefCell::new(Vec::new());
        let minor_only = |label: &Label| {
            asked.borrow_mut().push(label.text.clone());
            label.text == "Minor"
        };
        let reach = || (LabelReach::on_map(1.0), Vec::new());
        let widgets = place_labels(near.iter(), &minor_only, &view, viewport(), reach());
        assert!(matches!(&widgets[0].widget, Widget::Text { text, .. } if text == "Minor"));
        let all = |label: &Label| {
            asked.borrow_mut().push(label.text.clone());
            true
        };
        place_labels(near.iter(), &all, &view, viewport(), reach());
        assert_eq!(*asked.borrow(), ["Major", "Minor", "Major"]);

        let many: Vec<Label> = (0..40)
            .flat_map(|row| {
                (0..40).map(move |column| {
                    label(
                        "x",
                        33.99 + f64::from(row) * 0.0005,
                        -118.49 + f64::from(column) * 0.0005,
                        3,
                    )
                })
            })
            .collect();
        assert_eq!(
            place_labels(
                many.iter(),
                &|_| true,
                &view,
                viewport(),
                (LabelReach::on_map(1.0), Vec::new())
            )
            .len(),
            MAX_LABELS
        );
    }
}
