//! The player's places over the world: the lists to build them with, the camera they build at,
//! and what they hold or have put down and is not up yet.

use super::CameraPose;
use crate::PlacedLandmark;
use crate::mods::{guise_of, pose_of};
use crate::pieces::pieces_mesh;
use crate::play::building::{Around, Builder, Deed, FILE_ENDING, Site, Typing, shape_of};
use crate::play::text_width_px;
use crate::{ClientContext, Device, KeyMap, Presenter, Spelling, Steering};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Vec3, wrap_angle};
use ow_mods::{Content, Put};
use ow_port_net::Delivery;
use ow_port_platform::{InputEvent, Key, PointerButton, Viewport};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshHandle, RenderError, RenderPort,
};
use ow_port_storage::StoragePort;
use ow_port_telemetry::Severity;
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use ow_session::{Appearance, Dents, NetId, ReplicatedEntity, Snapshot};
use std::collections::HashSet;

/// How far from the player the camera may go, in metres.
const REACH_M: f64 = 200.0;
/// How fast it moves, in metres per second, and how many times faster with Shift held.
const SPEED_M_S: f64 = 7.0;
const FASTER: f64 = 3.0;
/// How near the ground it may come, in metres.
const LEAST_HEIGHT_M: f64 = 0.5;
/// How far over the player and behind them it begins, in metres, and how far down it looks, in
/// radians.
const BEGINS_M: (f64, f64) = (5.0, 5.0);
const BEGINS_PITCH_RAD: f64 = -0.45;
/// How far the view turns for a pixel the pointer moves, in radians, and in a second of an
/// arrow key.
const LOOK_RAD_PER_PX: f64 = 0.0032;
const KEY_TURN_RAD_S: f64 = 1.3;
const MOST_PITCH_RAD: f64 = 1.5;
/// How far a line of the wheel moves it ahead, in metres.
const WHEEL_M: f64 = 1.2;
/// A press that moves the pointer less than this is a click, in pixels.
const CLICK_PX: f32 = 7.0;
/// The size of its words, and their distance from the edges, in logical pixels.
const WORDS_PX: f32 = 16.0;
const WORDS_UP_PX: f32 = 56.0;
const WORDS_IN_PX: f32 = 16.0;
/// How much of the width they have beside the buttons of a touch screen.
const TOUCH_WORDS_SHARE: f32 = 0.55;
/// What is held is seen through so much, and what is aimed at is marked by a box of this
/// colour, a little larger than it is, in metres.
const HELD_ALPHA: f32 = 0.55;
const MARK_COLOR: [f32; 4] = [0.95, 0.75, 0.1, 0.22];
const MARK_WIDER_M: f32 = 0.06;
/// How long what came of a control stays on the screen, in seconds.
const SAID_S: f64 = 3.5;
/// How large somebody is who is drawn before they are up, in metres.
const PERSON_M: Vec3 = Vec3::new(0.51, 1.8, 0.27);

/// The camera a place is built at.
#[derive(Debug, Clone)]
struct Flight {
    pose: CameraPose,
    held: HashSet<Key>,
    /// Where the pointer is on the screen, in logical pixels, once it has been anywhere.
    pointer: Option<(f32, f32)>,
    /// How far the pointer went while a button was down, or `None` when none is.
    dragged_px: Option<f32>,
}

/// What a frame at the camera asks of the place.
enum Tool {
    Key(Key),
    /// A click, or a tap, where the pointer is.
    Click,
}

impl Flight {
    fn over(feet: Geodetic, heading_rad: f64) -> Self {
        let (up_m, back_m) = BEGINS_M;
        let (sin, cos) = heading_rad.sin_cos();
        let back = DVec3::new(-sin * back_m, up_m, cos * back_m);
        Self {
            pose: CameraPose {
                position: Geodetic::from_ecef(LocalFrame::at(feet).to_world(back)),
                heading_rad,
                pitch_rad: BEGINS_PITCH_RAD,
            },
            held: HashSet::new(),
            pointer: None,
            dragged_px: None,
        }
    }

    fn is_looking(&self) -> bool {
        self.dragged_px.is_some_and(|px| px > CLICK_PX)
    }

    fn axis(&self, more: Key, less: Key) -> f64 {
        f64::from(i8::from(self.held.contains(&more)) - i8::from(self.held.contains(&less)))
    }

    fn turn(&mut self, right_rad: f64, up_rad: f64) {
        self.pose.heading_rad = wrap_angle(self.pose.heading_rad + right_rad);
        self.pose.pitch_rad = (self.pose.pitch_rad + up_rad).clamp(-MOST_PITCH_RAD, MOST_PITCH_RAD);
    }

    /// One metre along the way it looks, in Earth-centred axes, through a place on the screen
    /// or its middle.
    fn along(&self, viewport: Viewport, lens_rad: f64, at: Option<(f32, f32)>) -> DVec3 {
        let scale = viewport.scale_factor.max(0.1);
        let (wide, high) = (
            viewport.width_px as f32 / scale,
            viewport.height_px.max(1) as f32 / scale,
        );
        let (x, y) = at.unwrap_or((wide * 0.5, high * 0.5));
        let up_share = f64::from(1.0 - y / high * 2.0) * (lens_rad * 0.5).tan();
        let right_share =
            f64::from(x / wide * 2.0 - 1.0) * (lens_rad * 0.5).tan() * f64::from(wide / high);
        let (sin, cos) = self.pose.heading_rad.sin_cos();
        let (rise, level) = self.pose.pitch_rad.sin_cos();
        let ahead = DVec3::new(sin * level, rise, -cos * level);
        let right = DVec3::new(cos, 0.0, sin);
        let up = DVec3::new(-sin * rise, level, cos * rise);
        let local = ahead + right * right_share + up * up_share;
        let world = LocalFrame::at(self.pose.position).direction_to_world(local);
        world.try_normalize().unwrap_or(DVec3::Y)
    }

    /// Takes a frame's input and moves the camera, which stays near `subject` and over the
    /// ground. Gives the controls that are for the place, in order.
    fn frame(
        &mut self,
        input: &[InputEvent],
        steering: Steering,
        seconds: f64,
        subject: DVec3,
        site: &Site<'_>,
    ) -> Vec<Tool> {
        let mut tools = Vec::new();
        let mut wheel = 0.0;
        for event in input {
            match *event {
                InputEvent::Key { key, pressed: true } => match key {
                    Key::W
                    | Key::A
                    | Key::S
                    | Key::D
                    | Key::Q
                    | Key::E
                    | Key::ShiftLeft
                    | Key::ShiftRight
                    | Key::ArrowUp
                    | Key::ArrowDown
                    | Key::ArrowLeft
                    | Key::ArrowRight => {
                        self.held.insert(key);
                    }
                    other => tools.push(Tool::Key(other)),
                },
                InputEvent::Key {
                    key,
                    pressed: false,
                } => {
                    self.held.remove(&key);
                }
                InputEvent::PointerAt { x, y } if !self.is_looking() => {
                    self.pointer = Some((x, y));
                }
                InputEvent::PointerButton { button, pressed } => {
                    let was = self.dragged_px;
                    self.dragged_px = pressed.then_some(0.0);
                    let is_click = was.is_some_and(|px| px <= CLICK_PX);
                    if !pressed && is_click {
                        tools.push(match button {
                            PointerButton::Secondary => Tool::Key(Key::C),
                            _ => Tool::Click,
                        });
                    }
                }
                InputEvent::PointerMoved { dx, dy } => {
                    if let Some(px) = &mut self.dragged_px {
                        *px += dx.abs() + dy.abs();
                    }
                    if self.is_looking() {
                        self.turn(
                            f64::from(dx) * LOOK_RAD_PER_PX,
                            -f64::from(dy) * LOOK_RAD_PER_PX,
                        );
                    }
                }
                InputEvent::Scroll { dy, .. } => wheel += f64::from(dy),
                InputEvent::Focus { focused: false } => {
                    self.held.clear();
                    self.dragged_px = None;
                }
                _ => {}
            }
        }
        let seconds = if seconds.is_finite() {
            seconds.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.turn(
            steering.turn_rad
                + self.axis(Key::ArrowRight, Key::ArrowLeft) * KEY_TURN_RAD_S * seconds,
            steering.tilt_rad + self.axis(Key::ArrowUp, Key::ArrowDown) * KEY_TURN_RAD_S * seconds,
        );
        let faster = self.held.contains(&Key::ShiftLeft) || self.held.contains(&Key::ShiftRight);
        let step_m = SPEED_M_S * if faster { FASTER } else { 1.0 } * seconds;
        let ahead = (self.axis(Key::W, Key::S) + f64::from(steering.forward)).clamp(-1.0, 1.0);
        let right = (self.axis(Key::D, Key::A) + f64::from(steering.right)).clamp(-1.0, 1.0);
        let up = (self.axis(Key::E, Key::Q) + f64::from(steering.rise)).clamp(-1.0, 1.0);
        let (sin, cos) = self.pose.heading_rad.sin_cos();
        let (rise, level) = self.pose.pitch_rad.sin_cos();
        // The stick goes over the ground and the wheel along the look.
        let local = DVec3::new(sin * ahead + cos * right, up, -cos * ahead + sin * right) * step_m
            + DVec3::new(sin * level, rise, -cos * level) * (wheel * WHEEL_M);
        let mut eye = LocalFrame::at(self.pose.position).to_world(local);
        let off = eye - subject;
        if off.length() > REACH_M {
            eye = subject + off * (REACH_M / off.length());
        }
        let mut position = Geodetic::from_ecef(eye);
        if let Some(ground) = (site.ground_m)(position.latitude_rad, position.longitude_rad)
            && ground.is_finite()
        {
            position.height_m = position.height_m.max(ground + LEAST_HEIGHT_M);
        }
        self.pose.position = position;
        tools
    }
}

/// Something of a place as it is drawn before the server has it.
struct Ghost {
    put: Put,
    mesh: MeshHandle,
    instance: InstanceHandle,
    is_held: bool,
}

/// The player's places, as the viewer shows them.
pub(super) struct BuilderLayer {
    builder: Builder,
    flight: Option<Flight>,
    /// Whether the keys were for this in this frame.
    has_keys: bool,
    ghosts: Vec<Ghost>,
    /// What is seen through, what is not, and the mark.
    paints: Option<[MaterialHandle; 3]>,
    mark: Option<(Put, MeshHandle, InstanceHandle)>,
    people: Presenter,
    has_failed: bool,
    is_quiet: bool,
    said: (String, f64),
    here: Option<Geodetic>,
}

impl Default for BuilderLayer {
    fn default() -> Self {
        Self {
            builder: Builder::default(),
            flight: None,
            has_keys: false,
            ghosts: Vec::new(),
            paints: None,
            mark: None,
            people: Presenter::new(),
            has_failed: false,
            is_quiet: false,
            said: (String::new(), 0.0),
            here: None,
        }
    }
}

fn around<'a>(context: &'a ClientContext<'_>, here: Option<Geodetic>) -> Around<'a> {
    let is_own = !context.ports.net.capabilities().remote;
    let welcome = context.session.welcome.as_ref();
    Around {
        is_own,
        has_files: context.has_files(),
        up: &context.session.mods.up,
        name: welcome.map_or("", |welcome| welcome.name.as_str()),
        here,
    }
}

impl BuilderLayer {
    /// Opens the player's places.
    pub(super) fn open(&mut self) {
        self.builder.open();
    }

    /// Whether the keys were for the player's places in this frame.
    pub(super) fn has_keys(&self) -> bool {
        self.has_keys
    }

    /// Whether a list is open.
    pub(super) fn is_up(&self) -> bool {
        self.builder.is_open()
    }

    /// Whether the player builds at a camera of its own.
    pub(super) fn is_flying(&self) -> bool {
        self.flight.is_some()
    }

    /// Where the camera of whoever builds is, in Earth-centred metres, while they are at it.
    pub(super) fn eye(&self) -> Option<DVec3> {
        self.flight
            .as_ref()
            .map(|flight| flight.pose.position.to_ecef())
    }

    /// See [`Builder::take_touched`].
    pub(super) fn take_touched(&mut self) -> Option<bool> {
        self.builder.take_touched()
    }

    /// Whether that camera is being turned with the pointer.
    pub(super) fn is_looking(&self) -> Option<bool> {
        self.flight.as_ref().map(Flight::is_looking)
    }

    /// Leaves the camera and the lists, as when the player is in no world.
    pub(super) fn land(&mut self) {
        self.builder.land();
        self.flight = None;
        self.has_keys = false;
    }

    /// Whether what was typed is for this.
    pub(super) fn awaits_words(&self) -> bool {
        self.builder.awaits_words()
    }

    /// Takes what the player typed.
    pub(super) fn typed(&mut self, words: &str, context: &mut ClientContext<'_>) {
        let mut store = context.take_runs_store();
        self.builder.typed(words, store.as_deref_mut());
        context.give_back_runs_store(store);
    }

    /// Takes the keys that are for the player's places, moves the camera and asks the server
    /// for what is to stand. `busy` is whether the keys are for something else, `subject`
    /// where the player is, and `looks_rad` the way they look. Returns something to tell them,
    /// and what they are to type.
    pub(super) fn step(
        &mut self,
        context: &mut ClientContext<'_>,
        busy: bool,
        (subject, looks_rad): (DVec3, f64),
        lens_rad: f64,
        site: &Site<'_>,
    ) -> (Option<String>, Option<Spelling>) {
        self.has_keys = false;
        self.here = Some(Geodetic::from_ecef(subject));
        self.said.1 = (self.said.1 - context.elapsed_seconds).max(0.0);
        let mut store = context.take_runs_store();
        let mut tell = context.place_news.last().cloned();
        tell = self.take_files(context, store.as_deref_mut()).or(tell);
        let mut deeds = Vec::new();
        let looks_deg = self
            .flight
            .as_ref()
            .map_or(looks_rad, |flight| flight.pose.heading_rad)
            .to_degrees();
        if self.builder.is_open() {
            self.has_keys = true;
            if let Some(flight) = &mut self.flight {
                flight.held.clear();
                flight.dragged_px = None;
            }
            for event in context.input {
                let InputEvent::Key { key, pressed: true } = event else {
                    continue;
                };
                let around = around(context, self.here);
                deeds.extend(
                    self.builder
                        .press(*key, &around, looks_deg, store.as_deref_mut()),
                );
                if !self.builder.is_open() {
                    break;
                }
            }
        } else if let Some(flight) = self.flight.as_mut().filter(|_| !busy) {
            self.has_keys = true;
            let tools = flight.frame(
                context.input,
                context.steering,
                context.elapsed_seconds,
                subject,
                site,
            );
            for tool in tools {
                let key = match tool {
                    Tool::Key(Key::H) => {
                        self.is_quiet = !self.is_quiet;
                        continue;
                    }
                    Tool::Key(key) => key,
                    Tool::Click => {
                        let along = flight.along(context.viewport, lens_rad, flight.pointer);
                        let eye = flight.pose.position.to_ecef();
                        self.builder.look(eye, Some(along), site);
                        Key::Space
                    }
                };
                deeds.extend(self.builder.tool(key, store.as_deref_mut()));
                // A house put down near by would otherwise be all there is to see.
                let back = -flight.along(context.viewport, lens_rad, None);
                let eye = flight.pose.position.to_ecef();
                if let Some(eye) = self.builder.way_out(eye, back, site) {
                    flight.pose.position = Geodetic::from_ecef(eye);
                }
            }
        }
        if self.builder.is_flying() && self.flight.is_none() {
            self.flight = Some(Flight::over(Geodetic::from_ecef(subject), looks_rad));
            self.is_quiet = false;
        } else if !self.builder.is_flying() {
            self.flight = None;
        }
        if let Some(flight) = &self.flight {
            // Whoever has a pointer aims with it, and others with the middle of the view.
            let at = flight
                .pointer
                .filter(|_| context.device == Device::Keyboard);
            let along = flight.along(context.viewport, lens_rad, at);
            let eye = flight.pose.position.to_ecef();
            self.builder.look(eye, Some(along), site);
        }
        if context.session.welcome.is_some() || !context.ports.net.capabilities().remote {
            let around = around(context, self.here);
            let elapsed_s = context.elapsed_seconds;
            deeds.extend(
                self.builder
                    .follow(&around, elapsed_s, store.as_deref_mut()),
            );
        }
        let (said, spelling) = Self::do_all(deeds, context);
        // Some places give the files as soon as they are asked for them.
        let took = self.take_files(context, store.as_deref_mut());
        context.give_back_runs_store(store);
        let tell = took.or(said).or(tell);
        if let Some(words) = &tell {
            context.ports.telemetry.log(
                Severity::Info,
                "earth_viewer",
                &format!("places: {words}"),
            );
        }
        if self.builder.is_open() {
            context.show_list(&self.builder.lines(&around(context, self.here)));
        }
        if self.flight.is_some() {
            context.show_building();
            if let Some(words) = tell {
                self.said = (words, SAID_S);
            }
            return (None, spelling);
        }
        (tell, spelling)
    }

    /// Takes in the files the player chose, if it was for this that they were asked for them.
    /// Returns what to tell them.
    fn take_files(
        &mut self,
        context: &mut ClientContext<'_>,
        store: Option<&mut (dyn StoragePort + 'static)>,
    ) -> Option<String> {
        if !self.builder.awaits_files() {
            return None;
        }
        let texts: Vec<String> = (context.taken_files().into_iter())
            .map(|file| String::from_utf8(file.bytes).unwrap_or_default())
            .collect();
        if texts.is_empty() {
            return None;
        }
        self.builder.forget_files();
        Some(self.builder.take_in(&texts, store))
    }

    /// Has files that come from now on be for something else.
    pub(super) fn forget_files(&mut self) {
        self.builder.forget_files();
    }

    /// Does what was chosen. Returns something to tell the player, and what they are to type.
    fn do_all(
        deeds: Vec<Deed>,
        context: &mut ClientContext<'_>,
    ) -> (Option<String>, Option<Spelling>) {
        let (mut tell, mut spelling) = (None, None);
        for deed in deeds {
            match deed {
                Deed::Ask(ask) => {
                    let net = &mut context.ports.net;
                    if let Err(error) = net.broadcast(Delivery::ReliableOrdered, ask.encode()) {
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
                Deed::Type(Typing::Name) => spelling = Some(Spelling::Naming),
                Deed::Type(Typing::Line) => spelling = Some(Spelling::Telling),
                Deed::Tell(words) => tell = Some(words),
            }
        }
        (tell, spelling)
    }

    /// The list, when it is open.
    pub(super) fn list(&self, context: &ClientContext<'_>) -> Option<Vec<String>> {
        self.builder
            .is_open()
            .then(|| self.builder.lines(&around(context, self.here)))
    }

    /// Where the camera is, while the player builds at one.
    pub(super) fn pose(&self) -> Option<CameraPose> {
        self.flight.as_ref().map(|flight| flight.pose)
    }

    /// Draws what is held, what is aimed at and what is not up yet.
    pub(super) fn draw(
        &mut self,
        context: &mut ClientContext<'_>,
        eye: DVec3,
        elapsed_s: f64,
        site: &Site<'_>,
    ) {
        if self.has_failed {
            return;
        }
        let drawn = self.builder.drawn(&around(context, self.here));
        if let Err(error) = self.show(drawn, context, eye, elapsed_s, site) {
            self.has_failed = true;
            context.ports.telemetry.log(
                Severity::Error,
                "earth_viewer",
                &format!("what is being built is not drawn: {error}"),
            );
        }
    }

    fn show(
        &mut self,
        drawn: Vec<(Put, bool)>,
        context: &mut ClientContext<'_>,
        eye: DVec3,
        elapsed_s: f64,
        site: &Site<'_>,
    ) -> Result<(), RenderError> {
        let render = context.ports.render.as_mut();
        let place = |put: &Put| {
            let foot = Geodetic::from_degrees(put.at_deg.0, put.at_deg.1, 0.0);
            let height_m = (site.ground_m)(foot.latitude_rad, foot.longitude_rad)? + put.raised_m;
            Some(PlacedLandmark {
                name: String::new(),
                foot: Geodetic { height_m, ..foot },
                facing_rad: put.facing_deg.to_radians(),
                model: std::sync::Arc::default(),
                cleared: Vec::new(),
            })
        };
        let (people, things): (Vec<_>, Vec<_>) = drawn
            .into_iter()
            .partition(|(put, _)| matches!(put.content, Content::Person { .. }));

        let paints = match self.paints {
            Some(paints) => paints,
            None if things.is_empty() && self.builder.aimed().is_none() => {
                self.show_people(&people, context, eye, elapsed_s, &place);
                return Ok(());
            }
            None => {
                let paint = |alpha: f32| MaterialDesc {
                    base_color: [1.0, 1.0, 1.0, alpha],
                    alpha_blend: alpha < 1.0,
                    roughness: 0.8,
                    ..MaterialDesc::default()
                };
                let paints = [
                    render.create_material(paint(HELD_ALPHA))?,
                    render.create_material(paint(1.0))?,
                    render.create_material(MaterialDesc {
                        unlit: true,
                        ..paint(MARK_COLOR[3])
                    })?,
                ];
                *self.paints.insert(paints)
            }
        };
        // What looks the same stays, wherever it is.
        let mut before = std::mem::take(&mut self.ghosts);
        let alike =
            |a: &Put, b: &Put| a.content == b.content && a.sized == b.sized && a.color == b.color;
        for (put, is_held) in things {
            let Some(placed) = place(&put) else {
                continue;
            };
            let transform = placed.place(Vec3::ZERO, Quat::IDENTITY);
            let same = (before.iter())
                .position(|ghost| ghost.is_held == is_held && alike(&ghost.put, &put));
            if let Some(at) = same {
                let mut ghost = before.swap_remove(at);
                render.set_instance_transform(ghost.instance, transform)?;
                ghost.put = put;
                self.ghosts.push(ghost);
                continue;
            }
            let Some(model) = (self.builder.layout()).and_then(|layout| shape_of(layout, &put))
            else {
                continue;
            };
            let mesh = render.create_mesh(pieces_mesh(&model.pieces()))?;
            let paint = if is_held { paints[0] } else { paints[1] };
            let instance = render.spawn_instance(InstanceDesc::new(mesh, paint, transform))?;
            self.ghosts.push(Ghost {
                put,
                mesh,
                instance,
                is_held,
            });
        }
        for gone in before {
            render.despawn_instance(gone.instance)?;
            render.destroy_mesh(gone.mesh)?;
        }
        self.show_mark(context.ports.render.as_mut(), paints[2], &place)?;
        self.show_people(&people, context, eye, elapsed_s, &place);
        Ok(())
    }

    /// Marks what is aimed at.
    fn show_mark(
        &mut self,
        render: &mut dyn RenderPort,
        paint: MaterialHandle,
        place: &dyn Fn(&Put) -> Option<PlacedLandmark>,
    ) -> Result<(), RenderError> {
        let aimed = self.builder.aimed().filter(|_| self.flight.is_some());
        if self.mark.as_ref().map(|mark| &mark.0) == aimed {
            return Ok(());
        }
        let aimed = aimed.cloned();
        if let Some((_, mesh, instance)) = self.mark.take() {
            render.despawn_instance(instance)?;
            render.destroy_mesh(mesh)?;
        }
        let Some((put, placed)) = aimed.and_then(|put| {
            let placed = place(&put)?;
            Some((put, placed))
        }) else {
            return Ok(());
        };
        let model = (self.builder.layout()).and_then(|layout| shape_of(layout, &put));
        let (low, high) = match model {
            Some(model) => bounds_m(&model.pieces()),
            None => (
                Vec3::new(-0.35, 0.0, -0.35),
                Vec3::new(0.35, PERSON_M.y, 0.35),
            ),
        };
        let [red, green, blue, _] = MARK_COLOR;
        let piece = ow_assembly::Piece::block(
            (low + high) * 0.5,
            high - low + Vec3::splat(MARK_WIDER_M),
            [red, green, blue, 1.0],
        );
        let mesh = render.create_mesh(pieces_mesh(&[piece]))?;
        let transform = placed.place(Vec3::ZERO, Quat::IDENTITY);
        let instance = render.spawn_instance(InstanceDesc::new(mesh, paint, transform))?;
        self.mark = Some((put, mesh, instance));
        Ok(())
    }

    fn show_people(
        &mut self,
        people: &[(Put, bool)],
        context: &mut ClientContext<'_>,
        eye: DVec3,
        elapsed_s: f64,
        place: &dyn Fn(&Put) -> Option<PlacedLandmark>,
    ) {
        if people.is_empty() && self.people.drawn_count() == 0 {
            return;
        }
        let entities = people.iter().zip(1..).filter_map(|((put, _), number)| {
            let Content::Person { does, looks, .. } = &put.content else {
                return None;
            };
            let guise = guise_of(*looks);
            let [red, green, blue] = guise.top_color().unwrap_or([0.5; 3]);
            Some(ReplicatedEntity {
                id: NetId(number),
                transform: place(put)?.place(Vec3::ZERO, Quat::IDENTITY),
                appearance: Appearance::Figure {
                    kind: pose_of(*does),
                    size: Vec3::new(PERSON_M.x, PERSON_M.y * guise.height_share(), PERSON_M.z),
                    color: [red, green, blue, 1.0],
                    ground_drop: 0.0,
                    dents: Dents::NONE,
                },
                guise: Some(guise),
            })
        });
        let snapshot = Snapshot {
            tick: context.snapshot.tick,
            entities: entities.collect(),
        };
        self.people.look_from(Some(eye), elapsed_s);
        if let Err(error) = self.people.sync(&snapshot, context.ports.render.as_mut()) {
            context.ports.telemetry.log(
                Severity::Error,
                "earth_viewer",
                &format!("somebody of a place is not drawn: {error}"),
            );
        }
    }

    /// The words over the scene while the player builds: what is held or aimed at, and what
    /// the controls do.
    pub(super) fn widgets(
        &self,
        device: Device,
        keys: &KeyMap,
        viewport: Viewport,
        turn: &dyn Fn(&mut String),
    ) -> Vec<PlacedWidget> {
        if self.flight.is_none() {
            return Vec::new();
        }
        let (what, place) = self.builder.words();
        let mut lines = vec![place];
        if self.said.1 > 0.0 {
            lines.push(self.said.0.clone());
        } else if !what.is_empty() {
            lines.push(what);
        }
        if !self.is_quiet && self.said.1 <= 0.0 {
            let does = (self.builder.is_holding(), self.builder.aimed().is_some());
            lines.extend(help(device, keys, does, self.builder.is_somebody()));
        }
        for line in &mut lines {
            turn(line);
        }
        let (anchor, offset_px) = if device == Device::Touch {
            // The buttons are at the right.
            let wide_px = viewport.width_px as f32 / viewport.scale_factor.max(0.1);
            let room_px = wide_px * TOUCH_WORDS_SHARE;
            lines = lines
                .iter()
                .flat_map(|line| broken(line, room_px))
                .collect();
            (Anchor::TopLeft, [WORDS_IN_PX, WORDS_IN_PX])
        } else {
            // They are broken to the window, over the credits, with what else is there.
            (Anchor::BottomCenter, [0.0, -WORDS_UP_PX])
        };
        let text = lines.join("\n");
        let mut widgets = vec![PlacedWidget {
            anchor,
            offset_px,
            widget: Widget::Text {
                text,
                size_px: WORDS_PX,
                color: [1.0, 1.0, 1.0, 1.0],
            },
        }];
        if device != Device::Keyboard {
            // What is aimed at is in the middle.
            widgets.push(PlacedWidget {
                anchor: Anchor::Center,
                offset_px: [-5.0, -11.0],
                widget: Widget::Text {
                    text: "+".to_owned(),
                    size_px: 20.0,
                    color: [1.0, 1.0, 1.0, 0.9],
                },
            });
        }
        widgets
    }
}

/// What the controls do while something is held or aimed at, or neither, and whether that is
/// somebody.
fn help(
    device: Device,
    keys: &KeyMap,
    (holds, has_aim): (bool, bool),
    somebody: bool,
) -> Vec<String> {
    match device {
        Device::Keyboard => {
            let on = |key: Key| keys.key_for(key).words().to_owned();
            if holds {
                vec![
                    format!(
                        "Click puts it down, {} puts it back, {} takes it away",
                        on(Key::C),
                        on(Key::V)
                    ),
                    format!(
                        "{} and {} turn it, {} and {} raise and lower it",
                        on(Key::X),
                        on(Key::R),
                        on(Key::I),
                        on(Key::B)
                    ),
                    if somebody {
                        format!("{} takes a step back", on(Key::Z))
                    } else {
                        format!(
                            "{} and {} make it smaller and larger, {} gives it a colour",
                            on(Key::Comma),
                            on(Key::Period),
                            on(Key::G)
                        )
                    },
                ]
            } else if has_aim {
                vec![
                    if somebody {
                        format!(
                            "Click takes them, {} makes another, {} is for their name and words",
                            on(Key::V),
                            on(Key::G)
                        )
                    } else {
                        format!(
                            "Click takes it, {} makes another, {} gives it a colour",
                            on(Key::V),
                            on(Key::G)
                        )
                    },
                    format!("{} for things to put down", on(Key::F)),
                ]
            } else {
                vec![
                    format!(
                        "{} for things to put down, {} for the menu, {} hides this",
                        on(Key::F),
                        on(Key::Escape),
                        on(Key::H)
                    ),
                    format!(
                        "{}, {}, {}, {} move, {} and {} go up and down, drag to look",
                        on(Key::W),
                        on(Key::A),
                        on(Key::S),
                        on(Key::D),
                        on(Key::E),
                        on(Key::Q)
                    ),
                ]
            }
        }
        Device::Gamepad => {
            if holds {
                vec![
                    "A puts it down, B puts it back, the right stick takes it away".to_owned(),
                    "The triggers turn it, D-pad up and down raise and lower it".to_owned(),
                    "D-pad left and right make it smaller and larger, RB gives it a colour"
                        .to_owned(),
                ]
            } else if has_aim {
                vec![
                    "A takes it, the right stick makes another, RB changes it".to_owned(),
                    "Y for things to put down".to_owned(),
                ]
            } else {
                vec![
                    "Y for things to put down, Start for the menu".to_owned(),
                    "X and LB go up and down, Select takes a step back".to_owned(),
                ]
            }
        }
        Device::Touch => {
            if holds {
                vec!["Tap where it is to go".to_owned()]
            } else {
                vec!["Tap something of the place to take it".to_owned()]
            }
        }
    }
}

/// The lowest corner and the highest of the boxes round some pieces.
fn bounds_m(pieces: &[ow_assembly::Piece]) -> (Vec3, Vec3) {
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = Vec3::splat(f32::NEG_INFINITY);
    for piece in pieces {
        let half = piece.size * 0.5;
        for corner in 0..8_u8 {
            let side = |bit: u8, half: f32| if corner & bit == 0 { -half } else { half };
            let at = Vec3::new(side(1, half.x), side(2, half.y), side(4, half.z));
            let at = piece.center + piece.rotation.rotate(at);
            low = low.min(at);
            high = high.max(at);
        }
    }
    if pieces.is_empty() {
        return (Vec3::ZERO, Vec3::ZERO);
    }
    (low, high)
}

/// A line in as many as it takes to fit so many pixels.
fn broken(line: &str, room_px: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in line.split(' ') {
        let Some(last) = lines.last_mut() else {
            continue;
        };
        let longer = if last.is_empty() {
            word.to_owned()
        } else {
            format!("{last} {word}")
        };
        if last.is_empty() || text_width_px(&longer, WORDS_PX) <= room_px {
            *last = longer;
        } else {
            lines.push(word.to_owned());
        }
    }
    lines
}

/// Every line that says what the controls do, for the books of phrases to be held against.
#[cfg(test)]
pub(crate) fn builder_words() -> Vec<String> {
    let keys = KeyMap::default();
    let mut lines = Vec::new();
    for device in [Device::Keyboard, Device::Gamepad, Device::Touch] {
        for (holds, has_aim) in [(true, false), (false, true), (false, false)] {
            for somebody in [false, true] {
                lines.extend(help(device, &keys, (holds, has_aim), somebody));
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests;
