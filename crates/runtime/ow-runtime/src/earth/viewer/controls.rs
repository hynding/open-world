//! Who has the keys in a frame, and where the camera goes: the first half of what the viewer does
//! for each.

use super::*;
use crate::earth::camera::FOV_Y_RAD;

impl EarthViewer {
    /// Lets each page that is open take its keys, and answers whether the keys are taken.
    pub(super) fn step_pages(&mut self, context: &mut ClientContext<'_>) -> bool {
        // While a name is being typed the keys spell it.
        let typing = self.play.as_ref().map_or(self.roam.is_busy(), |play| {
            play.controls.is_typing() || play.photo.is_some()
        });
        let spelling = typing;
        // Nor while they are for the camera that a place is built at.
        let typing = typing || self.builder.is_flying();
        // Neither do the settings open over a run that is watched.
        let is_busy = typing
            || self.runs.is_up()
            || self.maker.is_up()
            || self.builder.is_up()
            || self.friends.is_up()
            || self.studio.is_up()
            || self.inspector.is_up()
            || self.survey.is_open();
        let typing = self.step_menu(context, is_busy) || typing;
        if self.play.is_some() {
            let others = self.runs.is_up()
                || self.maker.is_up()
                || self.builder.is_up()
                || self.inspector.is_up()
                || self.friends.is_up();
            self.step_studio(context, typing || others);
        }
        // What they follow is the present.
        if self.play.is_some() && !(self.studio.is_up() || context.is_another_moment()) {
            let busy = spelling
                || self.menu.is_some()
                || self.runs.is_up()
                || self.maker.is_up()
                || self.inspector.is_up()
                || self.friends.is_up();
            self.step_places(context, busy);
            let typing = typing || self.builder.has_keys() || self.inspector.is_up();
            self.step_challenges(context, typing || self.friends.is_up());
            self.step_friends(
                context,
                typing || self.runs.has_keys() || self.maker.has_keys(),
            );
            let others = self.runs.has_keys()
                || self.maker.has_keys()
                || self.friends.has_keys()
                || self.studio.has_keys();
            self.step_inspector(context, typing && !self.inspector.is_up() || others);
            if self.runs.is_watching() && self.map_on {
                self.set_map(false);
            }
        }
        let typing = typing || self.has_layer_keys();
        // Whoever goes back to a saved game while they look at the world from outside is in
        // it without having stepped in.
        if self.play.is_none() && context.door() == DoorStands::Inside && context.status.is_some() {
            let heading_rad = self.camera.pose().heading_rad;
            self.begin_play(context, heading_rad);
            if let Some(play) = &mut self.play {
                play.notice = (context.session.notice.clone(), NOTICE_S);
            }
        }
        self.step_welcome(context);
        let list_open = self.play.is_some()
            && context
                .status
                .is_some_and(|status| !status.panel.is_empty());
        if Self::pressed(context.input, Key::Tab)
            && self.config.tour.is_some()
            && self.play.is_none()
        {
            self.touring = !self.touring;
        }
        if Self::pressed(context.input, Key::M) && !typing {
            self.set_map(!self.map_on);
        }
        if Self::pressed(context.input, Key::L) && !typing {
            self.labels_on = !self.labels_on;
        }
        if Self::pressed(context.input, Key::Semicolon) && !typing && self.play.is_some() {
            self.closer.turn();
        }
        self.closer.step(context.real_seconds);
        let typing = self.step_survey(context, typing) || typing;
        self.step_pins(context, typing);
        if Self::pressed(context.input, Key::Z) && !typing && !list_open {
            self.leave_world(context);
        }
        if !context.session.board.is_empty()
            && self.menu.is_none()
            && let Some(number) = context.input.iter().find_map(|event| match event {
                InputEvent::Key { key, pressed: true } => crate::play::digit(*key),
                _ => None,
            })
        {
            context.choose_server(usize::from(number));
        }
        typing
    }

    /// Takes the camera along: on a tour, with the player, over the map, or as it is steered.
    /// `ground` is the height of the ground under it, in metres.
    pub(super) fn move_camera(
        &mut self,
        context: &mut ClientContext<'_>,
        typing: bool,
        ground: Option<f64>,
    ) {
        let tour_pose = self
            .config
            .tour
            .as_ref()
            .filter(|_| self.touring)
            .and_then(|tour| tour.pose_at(self.tour_seconds));
        if let Some(pose) = tour_pose {
            if context.elapsed_seconds.is_finite() {
                self.tour_seconds += context.elapsed_seconds.max(0.0);
            }
            self.camera.set_pose(pose);
            if let Some(ground) = ground {
                self.camera.keep_above(ground);
            }
        } else if self.play.is_some() && self.roam.is_flying() {
            // On the way to where the player has just stepped in.
            let sight = Sight {
                viewport: context.viewport,
                ground_m: &|latitude, longitude| {
                    self.terrain.as_ref()?.ground_height_m(latitude, longitude)
                },
                is_map: false,
            };
            self.roam
                .go_on(context.elapsed_seconds, &mut self.camera, &sight);
        } else if self.play.is_some() {
            // Until the server has put the player in the world the camera
            // waits where it started.
            if let Some(play) = &mut self.play {
                // Before the first sound is made, so that none is made here.
                play.sound.make_beside(context.ports, &mut self.inbox);
                Fineness::make_beside(context.ports.task.as_mut());
            }
            self.advance_play(context);
            self.watch_run(context.elapsed_seconds);
            self.watch_moment(context);
        } else if self.map_on {
            let left = self.step_roam(context, typing);
            self.advance_map(context, &left, ground);
        } else {
            // Only a press or a scroll is the player taking the controls; a
            // pointer passing over the window, or a key released as the
            // window opens, is not.
            let steered = context.input.iter().any(|event| {
                matches!(
                    event,
                    InputEvent::Key { pressed: true, .. }
                        | InputEvent::PointerButton { pressed: true, .. }
                        | InputEvent::Scroll { .. }
                        | InputEvent::Pinch { .. }
                )
            }) || context.steering != crate::Steering::default();
            // The ground height read this frame comes from the tiles of the
            // frame before, so hold on for a few frames after the view has
            // loaded to pick up the finest ground.
            let loaded = self
                .settled_at
                .is_some_and(|frame| self.frames > frame + FRAMES_HELD_AFTER_LOADING);
            if steered || loaded {
                self.holding_start_height = false;
            }
            let left = self.step_roam(context, typing);
            if self.roam.is_flying() {
                self.holding_start_height = false;
            }
            if self.holding_start_height {
                let mut pose = self.camera.pose();
                pose.position.height_m = self.config.start.position.height_m;
                self.camera.set_pose(pose);
            }
            if self.menu.is_none() {
                self.camera.apply_input(&left);
                self.camera.steer(context.steering);
            }
            self.camera.advance(context.elapsed_seconds, ground);
        }
    }

    /// How wide the camera sees: as a picture is framed, through a scope, or as is chosen.
    pub(super) fn set_lens(&mut self, context: &mut ClientContext<'_>) {
        if self.play.as_ref().is_none_or(|play| play.photo.is_none()) {
            let chosen = context.settings.view_deg;
            let chosen_rad = (chosen != Settings::default().view_deg)
                .then(|| (f64::from(chosen).to_radians(), 0.0));
            let is_scope = self.scope.1 && self.play.is_some();
            let usual_rad = chosen_rad.map_or(FOV_Y_RAD, |(lens_rad, _)| lens_rad);
            let closer = self.closer.lens_rad(usual_rad);
            let of_shot = self.studio.lens_rad().map(|lens_rad| (lens_rad, 0.0));
            self.camera.set_lens(
                of_shot
                    .or(is_scope.then_some((SCOPE_LENS_RAD, 0.0)))
                    .or(closer.map(|lens_rad| (lens_rad, 0.0)))
                    .or(chosen_rad),
            );
        }
    }

    /// Takes the pointer while the player looks about with it, and shows the hints.
    pub(super) fn take_pointer(&mut self, context: &mut ClientContext<'_>) {
        let points = self.map_on
            || self.menu.is_some()
            || self.has_layer_keys()
            || !context.session.board.is_empty()
            || context
                .status
                .is_some_and(|status| !status.panel.is_empty());
        if let Some(play) = &mut self.play {
            let free = context.settings.mouse_looks
                && context.device == Device::Keyboard
                && !points
                && !play.controls.is_typing()
                && play.photo.is_none();
            play.controls.free_pointer(free);
            if self.hints.is_past(&play.notice.0, context.status) {
                play.notice = (String::new(), 0.0);
            }
            let is_shown_how = self.welcome.is_guiding(context)
                && context
                    .status
                    .is_some_and(|status| self.welcome.shows_how(context, status.activity));
            let quiet = play.notice.1 > 0.0 || play.guide.is_some() || points || is_shown_how;
            let wide_px = context.viewport.width_px as f32 / context.viewport.scale_factor.max(0.1);
            let interpreter = &self.interpreter;
            self.hints.step(context, quiet, &|line| {
                let mut line = line.to_owned();
                interpreter.turn(&mut line);
                Hud::told_fits(&line, wide_px)
            });
        }
        let looking = match &self.play {
            Some(play) => play
                .photo
                .as_ref()
                .map(Photo::is_looking)
                .or(self.builder.is_looking())
                .or(self.runs.is_looking())
                .or(self.studio.is_looking())
                .unwrap_or(play.controls.is_looking()),
            None => self.camera.is_looking(),
        };
        if looking != self.pointer_captured {
            self.pointer_captured = looking;
            context
                .ports
                .platform
                .set_pointer_captured(self.pointer_captured);
        }
    }
}
