//! The words, lists and marks over the picture, as one frame of them.

use super::*;
use crate::earth::hints::map_help;
use crate::earth::pins::clear_of_told;
use ow_world::View;
impl EarthViewer {
    /// Leaves one line of the credits once they have stood over the play for long enough. In
    /// the menu, over the bare globe and in pictures all of them are always there.
    fn fold_credits(&mut self, context: &ClientContext<'_>) {
        let asks = self.menu.as_ref().is_some_and(Menu::shows_credits);
        self.credits_aside &= !asks;
        if self.play.is_none() || self.menu.is_some() {
            return;
        }
        self.credits_folded = self.credits_stood_s >= CREDITS_STAND_S;
        if !self.credits_folded && self.credits(context.viewport).is_some() {
            self.credits_stood_s += context.elapsed_seconds;
        }
    }

    /// All that is written over the picture now. `height_m` is how high the camera is and
    /// `ground` how high the ground under it, in metres.
    pub(super) fn interface_now(
        &mut self,
        context: &mut ClientContext<'_>,
        view: &View,
        height_m: f64,
        ground: Option<f64>,
    ) -> UiFrame {
        if let Some(play) = &mut self.play {
            let most_px = if is_small_upright(context.viewport) {
                crate::play::MAP_UPRIGHT_PX
            } else {
                u32::MAX
            };
            let text_scale = context.settings.text_scale(context.viewport);
            play.hud.fit(text_scale, most_px);
            play.hud.set_easy_colors(context.settings.easy_colors);
            play.hud.set_past(self.studio.is_showing() || self.map_on);
            self.map_help = map_help(context.device, &|key| context.name_of(key));
            play.controls
                .know_arabic(context.settings.language == crate::settings::Language::Arabic);
            play.hud.set_crowded(Hud::is_crowded(
                !context.on_screen.is_empty(),
                context.viewport,
                text_scale,
            ));
        }
        self.credits_aside = false;
        self.credits_folded = false;
        let picturing = self.play.as_ref().and_then(|play| play.photo.as_ref());
        self.interpreter
            .speak(context.settings.language, &context.settings.books);
        if let Some(photo) = picturing {
            let place = self.camera.pose().position;
            let hour = context.status.map_or(0.0, |status| {
                Hud::hour(status, place.longitude_rad.to_degrees()) + photo.hours
            });
            let mut widgets: Vec<PlacedWidget> =
                self.credits(context.viewport).into_iter().collect();
            widgets.extend(photo.widgets(
                hour,
                context.world_can_wait(),
                context.device,
                &context.settings.keys,
            ));
            if !photo.is_taking() {
                widgets.extend_from_slice(context.on_screen);
            }
            self.interpreter.reword(widgets.iter_mut());
            self.break_words(&mut widgets, context.viewport);
            context.leave_room_below(self.credits_px(context.viewport));
            UiFrame {
                widgets,
                ..UiFrame::default()
            }
        } else if self.builder.is_flying()
            && !self.builder.is_up()
            && !self.map_on
            && self.menu.is_none()
            && !(self.play.as_ref()).is_some_and(|play| play.controls.is_typing())
        {
            let mut widgets: Vec<PlacedWidget> =
                self.credits(context.viewport).into_iter().collect();
            widgets.extend(self.builder.widgets(
                context.device,
                &context.settings.keys,
                context.viewport,
                &|line| self.interpreter.turn(line),
            ));
            widgets.extend_from_slice(context.on_screen);
            self.interpreter.reword(widgets.iter_mut());
            self.break_words(&mut widgets, context.viewport);
            context.leave_room_below(self.credits_px(context.viewport));
            UiFrame {
                widgets,
                ..UiFrame::default()
            }
        } else if self.studio.is_bare() {
            let mut widgets: Vec<PlacedWidget> =
                self.credits(context.viewport).into_iter().collect();
            widgets.extend(self.studio.bare_widgets(context));
            self.interpreter.reword(widgets.iter_mut());
            self.break_words(&mut widgets, context.viewport);
            context.leave_room_below(self.credits_px(context.viewport));
            UiFrame {
                widgets,
                ..UiFrame::default()
            }
        } else {
            self.units = context.settings.units;
            let text_scale = context.settings.text_scale(context.viewport);
            // The settings are drawn like any other list, in place of one.
            let list = match &self.menu {
                Some(menu) => Some(menu.lines(context.settings)),
                None => self
                    .runs
                    .list(context)
                    .or_else(|| self.maker.list(context))
                    .or_else(|| self.builder.list(context))
                    .or_else(|| self.inspector.list())
                    .or_else(|| self.studio.list(context))
                    .or_else(|| self.friends.list(context))
                    .or_else(|| self.survey.is_open().then(|| self.survey.lines(&self.pins)))
                    .or_else(|| self.roam.almanac().filter(|_| self.play.is_none()))
                    .or_else(|| {
                        let play = self.play.as_ref()?;
                        play.controls.typing()?;
                        Some(self.seek.lines(context.device == Device::Keyboard))
                    }),
            };
            let settings = list.map(|mut lines| {
                if let Some(line) = context.at_line.and_then(|line| lines.get_mut(line)) {
                    line.insert_str(0, "> ");
                }
                if let Some(line) = lines.get_mut(1).filter(|_| context.device == Device::Touch)
                    && line == BY_NUMBER
                {
                    TAP_ONE.clone_into(line);
                }
                for line in &mut lines {
                    self.interpreter.turn(line);
                }
                lines
            });
            let first_step = self.welcome.told(context);
            if let Some(told) = &first_step {
                context.show_task(told);
            }
            // The button for it is there only while it is of use.
            let on_screen = (context.device == Device::Touch).then(|| "Hold".to_owned());
            let inspect_key = context.name_of(Key::Backquote).or(on_screen);
            let set_aside = context
                .status
                .zip(settings.as_ref())
                .map(|(status, lines)| PlayerStatus {
                    panel: lines.clone(),
                    prompt: String::new(),
                    ..status.clone()
                })
                .or_else(|| self.runs.told(context))
                .or_else(|| {
                    let typed = (self.play.as_ref()).and_then(|play| play.controls.commanding());
                    let told = self.inspector.told(
                        context.status?,
                        typed,
                        inspect_key.as_deref(),
                        context.device != Device::Keyboard,
                    );
                    told.map(|mut status| {
                        for line in &mut status.panel {
                            self.interpreter.turn(line);
                        }
                        status
                    })
                })
                .or(first_step);
            let list_open = settings.is_some()
                || context
                    .status
                    .is_some_and(|status| !status.panel.is_empty());
            // So does the board of letters, which they would show through.
            let is_spelling =
                (self.play.as_ref()).is_some_and(|play| play.controls.spelling().is_some());
            self.credits_aside = (list_open || is_spelling)
                && Hud::is_crowded(!context.on_screen.is_empty(), context.viewport, text_scale);
            self.fold_credits(context);
            if let Some(play) = &mut self.play
                && (context.status).is_some_and(|told| told.activity == PlayerActivity::Driving)
            {
                let names = context.names_that_differ([Key::Comma, Key::Period]);
                play.sound.call_dial_keys(names);
            }
            let (mut widgets, mut own) = self.interface(
                view,
                context.viewport,
                height_m - ground.unwrap_or(0.0),
                set_aside.as_ref().or(context.status),
                context.session,
                context.snapshot,
            );
            let is_listing = self.survey.is_open() || self.roam.is_busy() || self.menu.is_some();
            if self.play.is_none() && is_listing {
                // Names would stand among the lines of a list.
                let clear_px = LIST_WIDE_PX * text_scale;
                widgets.retain(|name| covers(name).is_none_or(|[left, ..]| left > clear_px));
            }
            if self.play.is_none()
                && let Some(lines) = settings.or_else(|| self.roam_list())
            {
                let mut hud = Hud::new();
                hud.set_crowded(Hud::is_crowded(
                    !context.on_screen.is_empty(),
                    context.viewport,
                    text_scale,
                ));
                own.extend(hud.list_widgets(&lines));
            }
            Hud::enlarge(&mut own, text_scale);
            let credits_px = self.credits_px(context.viewport);
            context.leave_room_below(credits_px);
            Hud::clear_credits(&mut own, credits_px, text_scale);
            let logical = context.viewport.scale_factor.max(0.1);
            let room_px = [context.viewport.width_px, context.viewport.height_px];
            let [wide_px, high_px] = room_px.map(|side| side as f32 / logical);
            let mirrored = context.settings.touch.left_handed.then_some(wide_px);
            let buttons = taken_by(context.on_screen, mirrored);
            if let Some(play) = &self.play {
                let list_lines = set_aside
                    .as_ref()
                    .or(context.status)
                    .map_or(0, |status| status.panel.len());
                if !context.on_screen.is_empty() {
                    Hud::fit_phone(&mut own, wide_px, list_lines > 0);
                }
                // The board of letters leaves the top as it is.
                let beside: &[[f32; 4]] = if is_spelling { &[] } else { &buttons };
                play.hud
                    .fit_task(&mut own, wide_px, text_scale, list_lines, beside);
            }
            Hud::fit_lines(&mut own, (wide_px, high_px));
            Hud::clear_bars(&mut own, wide_px, text_scale);
            if is_spelling && !context.on_screen.is_empty() {
                let board_px = taken_by(context.on_screen, None)
                    .iter()
                    .map(|[_, top, ..]| *top)
                    .fold(high_px, f32::min);
                Hud::leave_to_board(&mut own, board_px);
            }
            if context.on_screen.is_empty() {
                Hud::break_lines(&mut own, (wide_px, high_px));
                Hud::clear_task(&mut own, wide_px);
            } else {
                // First what is at the sides, which what is in the middle keeps clear of.
                if !is_spelling {
                    Hud::clear_left(&mut own, &buttons, list_open);
                }
                Hud::clear_task(&mut own, wide_px);
                Hud::clear_top_buttons(&mut own, &buttons, wide_px);
                Hud::clear_buttons(&mut own, &buttons, (wide_px, high_px), text_scale);
            }
            Hud::clear_talk(&mut own, wide_px);
            // On a touch screen it goes by the hand, for the buttons are in the way.
            let turned_round = if context.on_screen.is_empty() {
                context.settings.language.is_from_the_right()
            } else {
                context.settings.touch.left_handed
            };
            if turned_round {
                Hud::mirror(&mut own, text_scale - 1.0);
            }
            let told = own.iter().chain(context.on_screen);
            clear_of_told(&mut widgets, told, (wide_px, high_px));
            widgets.append(&mut own);
            widgets.extend(self.inspector.widget());
            widgets.extend(self.over_the_middle(
                context.status,
                context.settings.steady,
                view,
                (high_px, text_scale),
            ));
            let mut interface = UiFrame {
                widgets,
                enlarged: text_scale - 1.0,
                backing: if context.settings.contrast {
                    TEXT_BACKING
                } else {
                    TEXT_SHADE
                },
            };
            interface.widgets.extend(self.studio.beside(context));
            self.show_speed(context, &mut interface.widgets);
            interface.widgets.extend_from_slice(context.on_screen);
            interface
        }
    }
}
