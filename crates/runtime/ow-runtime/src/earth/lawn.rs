//! Blades of grass round the camera, wherever the picture of the ground is green.
//!
//! The ground near the camera is cut into patches about 9 m across, each drawn as one mesh of
//! tufts that have the colour of the picture under them, so that where they end is hard to
//! see. None stand in a building, on a road and what is paved beside it, on the way to a door
//! or in water. They are drawn only here and are nothing to anybody else.

use crate::ClientPorts;
use crate::earth::built::BuiltLayer;
use crate::earth::drives::DriveLayer;
use crate::earth::terrain::{TerrainLayer, picture_of};
use crate::play::inside_footprint;
use ow_built::{Building, GeoPoint, Road};
use ow_ecology::Growth;
use ow_geo::{GeoRect, Geodetic, LocalFrame, MEAN_RADIUS_M, TileId};
use ow_math::{DVec3, SeededRng, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
    TextureData,
};
use ow_world::QualityTier;
use std::collections::{BTreeMap, BTreeSet};

/// The level of the tiles that are patches: about 9.5 m from south to north.
const PATCH_LEVEL: u8 = 21;
/// The coarsest tile of ground whose picture says where grass grows.
const PICTURE_FROM_LEVEL: u8 = 15;
/// How far from the camera patches are drawn, in metres, at each quality tier, and how many
/// times farther one is kept.
const REACH_M: [f64; 4] = [0.0, 13.0, 21.0, 30.0];
const KEEPS: f64 = 1.2;
/// How high above the ground the camera may be, in metres.
const BELOW_M: f64 = 12.0;
/// How many patches are made in a frame.
const PER_FRAME: usize = 2;
/// How many tufts there are to a square metre, and how many blades to a tuft.
const TUFTS_PER_M2: f64 = 7.0;
const BLADES: usize = 3;
/// The least and the most a blade is long, how wide its foot is, how far from the middle of
/// its tuft it stands, how much it leans out as a share of its length, and how deep its foot
/// is in the ground, in metres.
const LONG_M: (f64, f64) = (0.07, 0.17);
const WIDE_M: f64 = 0.035;
const APART_M: f64 = 0.04;
const LEANS: f64 = 0.45;
const SUNK_M: f64 = 0.015;
/// How far the wind moves a tip at most, in metres.
const SWAY_M: f32 = 0.03;
/// How much of a green picture's red and of its blue the green has to be.
const GREENER: (f32, f32) = (1.03, 1.18);
/// The colours of the foot and of the tip against the ground's, and how much two tufts differ.
const TONES: (f32, f32) = (0.55, 1.6);
const UNEVEN: f64 = 0.25;
/// How far off a road and a wall none stands, in metres.
const CLEAR_M: f64 = 0.12;
/// By how much the grass of the season has to change for the patches to be made anew.
const GRASS_SEEN: f64 = 0.12;

/// What grass does not grow on and nobody sits on.
#[derive(Default)]
pub(crate) struct Covers {
    /// The outlines of buildings and of what is paved, as longitudes and latitudes in degrees.
    outlines: Vec<Vec<(f64, f64)>>,
    /// The middles of roads, each with how far the road reaches to each side, in metres.
    lines: Vec<(GeoPoint, GeoPoint, f64)>,
}

/// Whether a run of points comes near an area, by the box they lie in.
fn touches(area: &GeoRect, points: impl Iterator<Item = GeoPoint> + Clone) -> bool {
    let least = |of: fn(GeoPoint) -> f64| {
        let points = points.clone();
        points.map(of).fold(f64::INFINITY, f64::min).to_radians()
    };
    let most = |of: fn(GeoPoint) -> f64| {
        let points = points.clone();
        points
            .map(of)
            .fold(f64::NEG_INFINITY, f64::max)
            .to_radians()
    };
    least(|at| at.longitude_deg) <= area.east_rad
        && most(|at| at.longitude_deg) >= area.west_rad
        && least(|at| at.latitude_deg) <= area.north_rad
        && most(|at| at.latitude_deg) >= area.south_rad
}

impl Covers {
    pub(crate) fn add(&mut self, area: &GeoRect, buildings: &[Building], roads: &[Road]) {
        for building in buildings {
            if touches(area, building.footprint.iter().copied()) {
                self.outline(&building.footprint);
            }
        }
        for road in roads {
            let reach_m = road.reaches_m() + CLEAR_M;
            let wide = area.expanded(reach_m / MEAN_RADIUS_M / area.south_rad.cos().max(0.1));
            for pair in road.points.windows(2) {
                if let [a, b] = pair
                    && touches(&wide, [a.point, b.point].into_iter())
                {
                    self.lines.push((a.point, b.point, reach_m));
                }
            }
        }
    }

    fn outline(&mut self, corners: &[GeoPoint]) {
        let corners = corners.iter();
        self.outlines.push(
            corners
                .map(|at| (at.longitude_deg, at.latitude_deg))
                .collect(),
        );
    }

    pub(crate) fn hides(&self, at: GeoPoint) -> bool {
        let east = MEAN_RADIUS_M.to_radians() * at.latitude_deg.to_radians().cos();
        let north = MEAN_RADIUS_M.to_radians();
        let from = |place: GeoPoint| {
            (
                (place.longitude_deg - at.longitude_deg) * east,
                (place.latitude_deg - at.latitude_deg) * north,
            )
        };
        self.lines.iter().any(|(a, b, reach_m)| {
            let (a, b) = (from(*a), from(*b));
            let way = (b.0 - a.0, b.1 - a.1);
            let square = (way.0 * way.0 + way.1 * way.1).max(1e-9);
            let share = (-(a.0 * way.0 + a.1 * way.1) / square).clamp(0.0, 1.0);
            (a.0 + way.0 * share).hypot(a.1 + way.1 * share) < *reach_m
        }) || self
            .outlines
            .iter()
            .any(|outline| inside_footprint(outline, (at.longitude_deg, at.latitude_deg)))
    }
}

/// The colour of a picture at a place, `u` from the west and `v` from the south, both 0 to 1,
/// between its pixels: red, green and blue, 0 to 255.
fn color_at(picture: &TextureData, u: f64, v: f64) -> Option<[f32; 3]> {
    let (width, height) = (picture.width as usize, picture.height as usize);
    let place = |share: f64, side: usize| {
        let at = (share * side as f64 - 0.5).clamp(0.0, (side.max(1) - 1) as f64);
        (
            at as usize,
            (at as usize + 1).min(side.max(1) - 1),
            at.fract() as f32,
        )
    };
    let ((x0, x1, x), (y0, y1, y)) = (place(u, width), place(1.0 - v, height));
    let pixels = picture.pixels.as_chunks::<4>().0;
    let mut color = [0.0; 3];
    for (column, row, share) in [
        (x0, y0, (1.0 - x) * (1.0 - y)),
        (x1, y0, x * (1.0 - y)),
        (x0, y1, (1.0 - x) * y),
        (x1, y1, x * y),
    ] {
        let pixel = pixels.get(row * width + column)?;
        for (sum, channel) in color.iter_mut().zip(pixel) {
            *sum += f32::from(*channel) * share;
        }
    }
    Some(color)
}

/// A colour from 0 to 255 as the linear one it stands for, 0 to 1, or nothing where it is not
/// that of grass.
fn grassy([red, green, blue]: [f32; 3]) -> Option<[f32; 3]> {
    let is_green = green >= red * GREENER.0 && green >= blue * GREENER.1;
    let linear = |channel: f32| {
        let share = channel / 255.0;
        if share <= 0.040_45 {
            share / 12.92
        } else {
            ((share + 0.055) / 1.055).powf(2.4)
        }
    };
    is_green.then(|| [red, green, blue].map(linear))
}

/// The tufts of a patch. `ground` gives the height at a place, in metres above the ellipsoid,
/// and the colour of the grass there, or nothing where none grows.
fn tufts_of(
    patch: TileId,
    frame: &LocalFrame,
    ground: &dyn Fn(GeoPoint) -> Option<(f64, [f32; 3])>,
) -> MeshData {
    let mut mesh = MeshData::default();
    let bounds = patch.bounds();
    let (east_m, north_m) = (
        bounds.width_rad() * MEAN_RADIUS_M * bounds.south_rad.cos(),
        bounds.height_rad() * MEAN_RADIUS_M,
    );
    let mut rng = SeededRng::new(u64::from(patch.x) << 32 | u64::from(patch.y));
    for _ in 0..(east_m * north_m * TUFTS_PER_M2) as usize {
        let (u, v) = (rng.next_f64(), rng.next_f64());
        let (turn, tone) = (
            rng.range(0.0, std::f64::consts::TAU),
            rng.range(1.0 - UNEVEN, 1.0 + UNEVEN) as f32,
        );
        let long_m = rng.range(LONG_M.0, LONG_M.1);
        let place = GeoPoint::new(
            (bounds.west_rad + bounds.width_rad() * u).to_degrees(),
            (bounds.south_rad + bounds.height_rad() * v).to_degrees(),
        );
        let Some((height_m, color)) = ground(place) else {
            continue;
        };
        let at = Geodetic::from_degrees(place.latitude_deg, place.longitude_deg, height_m);
        let middle = frame.to_local(at.to_ecef());
        for blade in 0..BLADES {
            let turn = turn + blade as f64 / BLADES as f64 * std::f64::consts::TAU;
            let out = DVec3::new(turn.cos(), 0.0, turn.sin());
            let aside = DVec3::new(-out.z, 0.0, out.x) * (WIDE_M * 0.5);
            let foot = middle + out * APART_M - DVec3::Y * SUNK_M;
            let tip = foot + DVec3::Y * (long_m + SUNK_M) + out * (long_m * LEANS);
            let first = mesh.positions.len() as u32;
            for (corner, share, sways) in [
                (foot - aside, TONES.0, 0.0),
                (foot + aside, TONES.0, 0.0),
                (tip, TONES.1, 1.0),
            ] {
                mesh.positions.push(corner.as_vec3().to_array());
                // Lit as the ground is, so that a lawn is as bright as its picture.
                mesh.normals.push([0.0, 1.0, 0.0]);
                let [red, green, blue] = color.map(|channel| (channel * share * tone).min(1.0));
                mesh.colors.push([red, green, blue, sways]);
            }
            // Seen from both sides.
            mesh.indices
                .extend([0, 1, 2, 0, 2, 1].map(|corner| first + corner));
        }
    }
    mesh
}

/// A patch that is drawn, and how fine what it was made from was.
struct Patch {
    held: Option<(MeshHandle, InstanceHandle)>,
    fineness: (u8, u8),
    triangles: usize,
}

/// What the grass goes by: the ground, what is built on it and the ways to the houses.
pub(crate) type Layers<'a> = (&'a TerrainLayer, &'a BuiltLayer, &'a DriveLayer);

/// The grass round the camera.
pub(crate) struct LawnLayer {
    patches: BTreeMap<TileId, Patch>,
    /// The pictures of the ground near the camera, or nothing for one that cannot be read.
    pictures: BTreeMap<TileId, Option<TextureData>>,
    material: Option<MaterialHandle>,
    reach_m: f64,
    growth: Option<Growth>,
    waiting: usize,
}

impl Default for LawnLayer {
    fn default() -> Self {
        Self {
            patches: BTreeMap::new(),
            pictures: BTreeMap::new(),
            material: None,
            reach_m: REACH_M[QualityTier::High as usize],
            growth: None,
            waiting: 0,
        }
    }
}

impl LawnLayer {
    /// Sets how far the grass reaches for a quality tier.
    pub(crate) fn set_tier(&mut self, tier: QualityTier) {
        self.reach_m = REACH_M[tier as usize];
    }

    /// Whether every patch in reach is drawn.
    pub(crate) fn is_settled(&self) -> bool {
        self.waiting == 0
    }

    /// How many triangles are drawn.
    pub(crate) fn triangles(&self) -> usize {
        self.patches.values().map(|patch| patch.triangles).sum()
    }

    /// Takes all of it away.
    pub(crate) fn clear(&mut self, render: &mut dyn RenderPort) {
        for (_, patch) in std::mem::take(&mut self.patches) {
            release(render, &patch);
        }
        self.pictures.clear();
        self.waiting = 0;
    }

    /// The patches in reach of an eye, nearest first.
    fn wanted(&self, eye: Geodetic, above_m: f64) -> Vec<TileId> {
        if self.reach_m <= 0.0 || above_m.is_nan() || above_m > BELOW_M {
            return Vec::new();
        }
        let wide_rad = self.reach_m * KEEPS / MEAN_RADIUS_M / eye.latitude_rad.cos().max(0.1);
        let here = GeoRect {
            west_rad: eye.longitude_rad,
            south_rad: eye.latitude_rad,
            east_rad: eye.longitude_rad,
            north_rad: eye.latitude_rad,
        }
        .expanded(wide_rad);
        let (x0, y0, x1, y1) = TileId::range_covering(PATCH_LEVEL, &here);
        let mut wanted: Vec<(f64, TileId)> = (y0..=y1)
            .flat_map(|y| (x0..=x1).filter_map(move |x| TileId::new(PATCH_LEVEL, x, y)))
            .filter_map(|patch| {
                let (latitude, longitude) =
                    patch.bounds().clamp(eye.latitude_rad, eye.longitude_rad);
                let east = (longitude - eye.longitude_rad) * eye.latitude_rad.cos();
                let away_m = (latitude - eye.latitude_rad).hypot(east) * MEAN_RADIUS_M;
                let keeps = if self.patches.contains_key(&patch) {
                    KEEPS
                } else {
                    1.0
                };
                (away_m < self.reach_m * keeps).then_some((away_m, patch))
            })
            .collect();
        wanted.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        wanted.into_iter().map(|(_, patch)| patch).collect()
    }

    /// Runs one frame for an eye at `eye`, in Earth-centred metres, on ground that looks as
    /// `growth` has it.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        growth: Growth,
        layers: Layers<'_>,
    ) {
        let (terrain, built, _) = layers;
        let eye = Geodetic::from_ecef(eye);
        let is_faded = |drawn: Growth| (drawn.grass - growth.grass).abs() >= GRASS_SEEN;
        if self.growth.is_none_or(is_faded) {
            self.clear(ports.render.as_mut());
            self.growth = Some(growth);
        }
        let above_m = terrain
            .ground_height_m(eye.latitude_rad, eye.longitude_rad)
            .map_or(f64::NAN, |ground| eye.height_m - ground);
        let wanted = self.wanted(eye, above_m);
        let kept: BTreeSet<TileId> = wanted.iter().copied().collect();
        let gone: Vec<TileId> = self
            .patches
            .keys()
            .filter(|patch| !kept.contains(patch))
            .copied()
            .collect();
        for patch in gone {
            if let Some(patch) = self.patches.remove(&patch) {
                release(ports.render.as_mut(), &patch);
            }
        }
        if wanted.is_empty() {
            self.pictures.clear();
        }
        let mut made = 0;
        self.waiting = 0;
        for id in wanted {
            let middle = id.bounds().center();
            let (latitude, longitude) = (middle.latitude_rad, middle.longitude_rad);
            let fineness = (
                terrain.level_at(latitude, longitude).unwrap_or(0),
                built.level_at(latitude, longitude).unwrap_or(0),
            );
            if fineness.0 < PICTURE_FROM_LEVEL
                || self
                    .patches
                    .get(&id)
                    .is_some_and(|patch| patch.fineness == fineness)
            {
                continue;
            }
            if made == PER_FRAME {
                self.waiting += 1;
                continue;
            }
            made += 1;
            let patch = self.make(ports, id, fineness, layers);
            if let Some(old) = self.patches.insert(id, patch) {
                release(ports.render.as_mut(), &old);
            }
        }
    }

    fn make(
        &mut self,
        ports: &mut ClientPorts,
        id: TileId,
        fineness: (u8, u8),
        (terrain, built, drives): Layers<'_>,
    ) -> Patch {
        let area = id.bounds();
        let growth = self.growth.unwrap_or(Growth::SPRING);
        let mut covers = Covers::default();
        // A house stands in one tile, and may reach over its edge.
        built.built_in(&area.expanded(area.height_rad() * 4.0), &mut |of, roads| {
            covers.add(&area, of, roads);
        });
        for way in drives.ways() {
            if touches(&area, way.corners.into_iter()) {
                covers.outline(&way.corners);
            }
        }
        let mut tiles = Vec::new();
        terrain.ground_in(&area, &mut |tile| {
            if tile.id().level == fineness.0 {
                self.pictures.entry(tile.id()).or_insert_with(|| {
                    let has_one = !tile.imagery().is_empty();
                    has_one
                        .then(|| picture_of(ports.codec.as_ref(), tile, growth).ok())
                        .flatten()
                });
                tiles.push(tile.clone());
            }
        });
        let ground = |at: GeoPoint| {
            let (latitude, longitude) =
                (at.latitude_deg.to_radians(), at.longitude_deg.to_radians());
            let tile = tiles.iter().find(|tile| {
                TileId::containing(tile.id().level, latitude, longitude) == tile.id()
            })?;
            let bounds = tile.id().bounds();
            let (u, v) = (
                (longitude - bounds.west_rad) / bounds.width_rad(),
                (latitude - bounds.south_rad) / bounds.height_rad(),
            );
            let picture = self.pictures.get(&tile.id())?.as_ref()?;
            let color = grassy(color_at(picture, u, v)?)?;
            let is_wet = tile.basin_at(u, v).is_some() || tile.stream_at(u, v).is_some();
            if is_wet || tile.bore_at(u, v).is_some() || covers.hides(at) {
                return None;
            }
            Some((terrain.ground_height_m(latitude, longitude)?, color))
        };
        let middle = area.center();
        let frame = LocalFrame::at(Geodetic::new(
            middle.latitude_rad,
            middle.longitude_rad,
            terrain
                .ground_height_m(middle.latitude_rad, middle.longitude_rad)
                .unwrap_or(0.0),
        ));
        let mesh = tufts_of(id, &frame, &ground);
        let triangles = mesh.triangle_count();
        Patch {
            held: self.spawn(ports.render.as_mut(), mesh, &frame),
            fineness,
            triangles,
        }
    }

    fn spawn(
        &mut self,
        render: &mut dyn RenderPort,
        mesh: MeshData,
        frame: &LocalFrame,
    ) -> Option<(MeshHandle, InstanceHandle)> {
        if mesh.indices.is_empty() {
            return None;
        }
        if self.material.is_none() {
            let blades = MaterialDesc {
                roughness: 1.0,
                sway_m: SWAY_M,
                ..MaterialDesc::default()
            };
            self.material = render.create_material(blades).ok();
        }
        let material = self.material?;
        let mesh = render.create_mesh(mesh).ok()?;
        let instance = render.spawn_instance(InstanceDesc {
            mesh,
            material,
            transform: Transform {
                translation: frame.origin,
                rotation: frame.orientation().as_quat(),
                ..Transform::default()
            },
            casts_shadows: false,
            visible: true,
        });
        if instance.is_err() {
            let _ = render.destroy_mesh(mesh);
        }
        Some((mesh, instance.ok()?))
    }
}

fn release(render: &mut dyn RenderPort, patch: &Patch) {
    if let Some((mesh, instance)) = patch.held {
        let _ = render.despawn_instance(instance);
        let _ = render.destroy_mesh(mesh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::{RoadKind, RoadPoint};
    use ow_port_render::TextureFormat;

    const LAWN: [f32; 3] = [98.0, 118.0, 62.0];

    fn patch() -> TileId {
        TileId::containing(
            PATCH_LEVEL,
            34.04_f64.to_radians(),
            -118.51_f64.to_radians(),
        )
    }

    #[test]
    fn grass_grows_where_the_ground_is_green_and_nothing_covers_it() {
        let id = patch();
        let middle = id.bounds().center();
        let frame = LocalFrame::at(Geodetic::new(
            middle.latitude_rad,
            middle.longitude_rad,
            30.0,
        ));
        let color = grassy(LAWN).unwrap();
        let all = tufts_of(id, &frame, &|_| Some((30.0, color)));
        assert_eq!(all.validate(), Ok(()));
        assert_eq!(all, tufts_of(id, &frame, &|_| Some((30.0, color))));
        assert!((500..4_500).contains(&all.triangle_count()));
        for at in &all.positions {
            assert!((-0.05..0.2).contains(&at[1]), "{at:?}");
        }
        // A road along the patch's middle takes some of it.
        let bounds = id.bounds();
        let point = |longitude: f64| RoadPoint {
            point: GeoPoint::new(longitude.to_degrees(), middle.latitude_rad.to_degrees()),
            height_m: 30.0,
        };
        let road = Road {
            points: vec![point(bounds.west_rad), point(bounds.east_rad)],
            width_m: 4.0,
            kind: RoadKind::Path,
            ..Road::default()
        };
        let mut covers = Covers::default();
        covers.add(&bounds, &[], &[road]);
        let beside = tufts_of(id, &frame, &|at| {
            (!covers.hides(at)).then_some((30.0, color))
        });
        let left = beside.triangle_count() as f64 / all.triangle_count() as f64;
        assert!((0.4..0.7).contains(&left), "{left} is left beside a path");
        for at in &beside.positions {
            assert!(at[2].abs() > 2.0, "{at:?} is on the path");
        }
        assert!(tufts_of(id, &frame, &|_| None).indices.is_empty());
    }

    #[test]
    fn only_green_is_grass() {
        assert!(grassy(LAWN).is_some());
        for other in [
            [166.0, 150.0, 120.0],
            [152.0, 147.0, 138.0],
            [40.0, 60.0, 80.0],
        ] {
            assert!(grassy(other).is_none(), "{other:?}");
        }
    }

    #[test]
    fn a_picture_is_read_between_its_pixels_from_the_south_west() {
        let picture = TextureData {
            width: 2,
            height: 2,
            format: TextureFormat::Rgba8Srgb,
            // Its top row is the north.
            pixels: vec![
                0, 0, 0, 255, 200, 0, 0, 255, 0, 100, 0, 255, 200, 100, 0, 255,
            ],
            repeat: false,
        };
        assert_eq!(color_at(&picture, 0.0, 0.0), Some([0.0, 100.0, 0.0]));
        assert_eq!(color_at(&picture, 1.0, 1.0), Some([200.0, 0.0, 0.0]));
        assert_eq!(color_at(&picture, 0.5, 0.5), Some([100.0, 50.0, 0.0]));
    }
}
