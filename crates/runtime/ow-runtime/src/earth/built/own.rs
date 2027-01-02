//! What of the map's own a look meets, for whoever builds there and may take it away.

use super::{BuiltLayer, DrawnBuilt, away_m, wall_between};
use crate::play::building::{Own, boxes_of, meets, put_of, wall_box, without};
use ow_built::{
    Added, Changed, DockThing, Fitting, GeoPoint, MapThing, STREET_LIGHTS_FROM_LEVEL, Shell,
    TakenKind,
};
use ow_geo::{Geodetic, LocalFrame, MEAN_RADIUS_M, TileId};
use ow_math::DVec3;
use std::sync::Arc;

/// How far beside a look the foot of something may be that it still meets, in metres.
const BESIDE_LOOK_M: f64 = 18.0;

/// A look: where from and one metre of which way, in Earth-centred metres, and how far, in
/// metres.
struct Look {
    eye: DVec3,
    along: DVec3,
    far_m: f64,
    /// Where the eye is, and the way in metres east, up and north of it.
    from: Geodetic,
    way: DVec3,
    /// How many metres one degree is to the east and to the north.
    degree_m: (f64, f64),
}

impl Look {
    fn new(eye: DVec3, along: DVec3, far_m: f64) -> Self {
        let from = Geodetic::from_ecef(eye);
        let way = LocalFrame::at(from).direction_to_local(along);
        let north_m = MEAN_RADIUS_M.to_radians();
        Self {
            eye,
            along,
            far_m,
            from,
            way: DVec3::new(way.x, way.y, -way.z),
            degree_m: (north_m * from.latitude_rad.cos(), north_m),
        }
    }

    /// Whether it goes past a place near enough to meet what stands there. It costs little, as
    /// it is asked of all there is.
    fn passes(&self, at: GeoPoint, base_m: f64) -> bool {
        let to = DVec3::new(
            (at.longitude_deg - self.from.longitude_deg()) * self.degree_m.0,
            base_m - self.from.height_m,
            (at.latitude_deg - self.from.latitude_deg()) * self.degree_m.1,
        );
        let share = to.dot(self.way).clamp(0.0, self.far_m);
        // Something high may be met far over its foot.
        let off = to - self.way * share;
        off.x.hypot(off.z) < BESIDE_LOOK_M
    }

    /// Something that would be put down like `added` and is taken away as `without` says, if
    /// the look meets it.
    fn thing(&self, added: &Added, known_at: GeoPoint) -> Option<Own> {
        let put = put_of(added);
        let foot =
            Geodetic::from_degrees(added.at.latitude_deg, added.at.longitude_deg, added.base_m);
        let boxes = boxes_of(&added.thing);
        let facing_deg = put.facing_deg;
        let look = (self.eye, self.along);
        let far_m = meets(&boxes, (foot, facing_deg), look, self.far_m)?;
        Some(Own {
            without: without(added.thing.kind(), known_at),
            put: Some(put),
            name: added.thing.name(),
            foot,
            facing_deg,
            boxes,
            far_m,
        })
    }
}

impl DrawnBuilt {
    /// What of the map's own in the tile a look meets first.
    fn own_along(&self, look: &Look, sea_m: f64) -> Option<Own> {
        let mut nearest: Option<Own> = None;
        let mut take = |own: Option<Own>| {
            if let Some(own) = own
                && nearest.as_ref().is_none_or(|it| own.far_m < it.far_m)
            {
                nearest = Some(own);
            }
        };
        let had = self.changed.had;
        let is_down = |number: u32| self.lights_down.contains(&number);
        let of_map = |number: u32| !Changed::is_added_thing(number) && !is_down(number);

        for (index, tree) in (0..had.1).zip(self.trees.iter()) {
            let is_felled = || self.felled.iter().any(|(felled, _)| *felled == index);
            if tree.is_gone() || !look.passes(tree.point, tree.base_m.into()) || is_felled() {
                continue;
            }
            let added = Added {
                thing: MapThing::Tree {
                    species: tree.species,
                    height_m: tree.height_m,
                    crown_m: tree.crown_radius_m,
                },
                at: tree.point,
                base_m: tree.base_m.into(),
                facing_rad: 0.0,
            };
            take(look.thing(&added, tree.point));
        }
        for light in self.lights.iter().filter(|light| of_map(light.number)) {
            if look.passes(light.point, light.base_m.into()) {
                let added = Added {
                    thing: MapThing::Light {
                        height_m: light.height_m,
                        charges: light.charges,
                    },
                    at: light.point,
                    base_m: light.base_m.into(),
                    facing_rad: light.heading_rad,
                };
                take(look.thing(&added, light.point));
            }
        }
        let afloat = self.afloat.iter().map(|DockThing { thing, .. }| Fitting {
            base_m: thing.base_m + sea_m as f32,
            ..*thing
        });
        let things = self.fittings.iter().copied().chain(afloat);
        for thing in things.filter(|thing| of_map(thing.number)) {
            let kind = TakenKind::Fitting(thing.kind);
            if look.passes(thing.point, thing.base_m.into()) && kind.can_be_taken() {
                let added = Added {
                    thing: MapThing::Fitting {
                        kind: thing.kind,
                        like: thing.number,
                    },
                    at: thing.point,
                    base_m: thing.base_m.into(),
                    facing_rad: thing.heading_rad,
                };
                take(look.thing(&added, thing.point));
            }
        }
        for fence in &self.lines.barriers {
            let Some(at) = fence.known_at() else {
                continue;
            };
            let Some(first) = fence.points.first() else {
                continue;
            };
            let foot =
                Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, first.height_m.into());
            let frame = LocalFrame::at(foot);
            let points: Vec<DVec3> = (fence.points.iter())
                .map(|it| {
                    let (north, east) = (it.point.latitude_deg, it.point.longitude_deg);
                    let at = Geodetic::from_degrees(north, east, it.height_m.into());
                    frame.to_local(at.to_ecef())
                })
                .collect();
            let next = points.iter().skip(1);
            let boxes: Vec<_> = (points.iter().zip(next))
                .filter_map(|(a, b)| wall_box(*a, *b, fence.height_m.into()))
                .collect();
            let far_m = meets(&boxes, (foot, 0.0), (look.eye, look.along), look.far_m);
            take(far_m.map(|far_m| Own {
                without: without(TakenKind::Fence, at),
                put: None,
                name: fence.kind.name(),
                foot,
                facing_deg: 0.0,
                boxes,
                far_m,
            }));
        }
        let to = Geodetic::from_ecef(look.eye + look.along * look.far_m);
        for (index, building) in (0..had.0).zip(self.buildings.iter()) {
            if !self.stands(index) {
                continue;
            }
            let met = wall_between(std::slice::from_ref(building), look.from, to);
            let Some((far_m, known_at)) = met.zip(building.known_at()) else {
                continue;
            };
            take(
                Shell::of(&self.buildings, &self.places, index).map(|(shell, middle)| {
                    let added = Added {
                        thing: MapThing::Building(Arc::new(shell)),
                        at: middle,
                        base_m: building.base_m.into(),
                        facing_rad: 0.0,
                    };
                    Own {
                        without: without(TakenKind::Building, known_at),
                        put: Some(put_of(&added)),
                        name: added.thing.name(),
                        foot: Geodetic::from_degrees(
                            middle.latitude_deg,
                            middle.longitude_deg,
                            added.base_m,
                        ),
                        facing_deg: 0.0,
                        boxes: boxes_of(&added.thing),
                        far_m,
                    }
                }),
            );
        }
        nearest
    }
}

impl BuiltLayer {
    /// What of the map's own a look from an eye along one metre of the way meets first within
    /// `far_m` metres, with the sea `sea_m` metres above the ellipsoid. What somebody put down is
    /// not the map's.
    pub(crate) fn own_along(
        &self,
        eye: DVec3,
        along: DVec3,
        (far_m, sea_m): (f64, f64),
    ) -> Option<Own> {
        let look = Look::new(eye, along, far_m);
        (self.tiles.held())
            .filter(|(id, _, shown)| {
                *shown && id.level >= STREET_LIGHTS_FROM_LEVEL && away_m(*id, look.from) < far_m
            })
            .filter_map(|(_, drawn, _)| drawn.own_along(&look, sea_m))
            .min_by(|a, b| a.far_m.total_cmp(&b.far_m))
    }

    /// Whether something that was put down is drawn where it is.
    pub(crate) fn has_added(&self, added: &Added) -> bool {
        let at = added.at;
        let (north, east) = (at.latitude_deg.to_radians(), at.longitude_deg.to_radians());
        let id = TileId::containing(STREET_LIGHTS_FROM_LEVEL, north, east);
        let mut held = self.tiles.held();
        held.any(|(of, drawn, shown)| shown && of == id && drawn.changed.by.added.contains(added))
    }
}
