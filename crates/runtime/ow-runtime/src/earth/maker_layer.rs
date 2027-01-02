//! The player's challenges over the world: the list to make and choose them in, the places of
//! the one they are laying out, and the files they pass on.

use crate::play::making::{Around, Deed, FILE_ENDING, Here, MarkKind, Seen, Workshop, is_aloft};
use crate::{ClientContext, Presenter, Spelling};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_net::Delivery;
use ow_port_platform::{InputEvent, Key};
use ow_port_telemetry::Severity;
use ow_scenario::{Activity, DraftPlace, PropKind, Scenario};
use ow_session::{
    Appearance, ChallengeNews, Dents, NetId, PlayerActivity, PlayerStatus, PrimitiveShape,
    ReplicatedEntity, Snapshot, StandIn,
};

/// How tall and how wide what stands at a place that is laid out is, in metres: less than what
/// shows where to go in a challenge, as many stand at once.
const MARK_SIZE_M: (f32, f32) = (14.0, 0.5);
/// The colours of the start line and of the places after it, as linear red, green and blue.
const START_COLOR: [f32; 4] = [0.05, 0.75, 0.2, 1.0];
const PLACE_COLOR: [f32; 4] = [0.05, 0.4, 1.0, 1.0];
/// How near the player is to a start or a place for it to lie on the ground, in metres, so that
/// they see what they do there, and how tall and how wide it then is.
const UNDERFOOT_M: f64 = 5.0;
const UNDERFOOT_SIZE_M: (f32, f32) = (0.12, 1.4);
/// The same for somebody, something to pick up and a vehicle of a mission. Each has a height
/// and a width of its own too, in metres, for whoever does not tell the colours apart.
const PERSON_COLOR: [f32; 4] = [1.0, 0.35, 0.05, 1.0];
const THING_COLOR: [f32; 4] = [1.0, 0.8, 0.05, 1.0];
const VEHICLE_COLOR: [f32; 4] = [0.6, 0.15, 0.9, 1.0];
const PERSON_SIZE_M: (f32, f32) = (1.75, 0.46);
const THING_SIZE_M: (f32, f32) = (0.35, 0.35);
const VEHICLE_SIZE_M: (f32, f32) = (1.6, 2.4);
/// What a player is told that they can do by somebody, before the name.
const TALK_TO: &str = "Press E to talk to ";
/// How many degrees the day moves in an hour.
const DEG_IN_HOUR: f64 = 15.0;
const SECONDS_IN_HOUR: f64 = 3_600.0;
/// From what length on, in metres, something on two wheels is a bicycle and a motorcycle, and
/// not a scooter or a board.
const BICYCLE_FROM_M: f32 = 1.5;
const MOTORCYCLE_FROM_M: f32 = 1.95;

/// The player's challenges, as the viewer shows them.
pub(super) struct MakerLayer {
    workshop: Workshop,
    marks: Presenter,
    /// Whether the keys were for this in this frame.
    has_keys: bool,
    here: Option<Here>,
    /// The seconds of play since the viewer began.
    played_s: f64,
    /// Whom the player was last beside, and whether a list is open since, which is then a talk
    /// with them.
    beside: Option<(String, bool)>,
    /// The challenges the world has of its own.
    courses: Vec<Scenario>,
}

impl MakerLayer {
    /// The layer of a world with challenges of its own.
    pub(super) fn new(courses: Vec<Scenario>) -> Self {
        Self {
            workshop: Workshop::default(),
            marks: Presenter::new(),
            has_keys: false,
            here: None,
            played_s: 0.0,
            beside: None,
            courses,
        }
    }
}

/// How a mark is shown: its height and its width in metres, and its colour.
fn look_of(kind: MarkKind) -> ((f32, f32), [f32; 4]) {
    match kind {
        MarkKind::Start => (MARK_SIZE_M, START_COLOR),
        MarkKind::Place => (MARK_SIZE_M, PLACE_COLOR),
        MarkKind::Person => (PERSON_SIZE_M, PERSON_COLOR),
        MarkKind::Thing => (THING_SIZE_M, THING_COLOR),
        MarkKind::Vehicle => (VEHICLE_SIZE_M, VEHICLE_COLOR),
    }
}

/// The vehicle somebody is in, if a challenge can put one like it out.
fn vehicle_of(activity: PlayerActivity, followed: &Appearance) -> Option<PropKind> {
    let Appearance::Figure { kind, size, .. } = followed else {
        return None;
    };
    match (activity, kind) {
        (PlayerActivity::Driving, _) => Some(PropKind::Car),
        (PlayerActivity::Flying, StandIn::Seaplane) => Some(PropKind::Seaplane),
        (PlayerActivity::Flying, StandIn::Jet) => Some(PropKind::Jet),
        (PlayerActivity::Flying, _) => Some(PropKind::Aeroplane),
        (
            PlayerActivity::Helicopter,
            StandIn::HeavyHelicopterRunning | StandIn::HeavyHelicopter,
        ) => Some(PropKind::HeavyHelicopter),
        (PlayerActivity::Helicopter, _) => Some(PropKind::Helicopter),
        (PlayerActivity::Boating, _) => Some(PropKind::Boat),
        (PlayerActivity::Sailing, _) => Some(PropKind::Dinghy),
        (PlayerActivity::JetSkiing, _) => Some(PropKind::JetSki),
        (PlayerActivity::Paddling, _) => Some(PropKind::Paddleboard),
        (PlayerActivity::Kayaking, _) => Some(PropKind::Kayak),
        (PlayerActivity::Windsurfing, _) => Some(PropKind::Windsurfer),
        (PlayerActivity::Riding, StandIn::Bike)
            if size.x >= crate::bike_mesh::MOTORCYCLE_FROM_M
                && size.y >= crate::bike_mesh::DIRT_BIKE_FROM_M =>
        {
            Some(PropKind::DirtBike)
        }
        (PlayerActivity::Riding, StandIn::Bike) if size.z >= MOTORCYCLE_FROM_M => {
            Some(PropKind::Motorcycle)
        }
        (PlayerActivity::Riding, StandIn::Bike) if size.z >= BICYCLE_FROM_M => {
            Some(PropKind::Bicycle)
        }
        _ => None,
    }
}

/// Where the player is and what they are in.
fn here(status: &PlayerStatus, snapshot: &Snapshot, looks_deg: f64) -> Option<Here> {
    let own = status.follow?;
    if status.activity == PlayerActivity::Waiting {
        return None;
    }
    let followed = snapshot.entities.iter().find(|entity| entity.id == own)?;
    let place = Geodetic::from_ecef(followed.transform.translation);
    let vehicle = vehicle_of(status.activity, &followed.appearance);
    let above_m = f64::from(status.above_m);
    let is_afoot = matches!(
        status.activity,
        PlayerActivity::OnFoot | PlayerActivity::Climbing
    );
    let activity = match status.activity {
        PlayerActivity::Swimming | PlayerActivity::Diving => Activity::Swimming,
        activity if activity.airborne() && is_aloft(above_m) => Activity::Airborne,
        _ if vehicle.is_some() => Activity::Driving,
        PlayerActivity::Falling => Activity::OnFoot,
        _ if is_afoot => Activity::OnFoot,
        _ => Activity::Driving,
    };
    // Whoever is in something begins the way it points, and others the way they look.
    let frame = LocalFrame::at(place);
    let ahead = followed
        .transform
        .rotation
        .rotate(Vec3::new(0.0, 0.0, -1.0));
    let ahead = frame.direction_to_local(ahead.as_dvec3());
    let points_deg = ahead.x.atan2(-ahead.z).to_degrees();
    Some(Here {
        place: DraftPlace {
            latitude_deg: place.latitude_rad.to_degrees(),
            longitude_deg: place.longitude_rad.to_degrees(),
            heading_deg: if vehicle.is_some() {
                points_deg
            } else {
                looks_deg
            }
            .rem_euclid(360.0),
            height_m: (activity != Activity::Airborne).then_some(place.height_m),
            activity,
        },
        vehicle,
        above_m,
    })
}

/// How the world is around the player after so many seconds of play, and whom they talk to.
fn seen<'a>(
    context: &ClientContext<'_>,
    here: Option<Here>,
    at_s: f64,
    talks_to: Option<&'a str>,
) -> Option<Seen<'a>> {
    let status = context.status?;
    let longitude_deg = here?.place.longitude_deg;
    let hour = status.world_seconds / SECONDS_IN_HOUR + longitude_deg / DEG_IN_HOUR;
    Some(Seen {
        at_s,
        weather: status.weather.kind,
        hour: hour.rem_euclid(24.0),
        power_on: status.power_on,
        shaking_m_s: f64::from(status.shaking_m_s),
        sea_m: f64::from(status.sea_level_m),
        talks_to,
    })
}

fn around<'a>(
    context: &'a ClientContext<'_>,
    (here, at_s): (Option<Here>, f64),
    beside: Option<&'a (String, bool)>,
    courses: &'a [Scenario],
) -> Around<'a> {
    let talks_to = beside.filter(|(_, talks)| *talks);
    let is_shared = context.ports.net.capabilities().remote;
    let welcome = context.session.welcome.as_ref();
    Around {
        here,
        seen: seen(context, here, at_s, talks_to.map(|(name, _)| name.as_str())),
        is_shared,
        has_files: context.has_files(),
        shared: &context.session.challenges,
        courses,
        attempt: context.status.and_then(|status| status.attempt.as_ref()),
        name: welcome
            .filter(|_| is_shared)
            .map_or("", |welcome| welcome.name.as_str()),
    }
}

impl MakerLayer {
    /// What is being typed for what the player makes, after what they are asked.
    pub(super) fn asks(&self, typed: &str) -> String {
        let question = self.workshop.question();
        if typed.is_empty() {
            format!("{question} Type it and press Enter")
        } else {
            format!("{question} {typed}_")
        }
    }

    /// Opens the player's challenges.
    pub(super) fn open(&mut self) {
        self.workshop.open();
    }

    /// Whether the keys were for the player's challenges in this frame.
    pub(super) fn has_keys(&self) -> bool {
        self.has_keys
    }

    /// Whether the list is open.
    pub(super) fn is_up(&self) -> bool {
        self.workshop.is_open()
    }

    /// Whether a challenge is being laid out.
    pub(super) fn is_making(&self) -> bool {
        self.workshop.is_making()
    }

    /// Whether the player's challenge can be begun again from its start.
    pub(super) fn can_begin_again(&self) -> bool {
        self.workshop.can_begin_again()
    }

    /// Has the player's challenge begin again from its start.
    pub(super) fn begin_again(&mut self, context: &mut ClientContext<'_>) {
        let deeds = self.workshop.begin_again();
        let _ = self.do_all(deeds, context);
    }

    /// Takes the player to the start of a scenario that the world has for them.
    pub(super) fn take_to(&mut self, scenario: &str, context: &mut ClientContext<'_>) {
        let deeds = self.workshop.take_to(scenario);
        let _ = self.do_all(deeds, context);
    }

    /// Has the player leave the challenge they began.
    pub(super) fn leave(&mut self, context: &mut ClientContext<'_>) {
        let deeds = self.workshop.leave();
        let _ = self.do_all(deeds, context);
    }

    /// Follows where the player is and takes the keys that are for their challenges. `busy` is
    /// whether the keys are for something else; `looks_deg` is the way they look, in degrees
    /// clockwise from north. Returns something to tell the player, and whether they are to type
    /// a name.
    pub(super) fn step(
        &mut self,
        context: &mut ClientContext<'_>,
        busy: bool,
        looks_deg: f64,
    ) -> (Option<String>, Option<Spelling>) {
        self.has_keys = false;
        let Some(status) = context.status else {
            return (None, None);
        };
        self.here = here(status, context.snapshot, looks_deg);
        self.played_s += context.elapsed_seconds;
        // Whoever a list is opened beside is talked to.
        if let Some(name) = status.prompt.strip_prefix(TALK_TO) {
            self.beside = Some((name.to_owned(), false));
        } else if let Some((_, talks)) = &mut self.beside {
            let is_up = !status.panel.is_empty();
            if *talks && !is_up || !*talks && !is_up && status.prompt.is_empty() {
                self.beside = None;
            } else {
                *talks = is_up;
            }
        }
        // The store is lent out for as long as something is kept in it.
        let mut store = context.take_runs_store();
        let mut tell = self.workshop.follow(
            &around(
                context,
                (self.here, self.played_s),
                self.beside.as_ref(),
                &self.courses,
            ),
            store.as_deref_mut(),
        );
        let mut texts = Vec::new();
        for news in context.challenge_news {
            match news {
                ChallengeNews::Copy(text) => texts.push(text.clone()),
                ChallengeNews::Said(words) => tell = Some(words.clone()),
                ChallengeNews::Board(_) => {}
                ChallengeNews::MissionOn(id) => self.workshop.is_on(Some(id)),
                ChallengeNews::MissionOver { ending, seconds } => {
                    let (has_ended, seconds) = (ending.is_some(), f64::from(*seconds));
                    let told =
                        (self.workshop).mission_over(has_ended, seconds, store.as_deref_mut());
                    tell = told.or(tell);
                }
            }
        }
        for file in context.taken_files() {
            texts.push(String::from_utf8(file.bytes).unwrap_or_default());
        }
        if !texts.is_empty() {
            tell = Some(self.workshop.take_in(&texts, store.as_deref_mut()));
        }

        let mut deeds = Vec::new();
        let is_wanted = status.panel.is_empty() && !busy;
        if self.workshop.is_open() {
            self.has_keys = true;
            for event in context.input {
                let InputEvent::Key { key, pressed: true } = event else {
                    continue;
                };
                let around = around(
                    context,
                    (self.here, self.played_s),
                    self.beside.as_ref(),
                    &self.courses,
                );
                deeds.extend(self.workshop.press(*key, &around, store.as_deref_mut()));
                if !self.workshop.is_open() {
                    break;
                }
            }
        } else if is_wanted
            && context.input.iter().any(|event| {
                matches!(
                    event,
                    InputEvent::Key {
                        key: Key::U,
                        pressed: true
                    }
                )
            })
        {
            self.has_keys = true;
            self.workshop.open();
        }
        context.give_back_runs_store(store);
        let (said, spelling) = self.do_all(deeds, context);
        let tell = said.or(tell);
        if let Some(words) = &tell {
            context.ports.telemetry.log(
                Severity::Info,
                "earth_viewer",
                &format!("challenges: {words}"),
            );
        }
        if self.workshop.is_open() {
            context.show_list(&self.workshop.lines(&around(
                context,
                (self.here, self.played_s),
                self.beside.as_ref(),
                &self.courses,
            )));
        }
        if self.workshop.is_making() {
            context.show_making();
        }
        (tell, spelling)
    }

    /// Does what was chosen. Returns something to tell the player, and whether they are to type
    /// a name.
    fn do_all(
        &mut self,
        deeds: Vec<Deed>,
        context: &mut ClientContext<'_>,
    ) -> (Option<String>, Option<Spelling>) {
        let (mut tell, mut spelling) = (None, None);
        for deed in deeds {
            match deed {
                Deed::Ask(ask) => {
                    let sent = context
                        .ports
                        .net
                        .broadcast(Delivery::ReliableOrdered, ask.encode());
                    if let Err(error) = sent {
                        tell = Some(format!("The server was not reached: {error}"));
                    }
                }
                Deed::Give(name, text) => {
                    tell = Some(match context.give_file(&name, text.as_bytes()) {
                        Ok(place) => format!("{name} is in {place}"),
                        Err(problem) => problem,
                    });
                }
                Deed::TakeFiles => {
                    let words = context.ask_for_files(FILE_ENDING);
                    tell = Some(words.unwrap_or_else(|problem| problem)).filter(|w| !w.is_empty());
                }
                Deed::Name => spelling = Some(Spelling::Naming),
                Deed::Write => spelling = Some(Spelling::Writing),
                Deed::Tell(words) => tell = Some(words),
            }
        }
        (tell, spelling)
    }

    /// Takes the name the player typed for the challenge they are making.
    pub(super) fn named(&mut self, name: &str, context: &mut ClientContext<'_>) {
        let mut store = context.take_runs_store();
        (self.workshop).named(name, self.here.as_ref(), store.as_deref_mut());
        context.give_back_runs_store(store);
    }

    /// The list, when it is open.
    pub(super) fn list(&self, context: &ClientContext<'_>) -> Option<Vec<String>> {
        self.workshop.is_open().then(|| {
            self.workshop.lines(&around(
                context,
                (self.here, self.played_s),
                self.beside.as_ref(),
                &self.courses,
            ))
        })
    }

    /// Stands something at every place that is laid out, as seen from `eye` after `elapsed_s`
    /// seconds. `ground_m` is how high the ground is somewhere, in metres above the ellipsoid.
    pub(super) fn draw(
        &mut self,
        context: &mut ClientContext<'_>,
        eye: DVec3,
        elapsed_s: f64,
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) {
        let places = self.workshop.shown();
        if places.is_empty() && self.marks.drawn_count() == 0 {
            return;
        }
        let near_m = self.here.and_then(|here| here.place.height_m);
        let stands = self.here.map(|here| {
            let (latitude, longitude) = (here.place.latitude_deg, here.place.longitude_deg);
            let height_m = here.place.height_m.unwrap_or(0.0);
            Geodetic::new(latitude.to_radians(), longitude.to_radians(), height_m).to_ecef()
        });
        let marks = places.iter().enumerate().map(|(number, mark)| {
            let (latitude, longitude) = (mark.at_deg.0.to_radians(), mark.at_deg.1.to_radians());
            let foot_m = mark
                .height_m
                .or_else(|| ground_m(latitude, longitude))
                .or(near_m)
                .unwrap_or(0.0);
            let (mut looks, color) = look_of(mark.kind);
            let foot = Geodetic::new(latitude, longitude, foot_m);
            let is_tall = matches!(mark.kind, MarkKind::Start | MarkKind::Place);
            if is_tall && stands.is_some_and(|at| at.distance(foot.to_ecef()) < UNDERFOOT_M) {
                looks = UNDERFOOT_SIZE_M;
            }
            let (tall, wide) = looks;
            let (up_m, appearance) = if mark.kind == MarkKind::Person {
                let size = Vec3::new(wide, tall, wide * 0.6);
                let appearance = Appearance::Figure {
                    kind: StandIn::Person,
                    size,
                    color,
                    ground_drop: 0.0,
                    dents: Dents::NONE,
                };
                (0.0, appearance)
            } else {
                let appearance = Appearance::Primitive {
                    shape: PrimitiveShape::Sphere,
                    size: Vec3::new(wide, tall, wide),
                    color,
                };
                (f64::from(tall) * 0.5, appearance)
            };
            let frame = LocalFrame::at(Geodetic::new(latitude, longitude, foot_m + up_m));
            let turned = Quat::from_rotation_y(-(mark.heading_deg.to_radians() as f32));
            ReplicatedEntity {
                id: NetId(number as u64 + 1),
                transform: Transform::from_translation(frame.origin)
                    .with_rotation(frame.orientation().as_quat() * turned),
                appearance,
                guise: None,
            }
        });
        let snapshot = Snapshot {
            tick: context.snapshot.tick,
            entities: marks.collect(),
        };
        self.marks.look_from(Some(eye), elapsed_s);
        if let Err(error) = self.marks.sync(&snapshot, context.ports.render.as_mut()) {
            context.ports.telemetry.log(
                Severity::Error,
                "earth_viewer",
                &format!("the places of a challenge are not drawn: {error}"),
            );
        }
        let shown = self.marks.drawn_count() as f64;
        context.ports.telemetry.gauge("challenge.places", shown);
    }
}
