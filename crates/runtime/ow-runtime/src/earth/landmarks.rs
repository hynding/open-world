//! Landmarks, drawn.
//!
//! Each is drawn whole from near by, and without its small pieces from
//! further off. Its lamps and windows are lit after dark while there is
//! power, and its trains run by the clock everyone shares.

use crate::pieces::pieces_mesh;
use crate::{ClientPorts, LandmarkModel, PlacedLandmark};
use ow_assembly::{Piece, TrainRun};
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
/// How far away trains are seen to run, in metres.
const RUNS_WITHIN_M: f64 = 3_000.0;
/// The lamps are lit when the sun is lower than this, in radians.
const LAMPS_BELOW_RAD: f64 = 0.05;
/// How rough painted wood, plaster and steel are, 0 to 1.
const ROUGHNESS: f32 = 0.7;

/// The meshes of a model, shared by every landmark made to it.
struct Meshes {
    model: Arc<LandmarkModel>,
    reach_m: f64,
    /// What is never lit, whole.
    whole: MeshHandle,
    /// Everything but the small pieces, for further off.
    plain: MeshHandle,
    /// The lamps, one mesh for each light they give, with the material
    /// that gives it.
    lamps: Vec<(MeshHandle, MaterialHandle)>,
    /// The cars of each train.
    cars: Vec<Vec<MeshHandle>>,
}

/// How a landmark is drawn at the moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Hidden,
    Plain,
    /// Whole, and whether its lamps are lit.
    Whole(bool),
}

/// A train as drawn.
struct Running {
    cars: Vec<InstanceHandle>,
    /// How far from the station it was last drawn, in metres.
    at_m: Option<f32>,
    run: TrainRun,
}

/// One landmark as drawn.
struct Drawn {
    /// Which of the meshes it is made of.
    meshes: usize,
    whole: InstanceHandle,
    plain: InstanceHandle,
    /// The lamps, dark and lit.
    lamps: Vec<[InstanceHandle; 2]>,
    trains: Vec<Running>,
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

    /// Where the middle of each train that runs was last drawn, in
    /// Earth-centred metres.
    pub(crate) fn trains(&self) -> impl Iterator<Item = DVec3> {
        self.landmarks
            .iter()
            .zip(&self.drawn)
            .filter_map(|(landmark, drawn)| Some((landmark, drawn.as_ref()?)))
            .flat_map(|(landmark, drawn)| {
                landmark.model.trains.iter().zip(&drawn.trains).filter_map(
                    move |(train, running)| {
                        let middle = train.cars.len() / 2;
                        let at = train.cars_at(running.at_m?).nth(middle)?.at;
                        Some(landmark.place(at, Quat::IDENTITY).translation)
                    },
                )
            })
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
            render.set_instance_visible(drawn.whole, matches!(look, Look::Whole(_)))?;
            render.set_instance_visible(drawn.plain, look == Look::Plain)?;
            for [dark, lit] in &drawn.lamps {
                render.set_instance_visible(*dark, look == Look::Whole(false))?;
                render.set_instance_visible(*lit, look == Look::Whole(true))?;
            }
            for car in drawn.trains.iter().flat_map(|train| &train.cars) {
                render.set_instance_visible(*car, look != Look::Hidden)?;
            }
            drawn.look = look;
        }
        for (train, running) in landmark.model.trains.iter().zip(&mut drawn.trains) {
            if running.at_m.is_some() && away > RUNS_WITHIN_M {
                continue;
            }
            let at_m = running
                .run
                .step(&train.track, moment.seconds, moment.powered);
            if running.at_m == Some(at_m) {
                continue;
            }
            for (car, bearing) in running.cars.iter().zip(train.cars_at(at_m)) {
                render
                    .set_instance_transform(*car, landmark.place(bearing.at, bearing.rotation))?;
            }
            running.at_m = Some(at_m);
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
    let whole = render.create_mesh(pieces_mesh(
        pieces.iter().filter(|piece| piece.light.is_none()),
    ))?;
    let plain = render.create_mesh(pieces_mesh(plain_pieces(&pieces, reach_m)))?;
    let mut lights: Vec<[f32; 3]> = Vec::new();
    for light in pieces.iter().filter_map(|piece| piece.light) {
        if !lights.contains(&light) {
            lights.push(light);
        }
    }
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
    let mut cars = Vec::new();
    for train in &model.trains {
        let meshes: Result<Vec<MeshHandle>, RenderError> = train
            .cars
            .iter()
            .map(|car| render.create_mesh(pieces_mesh(car)))
            .collect();
        cars.push(meshes?);
    }
    Ok(Meshes {
        model: Arc::clone(model),
        reach_m: f64::from(reach_m),
        whole,
        plain,
        lamps,
        cars,
    })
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
    let whole = put(meshes.whole, paint, true)?;
    let plain = put(meshes.plain, paint, true)?;
    let mut lamps = Vec::new();
    for (mesh, glow) in &meshes.lamps {
        lamps.push([put(*mesh, paint, false)?, put(*mesh, *glow, false)?]);
    }
    let mut trains = Vec::new();
    for cars in &meshes.cars {
        let cars: Result<Vec<InstanceHandle>, RenderError> =
            cars.iter().map(|car| put(*car, paint, true)).collect();
        trains.push(Running {
            cars: cars?,
            at_m: None,
            run: TrainRun::default(),
        });
    }
    Ok(Drawn {
        meshes: index,
        whole,
        plain,
        lamps,
        trains,
        look: Look::Hidden,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_assembly::{Assembly, Connection, Part, Track, TrackShape, Train};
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
            trains: vec![Train {
                track,
                cars: vec![vec![block(1.0)]; 2],
                spacing_m: 2.0,
                seats: Vec::new(),
                door: Vec3::ZERO,
            }],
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
        let track = model.trains[0].track.clone();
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
            layer.drawn[0].as_ref().unwrap().trains[0].at_m.unwrap()
        };
        let lap = f64::from(track.lap_s());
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
}
