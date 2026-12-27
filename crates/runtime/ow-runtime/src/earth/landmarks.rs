//! Landmarks, drawn.
//!
//! Each is drawn whole from near by, and without its small pieces from
//! further off. Its lamps and windows are lit after dark while there is
//! power, and its trains and carousels run by the clock everyone shares.
//! The rooms people can walk into are lit whenever there is power.

use crate::pieces::pieces_mesh;
use crate::{ClientPorts, LandmarkModel, PlacedLandmark, RoomLight};
use ow_assembly::{Piece, Ride, RideRun};
use ow_math::{DVec3, Quat, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshHandle, RenderError, RenderPort,
};
use ow_port_telemetry::Severity;
use std::sync::Arc;

/// How far away a landmark is drawn from, in metres.
const SHOWN_WITHIN_M: f64 = 12_000.0;
/// How many models that have not been drawn yet are made in one frame.
const MODELS_IN_FRAME: usize = 1;
/// A landmark is drawn whole from nearer than this many times its own
/// reach, and always from nearer than `WHOLE_LEAST_M` metres.
const WHOLE_WITHIN_REACHES: f64 = 14.0;
const WHOLE_LEAST_M: f64 = 350.0;
/// How far past that it goes before it is drawn plainer, as a share, so
/// that it does not flicker between the two.
const WHOLE_SLACK: f64 = 1.1;
/// From further off, pieces smaller than this share of its reach are left
/// out.
const PLAIN_LEAST_SHARE: f32 = 0.05;
/// How far away trains are seen to run, in metres, and carousels, which are
/// indoors.
const RUNS_WITHIN_M: f64 = 3_000.0;
const TURNS_WITHIN_M: f64 = 250.0;
/// The lamps are lit when the sun is lower than this, in radians.
const LAMPS_BELOW_RAD: f64 = 0.05;
/// How rough painted wood, plaster and steel are, 0 to 1.
const ROUGHNESS: f32 = 0.7;

/// Pieces that move or stand together: a mesh of what is never lit, if
/// there is any, and one for each light the rest gives, with the material
/// that gives it.
#[derive(Clone)]
struct Dressed {
    paint: Option<MeshHandle>,
    lamps: Vec<(MeshHandle, MaterialHandle)>,
}

/// The meshes of a model, shared by every landmark made to it.
struct Meshes {
    model: Arc<LandmarkModel>,
    reach_m: f64,
    /// All of it that stands still.
    whole: Dressed,
    /// Everything but the small pieces, for further off.
    plain: MeshHandle,
    /// The cars of each ride.
    cars: Vec<Vec<Dressed>>,
}

/// How a landmark is drawn at the moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Hidden,
    Plain,
    /// Whole, and whether its lamps are lit.
    Whole(bool),
}

/// [`Dressed`] pieces as they stand in the world.
struct Stood {
    paint: Option<InstanceHandle>,
    /// The lamps, dark and lit.
    lamps: Vec<[InstanceHandle; 2]>,
}

impl Stood {
    /// Shows it with its lamps lit or not, or hides it, for `None`.
    fn show(&self, render: &mut dyn RenderPort, lit: Option<bool>) -> Result<(), RenderError> {
        if let Some(paint) = self.paint {
            render.set_instance_visible(paint, lit.is_some())?;
        }
        for [dark, bright] in &self.lamps {
            render.set_instance_visible(*dark, lit == Some(false))?;
            render.set_instance_visible(*bright, lit == Some(true))?;
        }
        Ok(())
    }

    fn all(&self) -> impl Iterator<Item = InstanceHandle> {
        self.paint
            .into_iter()
            .chain(self.lamps.iter().flatten().copied())
    }
}

/// A ride as drawn.
struct Running {
    cars: Vec<Stood>,
    /// How far it had gone when it was last drawn, as `Ride::gone` has it.
    gone: Option<f32>,
    /// Whether its lamps are lit, or `None` while it is hidden.
    lit: Option<bool>,
    run: RideRun,
}

/// One landmark as drawn.
struct Drawn {
    /// Which of the meshes it is made of.
    meshes: usize,
    whole: Stood,
    plain: InstanceHandle,
    rides: Vec<Running>,
    look: Look,
}

/// The landmarks of the world, drawn.
pub struct LandmarkLayer {
    landmarks: Vec<PlacedLandmark>,
    /// Each landmark once it has been made.
    drawn: Vec<Option<Drawn>>,
    meshes: Vec<Meshes>,
    paint: Option<MaterialHandle>,
    failed: bool,
}

/// What a landmark is shown by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moment {
    /// Where the eye is, in Earth-centred metres.
    pub eye: DVec3,
    /// The time everyone shares, in seconds.
    pub seconds: f64,
    /// How high the sun is above the horizon, in radians.
    pub sun_rad: f64,
    /// Whether there is power.
    pub powered: bool,
}

impl LandmarkLayer {
    /// Draws these landmarks.
    pub fn new(landmarks: Vec<PlacedLandmark>) -> Self {
        Self {
            drawn: landmarks.iter().map(|_| None).collect(),
            landmarks,
            meshes: Vec::new(),
            paint: None,
            failed: false,
        }
    }

    /// The landmarks there are.
    pub(crate) fn placed(&self) -> impl Iterator<Item = &PlacedLandmark> {
        self.landmarks.iter()
    }

    /// Where the middle of each train that runs was last drawn, in
    /// Earth-centred metres.
    pub(crate) fn trains(&self) -> impl Iterator<Item = DVec3> {
        self.landmarks
            .iter()
            .zip(&self.drawn)
            .filter_map(|(landmark, drawn)| Some((landmark, drawn.as_ref()?)))
            .flat_map(|(landmark, drawn)| {
                landmark
                    .model
                    .rides
                    .iter()
                    .zip(&drawn.rides)
                    .filter_map(move |(ride, running)| {
                        let Ride::Train(train) = ride else {
                            return None;
                        };
                        let middle = train.cars.len() / 2;
                        let at = train.cars_at(running.gone?).nth(middle)?.at;
                        Some(landmark.place(at, Quat::IDENTITY).translation)
                    })
            })
    }

    /// Whether a place in Earth-centred metres is in a room of a landmark.
    pub(crate) fn indoors(&self, at: DVec3) -> bool {
        self.landmarks
            .iter()
            .filter(|landmark| landmark.foot.to_ecef().distance(at) < SHOWN_WITHIN_M)
            .any(|landmark| landmark.has_indoors(at))
    }

    /// The lights in rooms nearest `eye`, at most `most` of them and none
    /// farther than `within_m` metres, nearest first, with where each is in
    /// Earth-centred metres.
    pub(crate) fn room_lights_near(
        &self,
        eye: DVec3,
        within_m: f64,
        most: usize,
    ) -> Vec<(DVec3, RoomLight)> {
        let mut near: Vec<(f64, DVec3, RoomLight)> = self
            .landmarks
            .iter()
            .filter(|landmark| landmark.foot.to_ecef().distance(eye) < SHOWN_WITHIN_M)
            .flat_map(|landmark| {
                let rooms = landmark.model.rooms.iter();
                rooms.flat_map(|room| &room.lights).map(|light| {
                    let at = landmark.place(light.at, Quat::IDENTITY).translation;
                    (at.distance(eye), at, *light)
                })
            })
            .filter(|(away_m, ..)| *away_m < within_m)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(most);
        near.into_iter().map(|(_, at, light)| (at, light)).collect()
    }

    /// Shows the landmarks as they are at a moment.
    pub fn update(&mut self, ports: &mut ClientPorts, moment: &Moment) {
        if self.failed {
            return;
        }
        // All the models at once would hold up the first frame.
        let most = self.meshes.len() + MODELS_IN_FRAME;
        for index in 0..self.landmarks.len() {
            if let Err(error) = self.show(ports.render.as_mut(), index, most, moment) {
                self.failed = true;
                let name = self.landmarks.get(index).map_or("", |it| it.name.as_str());
                ports.telemetry.log(
                    Severity::Error,
                    "earth_viewer",
                    &format!("{name} not drawn: {error}"),
                );
                return;
            }
        }
    }

    fn show(
        &mut self,
        render: &mut dyn RenderPort,
        index: usize,
        most: usize,
        moment: &Moment,
    ) -> Result<(), RenderError> {
        let Some((landmark, held)) = self.landmarks.get(index).zip(self.drawn.get_mut(index))
        else {
            return Ok(());
        };
        let away = landmark.foot.to_ecef().distance(moment.eye);
        let drawn = match held {
            Some(drawn) => drawn,
            None if away < SHOWN_WITHIN_M => {
                let paint = match self.paint {
                    Some(paint) => paint,
                    None => *self.paint.insert(render.create_material(MaterialDesc {
                        roughness: ROUGHNESS,
                        ..MaterialDesc::default()
                    })?),
                };
                let known = self
                    .meshes
                    .iter()
                    .position(|meshes| Arc::ptr_eq(&meshes.model, &landmark.model));
                let meshes = match known {
                    Some(meshes) => meshes,
                    // Its turn comes in a later frame.
                    None if self.meshes.len() >= most => return Ok(()),
                    None => {
                        self.meshes.push(make_meshes(render, &landmark.model)?);
                        self.meshes.len() - 1
                    }
                };
                held.insert(stand(
                    render,
                    landmark,
                    meshes,
                    &self.meshes[meshes],
                    paint,
                )?)
            }
            None => return Ok(()),
        };
        let Some(meshes) = self.meshes.get(drawn.meshes) else {
            return Ok(());
        };
        let slack = if matches!(drawn.look, Look::Whole(_)) {
            WHOLE_SLACK
        } else {
            1.0
        };
        let whole_m = (meshes.reach_m * WHOLE_WITHIN_REACHES).max(WHOLE_LEAST_M) * slack;
        let look = if away >= SHOWN_WITHIN_M {
            Look::Hidden
        } else if away >= whole_m {
            Look::Plain
        } else {
            Look::Whole(moment.powered && moment.sun_rad < LAMPS_BELOW_RAD)
        };
        if look != drawn.look {
            let lit = match look {
                Look::Whole(lit) => Some(lit),
                Look::Plain | Look::Hidden => None,
            };
            drawn.whole.show(render, lit)?;
            render.set_instance_visible(drawn.plain, look == Look::Plain)?;
            drawn.look = look;
        }
        for (ride, running) in landmark.model.rides.iter().zip(&mut drawn.rides) {
            // Trains are lit as the landmark is. A carousel is indoors, and
            // its lamps are on whenever there is power.
            let (within_m, lit) = match ride {
                Ride::Train(_) => (RUNS_WITHIN_M, look == Look::Whole(true)),
                Ride::Carousel(_) => (TURNS_WITHIN_M, moment.powered),
            };
            let indoors = matches!(ride, Ride::Carousel(_));
            let hidden = look == Look::Hidden || (indoors && away > TURNS_WITHIN_M * slack);
            let lit = (!hidden).then_some(lit);
            if lit != running.lit {
                for car in &running.cars {
                    car.show(render, lit)?;
                }
                running.lit = lit;
            }
            if hidden || (running.gone.is_some() && away > within_m * slack) {
                continue;
            }
            let gone = running.run.step(ride, moment.seconds, moment.powered);
            if running.gone == Some(gone) {
                continue;
            }
            for (index, car) in running.cars.iter().enumerate() {
                let Some(bearing) = ride.car_at(index, gone) else {
                    continue;
                };
                let place = landmark.place(bearing.at, bearing.rotation);
                for part in car.all() {
                    render.set_instance_transform(part, place)?;
                }
            }
            running.gone = Some(gone);
        }
        Ok(())
    }
}

/// The pieces of a model that are drawn from further off: all but the small
/// ones.
fn plain_pieces(pieces: &[Piece], reach_m: f32) -> impl Iterator<Item = &Piece> {
    let least_m = reach_m * PLAIN_LEAST_SHARE;
    pieces
        .iter()
        .filter(move |piece| piece.extent_m() >= least_m)
}

fn make_meshes(
    render: &mut dyn RenderPort,
    model: &Arc<LandmarkModel>,
) -> Result<Meshes, RenderError> {
    let pieces = model.pieces();
    let reach_m = model.reach_m();
    let whole = dress(render, &pieces)?;
    let plain = render.create_mesh(pieces_mesh(plain_pieces(&pieces, reach_m)))?;
    let mut cars = Vec::new();
    for ride in &model.rides {
        // Horses that are alike share their meshes.
        let mut made: Vec<(&[Piece], Dressed)> = Vec::new();
        let mut dressed = Vec::new();
        for car in ride.cars() {
            let known = made.iter().find(|(pieces, _)| *pieces == car);
            let one = match known {
                Some((_, one)) => one.clone(),
                None => {
                    let one = dress(render, car)?;
                    made.push((car, one.clone()));
                    one
                }
            };
            dressed.push(one);
        }
        cars.push(dressed);
    }
    Ok(Meshes {
        model: Arc::clone(model),
        reach_m: f64::from(reach_m),
        whole,
        plain,
        cars,
    })
}

/// Makes the meshes of pieces that keep together.
fn dress(render: &mut dyn RenderPort, pieces: &[Piece]) -> Result<Dressed, RenderError> {
    let mut lights: Vec<[f32; 3]> = Vec::new();
    for light in pieces.iter().filter_map(|piece| piece.light) {
        if !lights.contains(&light) {
            lights.push(light);
        }
    }
    let paint = if pieces.iter().any(|piece| piece.light.is_none()) {
        let mesh = pieces_mesh(pieces.iter().filter(|piece| piece.light.is_none()));
        Some(render.create_mesh(mesh)?)
    } else {
        None
    };
    let mut lamps = Vec::new();
    for light in lights {
        let mesh = pieces_mesh(pieces.iter().filter(|piece| piece.light == Some(light)));
        lamps.push((
            render.create_mesh(mesh)?,
            render.create_material(MaterialDesc {
                roughness: ROUGHNESS,
                emissive: light,
                ..MaterialDesc::default()
            })?,
        ));
    }
    Ok(Dressed { paint, lamps })
}

/// Puts a landmark up, hidden.
fn stand(
    render: &mut dyn RenderPort,
    landmark: &PlacedLandmark,
    index: usize,
    meshes: &Meshes,
    paint: MaterialHandle,
) -> Result<Drawn, RenderError> {
    let here = landmark.place(Vec3::ZERO, Quat::IDENTITY);
    let mut put = |mesh, material, casts_shadows| {
        render.spawn_instance(InstanceDesc {
            visible: false,
            casts_shadows,
            ..InstanceDesc::new(mesh, material, here)
        })
    };
    let mut stood = |pieces: &Dressed| -> Result<Stood, RenderError> {
        let painted = pieces
            .paint
            .map(|mesh| put(mesh, paint, true))
            .transpose()?;
        let mut lamps = Vec::new();
        for (mesh, glow) in &pieces.lamps {
            lamps.push([put(*mesh, paint, false)?, put(*mesh, *glow, false)?]);
        }
        Ok(Stood {
            paint: painted,
            lamps,
        })
    };
    let whole = stood(&meshes.whole)?;
    let mut rides = Vec::new();
    for cars in &meshes.cars {
        let cars: Result<Vec<Stood>, RenderError> = cars.iter().map(&mut stood).collect();
        rides.push(Running {
            cars: cars?,
            gone: None,
            lit: None,
            run: RideRun::default(),
        });
    }
    let plain = put(meshes.plain, paint, true)?;
    Ok(Drawn {
        meshes: index,
        whole,
        plain,
        rides,
        look: Look::Hidden,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::earth::lamps::{Overhead, StreetLamps};
    use ow_assembly::{
        Assembly, Carousel, CarouselShape, Connection, Mount, Part, Track, TrackShape, Train,
    };
    use ow_geo::Geodetic;

    fn model() -> Arc<LandmarkModel> {
        let track = Track::new(&TrackShape {
            through: vec![
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(20.0, 6.0, 0.0),
                Vec3::new(20.0, 2.0, 20.0),
                Vec3::new(0.0, 1.0, 20.0),
            ],
            lift: (0, 1),
            lift_speed_m_s: 2.0,
            drag: 0.02,
            brake_m_s2: 4.0,
            stands_s: 10.0,
            bank_most_rad: 0.8,
        })
        .unwrap();
        let block = |size: f32| Piece::block(Vec3::Y, Vec3::splat(size), [0.5, 0.5, 0.5, 1.0]);
        Arc::new(LandmarkModel {
            assembly: Assembly::new(vec![Part {
                name: "walls".to_owned(),
                on: None,
                at: Vec3::ZERO,
                connection: Connection::Fixed,
                pieces: vec![block(10.0), block(0.1), block(0.2).lit()],
            }])
            .unwrap(),
            rides: vec![Ride::Train(Train {
                track,
                cars: vec![vec![block(1.0)]; 2],
                spacing_m: 2.0,
                seats: Vec::new(),
                door: Vec3::ZERO,
            })],
            rooms: Vec::new(),
            flags: Vec::new(),
        })
    }

    fn placed(model: &Arc<LandmarkModel>, latitude_deg: f64) -> PlacedLandmark {
        PlacedLandmark {
            name: "Test".to_owned(),
            foot: Geodetic::from_degrees(latitude_deg, -118.5, 0.0),
            facing_rad: 0.0,
            model: Arc::clone(model),
            cleared: Vec::new(),
        }
    }

    fn moment(from: &PlacedLandmark, away_m: f32, seconds: f64) -> Moment {
        Moment {
            eye: from.place(Vec3::Y * away_m, Quat::IDENTITY).translation,
            seconds,
            sun_rad: 1.0,
            powered: true,
        }
    }

    #[test]
    fn landmarks_alike_share_their_meshes() {
        let model = model();
        let list = vec![placed(&model, 34.0), placed(&model, 34.001)];
        let near = moment(&list[0], 20.0, 0.0);
        let mut layer = LandmarkLayer::new(list);
        layer.update(&mut ClientPorts::null(), &near);
        assert!(!layer.failed);
        assert_eq!(layer.meshes.len(), 1);
        assert_eq!(layer.drawn.iter().flatten().count(), 2);
    }

    #[test]
    fn it_is_whole_near_by_plain_further_off_and_then_gone() {
        let list = vec![placed(&model(), 34.0)];
        let place = list[0].clone();
        let mut layer = LandmarkLayer::new(list);
        let mut ports = ClientPorts::null();
        let mut look = |away_m: f32, sun_rad: f64, powered: bool| {
            layer.update(
                &mut ports,
                &Moment {
                    sun_rad,
                    powered,
                    ..moment(&place, away_m, 0.0)
                },
            );
            layer.drawn[0].as_ref().map(|drawn| drawn.look)
        };
        assert_eq!(look(20_000.0, 1.0, true), None);
        assert_eq!(look(5_000.0, 1.0, true), Some(Look::Plain));
        assert_eq!(look(50.0, 1.0, true), Some(Look::Whole(false)));
        assert_eq!(look(50.0, -0.2, true), Some(Look::Whole(true)));
        assert_eq!(look(50.0, -0.2, false), Some(Look::Whole(false)));
        assert_eq!(look(20_000.0, 1.0, true), Some(Look::Hidden));
    }

    #[test]
    fn small_pieces_are_left_out_from_further_off() {
        let model = model();
        let pieces = model.pieces();
        assert_eq!(plain_pieces(&pieces, model.reach_m()).count(), 1);
    }

    #[test]
    fn a_train_waits_in_the_station_for_the_power() {
        let model = model();
        let ride = model.rides[0].clone();
        let place = placed(&model, 34.0);
        let mut layer = LandmarkLayer::new(vec![place.clone()]);
        let mut ports = ClientPorts::null();
        let mut at_m = |seconds: f64, powered: bool| {
            layer.update(
                &mut ports,
                &Moment {
                    powered,
                    ..moment(&place, 20.0, seconds)
                },
            );
            layer.drawn[0].as_ref().unwrap().rides[0].gone.unwrap()
        };
        let lap = f64::from(ride.lap_s());
        // The power goes while it is out: it comes in and stays.
        assert!(at_m(4.0, true) > 1.0);
        assert!(at_m(5.0, false) > at_m(4.0, false));
        at_m(lap - 2.0, false);
        assert_eq!(at_m(lap + 5.0, false), 0.0);
        // It does not set off in the middle of a round.
        assert_eq!(at_m(lap + 6.0, true), 0.0);
        at_m(lap * 2.0 - 2.0, true);
        assert!(at_m(lap * 2.0 + 5.0, true) > 1.0);
    }

    #[test]
    fn horses_alike_share_a_mesh_and_the_room_is_lit() {
        let horse = Mount {
            pieces: vec![Piece::block(Vec3::Y, Vec3::ONE, [0.5, 0.5, 0.5, 1.0])],
            out_m: 5.0,
            seats: vec![Vec3::Y],
            ..Mount::default()
        };
        let carousel = Carousel::new(CarouselShape {
            deck: vec![Piece::block(Vec3::ZERO, Vec3::ONE, [1.0; 4]).lit()],
            deck_m: (2.0, 7.0),
            mounts: vec![horse; 6],
            turns: 3,
            turn_s: 10.0,
            gathers_s: 5.0,
            stands_s: 20.0,
            ..CarouselShape::default()
        })
        .unwrap();
        let light = RoomLight {
            at: Vec3::Y * 4.0,
            lumens: 4_000.0,
            reach_m: 12.0,
        };
        let model = Arc::new(LandmarkModel {
            rides: vec![Ride::Carousel(carousel)],
            rooms: vec![crate::Room {
                low: Vec3::new(-8.0, 0.0, -8.0),
                high: Vec3::new(8.0, 6.0, 8.0),
                lights: vec![light],
            }],
            ..(*model()).clone()
        });
        let place = placed(&model, 34.0);
        let mut layer = LandmarkLayer::new(vec![place.clone()]);
        let mut ports = ClientPorts::null();
        layer.update(&mut ports, &moment(&place, 20.0, 12.0));
        // The deck and the horses, of one mesh.
        let cars = &layer.meshes[0].cars[0];
        assert_eq!(cars.len(), 7);
        assert!(cars[0].paint.is_none() && cars[0].lamps.len() == 1);
        assert!(cars[1..].iter().all(|car| car.paint == cars[1].paint));
        let running = |layer: &LandmarkLayer| {
            let ride = &layer.drawn[0].as_ref().unwrap().rides[0];
            (ride.lit, ride.gone.unwrap())
        };
        assert_eq!(running(&layer).0, Some(true));
        assert!(running(&layer).1 > 1.0);
        layer.update(&mut ports, &moment(&place, 1_000.0, 12.0));
        assert_eq!(running(&layer).0, None);
        let eye = place.place(Vec3::Y, Quat::IDENTITY).translation;
        assert_eq!(layer.room_lights_near(eye, 10.0, 4).len(), 1);
        assert!(layer.room_lights_near(eye, 2.0, 4).is_empty());
        let outside = place.place(Vec3::new(0.0, 1.0, 9.0), Quat::IDENTITY);
        assert!(layer.indoors(eye) && !layer.indoors(outside.translation));

        // By day an eye that comes in from the street opens by degrees. At
        // night it has nothing to get used to.
        let sky = |ambient_lux: f32| ow_sky::SkyLight {
            ambient_lux,
            ..ow_sky::sky_light(ow_sky::WorldTime::from_utc(2024, 6, 20, 20, 0, 0.0), eye)
        };
        let (day, night) = (sky(20_000.0), sky(1.0));
        let mut lamps = StreetLamps::default();
        assert_eq!(lamps.eye_opens(Overhead::Sky, &day, 0.1), 0.0);
        let first = lamps.eye_opens(Overhead::Room, &day, 0.1);
        let later = lamps.eye_opens(Overhead::Room, &day, 5.0);
        assert!(0.0 < first && first < 1.0 && later > 2.0, "{first} {later}");
        assert!(lamps.eye_opens(Overhead::Room, &night, 60.0) < 0.01);
        // In the shade of a building it opens less, and under cloud, which casts
        // no shadows, not at all.
        let shade = lamps.eye_opens(Overhead::Shade, &day, 60.0);
        assert!(0.8 < shade && shade < later, "{shade}");
        let dull = ow_sky::SkyLight {
            sun_lux: 0.0,
            ..day
        };
        assert!(lamps.eye_opens(Overhead::Shade, &dull, 60.0) < 0.01);
    }
}
