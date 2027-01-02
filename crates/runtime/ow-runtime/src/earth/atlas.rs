//! The names and borders of the whole world, seen from high up, and the outline of
//! what is built in full.

use crate::ClientPorts;
use crate::earth::city_lights::CityLights;
use crate::earth::labels::{Named, fit_names, project};
use crate::earth::tiles::TileInbox;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform};
use ow_port_geodata::{GeodataError, TileAddress, TileRequestId};
use ow_port_platform::Viewport;
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_port_telemetry::Severity;
use ow_port_ui::PlacedWidget;
use ow_viewer::{Atlas, AtlasArea, AtlasPlace, BorderKind, PlaceKind, names_reach_m};
use ow_world::View;
use std::collections::BTreeMap;

/// The layer the atlas is served as.
pub(crate) const ATLAS_LAYER: &str = "atlas";
/// The atlas is wanted soon, but what the view shows is wanted sooner.
const PRIORITY: f32 = 0.0;
/// Borders are drawn from this far over the ground on, in metres. Nearer they would be a
/// few pieces of a line that is not as fine as the ground.
const BORDERS_FROM_M: f64 = 25_000.0;
/// The outline of what is built is drawn from this far on, in metres.
const OUTLINE_FROM_M: f64 = 4_000.0;
/// How wide lines are, for each metre the eye is over the ground.
const COUNTRY_WIDE: f64 = 0.0024;
const STATE_WIDE: f64 = 0.0015;
const OUTLINE_WIDE: f64 = 0.0030;
/// Lines are drawn anew when the eye is so many times as far from the ground as they were
/// drawn for, or nearer by as much.
const DRAWN_ANEW_AT: f64 = 1.35;
/// How long the pieces of a line are, for each metre the eye is over the ground: they follow
/// its hills. In degrees, and the shortest and longest.
const PIECE_DEG_PER_M: f64 = 1.0e-6;
const PIECE_DEG: (f64, f64) = (0.05, 1.0);
/// How far lines are lifted off the ground, for each metre the eye is over it.
const LIFT: f64 = 0.0015;
/// How much nearer than they are lines are taken to be where they meet the ground, as a
/// share of their distance.
const DEPTH_BIAS_FRACTION: f32 = 0.012;
/// Lines are drawn in parts of so many degrees each way.
const PART_DEG: f64 = 30.0;
/// How many parts are drawn anew in one frame at most.
const PARTS_A_FRAME: usize = 2;
/// The lines, as linear colour. A border that is not agreed on is broken.
const COUNTRY_COLOR: [f32; 4] = [0.95, 0.82, 0.42, 1.0];
const STATE_COLOR: [f32; 4] = [0.55, 0.55, 0.52, 1.0];
const OUTLINE_COLOR: [f32; 4] = [0.15, 0.85, 1.0, 1.0];
/// The colours of names.
const LAND_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
const CITY_COLOR: [f32; 4] = [1.0, 0.95, 0.8, 1.0];
const STATE_NAME_COLOR: [f32; 4] = [0.82, 0.82, 0.8, 1.0];
const SEA_COLOR: [f32; 4] = [0.6, 0.82, 1.0, 1.0];
const HILL_COLOR: [f32; 4] = [0.8, 0.95, 0.72, 1.0];
/// How high over the edge of the globe a place has to stand to be seen, as the sine of the
/// angle the eye sees it at. A name at the very edge says little.
const LEAST_SLANT: f64 = 0.12;
/// How soon the name of a part of the world that is built in full comes, as the zoom of a web
/// map: after the great countries and before nearly all towns.
const AREA_ZOOM: f64 = 2.5;
/// How much greater a country counts than a city that a web map shows from the same zoom on,
/// in zooms.
const COUNTRY_FIRST_ZOOM: f64 = 1.0;
/// How near the middle of the view the nearest town is looked for, in metres.
const NEAR_TOWN_M: f64 = 60_000.0;

/// A line of the map: a border, or the outline of what is built.
#[derive(Debug, Clone)]
struct Line {
    kind: LineKind,
    /// From how far off it is shown, in metres.
    reach_m: f64,
    /// Its points in degrees east and north.
    points_deg: Vec<(f64, f64)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineKind {
    Border(BorderKind),
    Outline,
}

/// The lines of one part of the globe.
#[derive(Debug, Default)]
struct Part {
    lines: Vec<Line>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    /// How far over the ground the eye was that it was last drawn for, in metres.
    drawn_for_m: Option<f64>,
}

/// A name of the atlas and where it goes.
struct Name {
    at: DVec3,
    up: DVec3,
    /// Its place in the atlas.
    index: usize,
}

struct Loaded {
    atlas: Atlas,
    names: Vec<Name>,
    parts: BTreeMap<(i32, i32), Part>,
    material: Option<MaterialHandle>,
    lights: CityLights,
}

/// Shows the names and borders of the world, once they have come.
#[derive(Default)]
pub struct AtlasLayer {
    state: String,
    asked: Option<TileRequestId>,
    is_answered: bool,
    loaded: Option<Loaded>,
}

/// Where on the globe a part is.
fn part_of((east, north): (f64, f64)) -> (i32, i32) {
    (
        (east / PART_DEG).floor() as i32,
        (north / PART_DEG).floor() as i32,
    )
}

fn middle_of((column, row): (i32, i32)) -> Geodetic {
    let middle = |at: i32| (f64::from(at) + 0.5) * PART_DEG;
    Geodetic::from_degrees(middle(row).clamp(-90.0, 90.0), middle(column), 0.0)
}

/// Cuts a line where it goes from one part of the globe to another. The piece that crosses
/// goes with the part it comes from.
fn cut(line: &Line, parts: &mut BTreeMap<(i32, i32), Part>) {
    let mut run: Vec<(f64, f64)> = Vec::new();
    let mut put = |run: &mut Vec<(f64, f64)>| {
        if let (Some(first), true) = (run.first(), run.len() > 1) {
            parts.entry(part_of(*first)).or_default().lines.push(Line {
                points_deg: run.clone(),
                ..*line
            });
        }
        run.clear();
    };
    for point in &line.points_deg {
        run.push(*point);
        if run
            .first()
            .is_some_and(|first| part_of(*first) != part_of(*point))
        {
            put(&mut run);
            run.push(*point);
        }
    }
    put(&mut run);
}

/// The points of a line close enough together to follow the ground.
fn fine(points_deg: &[(f64, f64)], piece_deg: f64) -> Vec<(f64, f64)> {
    let mut path = Vec::with_capacity(points_deg.len());
    for pair in points_deg.windows(2) {
        let [a, b] = pair else { continue };
        let long = (b.0 - a.0).hypot(b.1 - a.1);
        let pieces = (long / piece_deg).ceil().max(1.0) as usize;
        path.extend((0..pieces).map(|piece| {
            let along = piece as f64 / pieces as f64;
            (a.0 + (b.0 - a.0) * along, a.1 + (b.1 - a.1) * along)
        }));
    }
    path.extend(points_deg.last());
    path
}

impl Part {
    /// Takes away what is drawn.
    fn erase(&mut self, render: &mut dyn RenderPort) {
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }

    /// The lines as flat ribbons round `middle`, for an eye so far over the ground.
    fn mesh(
        &self,
        middle: Geodetic,
        above_m: f64,
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) -> Option<MeshData> {
        let origin = middle.to_ecef();
        let piece_deg = (above_m * PIECE_DEG_PER_M).clamp(PIECE_DEG.0, PIECE_DEG.1);
        let mut mesh = MeshData::default();
        for line in &self.lines {
            let from_m = match line.kind {
                LineKind::Outline => OUTLINE_FROM_M,
                LineKind::Border(_) => BORDERS_FROM_M,
            };
            if above_m < from_m || above_m > line.reach_m {
                continue;
            }
            let (wide, color, is_broken) = match line.kind {
                LineKind::Outline => (OUTLINE_WIDE, OUTLINE_COLOR, false),
                LineKind::Border(BorderKind::Countries) => (COUNTRY_WIDE, COUNTRY_COLOR, false),
                LineKind::Border(BorderKind::Disputed) => (COUNTRY_WIDE, COUNTRY_COLOR, true),
                LineKind::Border(BorderKind::States) => (STATE_WIDE, STATE_COLOR, false),
            };
            let half_m = wide * above_m * 0.5;
            let path: Vec<DVec3> = fine(&line.points_deg, piece_deg)
                .into_iter()
                .map(|(east, north)| {
                    let mut at = Geodetic::from_degrees(north, east, 0.0);
                    let ground = ground_m(at.latitude_rad, at.longitude_rad).unwrap_or(0.0);
                    at.height_m = ground.max(0.0) + above_m * LIFT;
                    at.to_ecef() - origin
                })
                .collect();
            let first = mesh.positions.len() as u32;
            let mut rows = 0;
            for (index, at) in path.iter().enumerate() {
                let before = path.get(index.saturating_sub(1)).unwrap_or(at);
                let after = path.get(index + 1).unwrap_or(at);
                let up = (*at + origin).try_normalize().unwrap_or(DVec3::Z);
                let along = (*after - *before).try_normalize().unwrap_or(DVec3::X);
                let side = along.cross(up).try_normalize().unwrap_or(DVec3::Y) * half_m;
                for corner in [*at - side, *at + side] {
                    mesh.positions.push(corner.as_vec3().to_array());
                    mesh.normals.push(up.as_vec3().to_array());
                    mesh.colors.push(color);
                }
                rows += 1;
            }
            for row in 1..rows {
                if is_broken && row % 2 == 0 {
                    continue;
                }
                let at = first + (row - 1) * 2;
                mesh.indices
                    .extend([at, at + 1, at + 2, at + 2, at + 1, at + 3]);
            }
        }
        (!mesh.indices.is_empty()).then_some(mesh)
    }
}

impl Loaded {
    fn new(atlas: Atlas) -> Self {
        let mut parts = BTreeMap::new();
        for border in &atlas.borders {
            cut(
                &Line {
                    kind: LineKind::Border(border.kind),
                    reach_m: names_reach_m(border.zoom),
                    points_deg: border.points_deg.clone(),
                },
                &mut parts,
            );
        }
        for area in &atlas.areas {
            let [west, south, east, north] = area.edges_deg;
            cut(
                &Line {
                    kind: LineKind::Outline,
                    reach_m: f64::INFINITY,
                    points_deg: vec![
                        (west, south),
                        (east, south),
                        (east, north),
                        (west, north),
                        (west, south),
                    ],
                },
                &mut parts,
            );
        }
        let names = atlas.places.iter().enumerate();
        let names = names
            .filter(|(_, place)| !place.kind.is_local())
            .map(|(index, place)| Name {
                at: place.at().to_ecef(),
                up: LocalFrame::at(place.at()).up,
                index,
            })
            .collect();
        Self {
            lights: CityLights::new(&atlas.places),
            atlas,
            names,
            parts,
            material: None,
        }
    }
}

fn looks_of(place: &AtlasPlace) -> (f32, [f32; 4]) {
    match place.kind {
        PlaceKind::Country => (19.0, LAND_COLOR),
        PlaceKind::Capital => (16.0, CITY_COLOR),
        PlaceKind::State => (14.0, STATE_NAME_COLOR),
        PlaceKind::Sea => (15.0, SEA_COLOR),
        PlaceKind::Land => (13.0, HILL_COLOR),
        _ => (14.0, CITY_COLOR),
    }
}

impl AtlasLayer {
    /// A layer that reads the atlas of a world state.
    pub fn new(state: &str) -> Self {
        Self {
            state: state.to_owned(),
            ..Self::default()
        }
    }

    /// The atlas, once it has come.
    pub fn atlas(&self) -> Option<&Atlas> {
        self.loaded.as_ref().map(|loaded| &loaded.atlas)
    }

    /// Whether it has come, or is known not to be there.
    pub fn is_settled(&self) -> bool {
        self.is_answered
    }

    /// The part of the world that is built in full in which a place lies.
    pub fn area_at(&self, at: Geodetic) -> Option<&AtlasArea> {
        self.atlas()?.areas.iter().find(|area| area.contains(at))
    }

    fn load(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox) {
        if self.is_answered {
            return;
        }
        let Some(asked) = self.asked else {
            self.asked = Some(ports.geodata.request(
                TileAddress {
                    layer: ATLAS_LAYER.to_owned(),
                    state: self.state.clone(),
                    level: 0,
                    x: 0,
                    y: 0,
                },
                PRIORITY,
            ));
            return;
        };
        let Some(answer) = inbox.take_tile(asked) else {
            return;
        };
        self.is_answered = true;
        let atlas = match answer.result {
            Ok(bytes) => Atlas::decode(&bytes).map_err(|error| error.to_string()),
            Err(GeodataError::NoSuchTile) => {
                ports.telemetry.log(
                    Severity::Info,
                    "atlas",
                    "this world has no names and borders seen from space",
                );
                return;
            }
            Err(error) => Err(error.to_string()),
        };
        match atlas {
            Ok(atlas) => {
                let words = format!(
                    "{} names and {} borders of the world",
                    atlas.places.len(),
                    atlas.borders.len()
                );
                ports.telemetry.log(Severity::Info, "atlas", &words);
                self.loaded = Some(Loaded::new(atlas));
            }
            Err(problem) => ports.telemetry.log(
                Severity::Warning,
                "atlas",
                &format!("the names of the world cannot be read: {problem}"),
            ),
        }
    }

    /// Reads the atlas and draws its lines for an eye `above_m` metres over the ground.
    /// `is_shown` is whether there are to be any.
    pub fn update(
        &mut self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        eye: DVec3,
        above_m: f64,
        is_shown: bool,
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) {
        self.load(ports, inbox);
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        let render = ports.render.as_mut();
        let mut drawn = 0;
        let is_shown = is_shown && above_m >= OUTLINE_FROM_M;
        let eye_up = eye.try_normalize().unwrap_or(DVec3::Z);
        // Those under the eye come first.
        let mut order: Vec<(f64, (i32, i32))> = loaded
            .parts
            .keys()
            .map(|key| (-middle_of(*key).to_ecef().dot(eye_up), *key))
            .collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, key) in order {
            let Some(part) = loaded.parts.get_mut(&key) else {
                continue;
            };
            if !is_shown {
                part.erase(render);
                part.drawn_for_m = None;
                continue;
            }
            let is_right = part.drawn_for_m.is_some_and(|for_m| {
                (1.0 / DRAWN_ANEW_AT..DRAWN_ANEW_AT).contains(&(above_m / for_m))
            });
            if is_right || drawn >= PARTS_A_FRAME {
                continue;
            }
            drawn += 1;
            part.erase(render);
            part.drawn_for_m = Some(above_m);
            let middle = middle_of(key);
            let Some(mesh) = part.mesh(middle, above_m, ground_m) else {
                continue;
            };
            let material = match loaded.material {
                Some(material) => material,
                None => {
                    let Ok(material) = render.create_material(MaterialDesc {
                        unlit: true,
                        double_sided: true,
                        depth_bias_fraction: DEPTH_BIAS_FRACTION,
                        ..MaterialDesc::default()
                    }) else {
                        return;
                    };
                    loaded.material = Some(material);
                    material
                }
            };
            let Ok(mesh) = render.create_mesh(mesh) else {
                continue;
            };
            match render.spawn_instance(InstanceDesc {
                mesh,
                material,
                transform: Transform::from_translation(middle.to_ecef()),
                casts_shadows: false,
                visible: true,
            }) {
                Ok(instance) => part.drawn = Some((mesh, instance)),
                Err(_) => {
                    let _ = render.destroy_mesh(mesh);
                }
            }
        }
    }

    /// Lights the cities where it is night, for an eye `above_m` metres over the ground. `sun`
    /// is the direction to the sun, or nothing where no lights are to be seen.
    pub(super) fn light_cities(
        &mut self,
        render: &mut dyn RenderPort,
        sun: Option<DVec3>,
        above_m: f64,
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) {
        if let Some(loaded) = &mut self.loaded {
            loaded.lights.update(render, sun, above_m, ground_m);
        }
    }

    /// The names of the world to show in a view, the most important first, with where
    /// somebody can step in. None is over what is `covered`, as left, top, right and bottom
    /// edges in logical pixels.
    pub fn names(
        &self,
        view: &View,
        viewport: Viewport,
        covered: Vec<[f32; 4]>,
    ) -> Vec<PlacedWidget> {
        let Some(loaded) = &self.loaded else {
            return Vec::new();
        };
        let eye = view.position;
        let seen = |at: DVec3, up: DVec3| {
            let to_eye = eye - at;
            let away_m = to_eye.length();
            (to_eye.dot(up) > away_m * LEAST_SLANT).then_some(away_m)
        };
        let mut found: Vec<(f64, Named<'_>)> = Vec::new();
        for area in &loaded.atlas.areas {
            let middle = area.middle();
            let at = middle.to_ecef();
            let up = LocalFrame::at(middle).up;
            if let Some(away_m) = seen(at, up)
                && away_m > OUTLINE_FROM_M
                && let Some((screen_px, _)) = project(view, viewport, at)
            {
                found.push((
                    AREA_ZOOM,
                    Named {
                        text: &area.name,
                        screen_px,
                        size_px: 16.0,
                        color: OUTLINE_COLOR,
                    },
                ));
            }
        }
        for name in &loaded.names {
            let Some(place) = loaded.atlas.places.get(name.index) else {
                continue;
            };
            let Some(away_m) = seen(name.at, name.up) else {
                continue;
            };
            if !place.is_shown_from(away_m) {
                continue;
            }
            let Some((screen_px, _)) = project(view, viewport, name.at) else {
                continue;
            };
            let (size_px, color) = looks_of(place);
            found.push((
                match place.kind {
                    // The land before the cities in it, which are as great.
                    PlaceKind::Country => f64::from(place.zoom) - COUNTRY_FIRST_ZOOM,
                    _ => f64::from(place.zoom),
                },
                Named {
                    text: &place.name,
                    screen_px,
                    size_px,
                    color,
                },
            ));
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.text.cmp(b.1.text)));
        let names = found.into_iter().map(|(_, named)| named);
        fit_names(names, covered, viewport, &|_| true)
    }

    /// Where a place is, in words: the part of town, or the town that is near.
    pub fn whereabouts(&self, at: Geodetic) -> Option<String> {
        let atlas = self.atlas()?;
        let is_built = self.area_at(at).is_some();
        let away = |place: &AtlasPlace| {
            // Good enough for near places, and quick.
            let north = place.latitude_deg - at.latitude_deg();
            let east = (place.longitude_deg - at.longitude_deg()) * at.latitude_rad.cos();
            north.hypot(east) * 111_000.0
        };
        atlas
            .places
            .iter()
            .filter(|place| match place.kind {
                PlaceKind::Neighbourhood => is_built,
                PlaceKind::City | PlaceKind::Capital => !is_built,
                _ => false,
            })
            .map(|place| (away(place), place))
            .filter(|(away_m, _)| *away_m < NEAR_TOWN_M)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, place)| {
                if is_built || place.within.is_empty() {
                    place.name.clone()
                } else {
                    format!("{}, {}", place.name, place.within)
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::earth::{CameraPose, FlyCamera};
    use ow_viewer::Border;

    const SCREEN: Viewport = Viewport {
        width_px: 1_280,
        height_px: 720,
        scale_factor: 1.0,
    };

    fn place(name: &str, kind: PlaceKind, (north, east): (f64, f64), zoom: f32) -> AtlasPlace {
        AtlasPlace {
            name: name.to_owned(),
            within: "Somewhere".to_owned(),
            kind,
            latitude_deg: north,
            longitude_deg: east,
            zoom,
            people: 0,
        }
    }

    fn atlas() -> Atlas {
        Atlas::new(
            vec![
                place("United States", PlaceKind::Country, (39.5, -97.5), 1.7),
                place("Los Angeles", PlaceKind::City, (34.05, -118.25), 2.0),
                place("Fresno", PlaceKind::City, (36.75, -119.8), 5.5),
                place("India", PlaceKind::Country, (22.7, 79.4), 1.7),
                place(
                    "Ocean Park",
                    PlaceKind::Neighbourhood,
                    (34.0, -118.48),
                    11.0,
                ),
            ],
            vec![Border {
                kind: BorderKind::Countries,
                zoom: 0.0,
                points_deg: vec![(-123.0, 49.0), (-95.0, 49.0)],
            }],
            vec![AtlasArea {
                name: "Santa Monica".to_owned(),
                edges_deg: [-118.6, 33.98, -118.44, 34.13],
            }],
        )
    }

    fn layer() -> AtlasLayer {
        AtlasLayer {
            is_answered: true,
            loaded: Some(Loaded::new(atlas())),
            ..AtlasLayer::new("base")
        }
    }

    fn names(height_m: f64) -> Vec<String> {
        let pose = CameraPose::from_degrees(35.0, -110.0, height_m, 0.0, -89.0);
        layer()
            .names(&FlyCamera::new(pose).view(SCREEN), SCREEN, Vec::new())
            .into_iter()
            .filter_map(|placed| match placed.widget {
                ow_port_ui::Widget::Text { text, .. } => Some(text),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn from_space_the_countries_on_this_side_have_names_and_nearer_the_towns() {
        let far = names(15_000_000.0);
        assert!(far.contains(&"United States".to_owned()), "{far:?}");
        assert!(!far.contains(&"India".to_owned()) && !far.contains(&"Fresno".to_owned()));
        let near = names(1_300_000.0);
        assert!(near.contains(&"Fresno".to_owned()), "{near:?}");
        assert!(
            !near.contains(&"Ocean Park".to_owned()),
            "the tiles name it"
        );
    }

    #[test]
    fn a_border_is_cut_at_the_edges_of_parts_and_follows_the_globe() {
        let loaded = Loaded::new(atlas());
        let crossed: Vec<&(i32, i32)> = loaded.parts.keys().collect();
        assert_eq!(crossed, [&(-5, 1), &(-4, 1)], "and the outline");
        let part = &loaded.parts[&(-5, 1)];
        let mesh = part
            .mesh(middle_of((-5, 1)), 2_000_000.0, &|_, _| Some(500.0))
            .unwrap();
        assert!(mesh.validate().is_ok());
        let origin = middle_of((-5, 1)).to_ecef();
        for position in &mesh.positions {
            let [x, y, z] = position.map(f64::from);
            let at = Geodetic::from_ecef(origin + DVec3::new(x, y, z));
            assert!((3_000.0..5_000.0).contains(&at.height_m), "{}", at.height_m);
            assert!((48.9..49.1).contains(&at.latitude_deg()));
        }
        assert!(part.mesh(origin_of(), 10_000.0, &|_, _| None).is_none());
    }

    fn origin_of() -> Geodetic {
        middle_of((-5, 1))
    }

    #[test]
    fn a_place_is_told_by_the_town_near_it_or_the_part_of_town() {
        let layer = layer();
        let at = |north, east| Geodetic::from_degrees(north, east, 0.0);
        assert_eq!(
            layer.whereabouts(at(34.1, -118.2)).as_deref(),
            Some("Los Angeles, Somewhere")
        );
        assert_eq!(
            layer.whereabouts(at(34.01, -118.49)).as_deref(),
            Some("Ocean Park")
        );
        assert_eq!(layer.whereabouts(at(0.0, -140.0)), None);
        assert!(layer.area_at(at(34.01, -118.49)).is_some());
    }
}
