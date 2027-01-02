//! Looking at one thing of the world while it goes on, changing it, and the lines of the
//! console, as the viewer shows them.
//!
//! The server finds what is looked at and says what may be changed: this passes on where the
//! player looks and what they choose or type. Nothing is asked, sent or drawn while it is shut.

use crate::Device;
use crate::{ClientContext, Spelling};
use ow_inspect::{Command, Readout};
use ow_math::{DVec3, Vec3};
use ow_port_net::Delivery;
use ow_port_platform::{InputEvent, Key};
use ow_port_telemetry::Severity;
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use ow_session::{Inspection, Offered, PlayerStatus, Shown};
use std::collections::VecDeque;

/// How often the server is told where the player looks at most, in seconds.
const LOOK_EVERY_S: f64 = 0.2;
/// How long the view rests before that is passed on to a world that stands still, which goes
/// on for a tick to answer, in seconds.
const RESTS_S: f64 = 0.25;
/// How far the eyes have to go, in metres, or the view to turn, as the length between two
/// directions, for it to be somewhere else.
const MOVED_M: f64 = 0.05;
const TURNED: f32 = 0.002;
/// How many of the changes stand on a page: with what is told over them and the other choices
/// under them they fit a phone.
const CHANGES_A_PAGE: usize = 5;
/// The numbers of the other choices.
const MORE: u8 = 6;
const TYPE: u8 = 7;
const ELSEWHERE: u8 = 8;
const CLOSE: u8 = 0;
/// How many lines of an answer are shown where there is no list.
const SAID_LINES: usize = 10;
/// How many of them are shown in a list.
const READ_LINES: usize = 7;
/// How many reasons and lines of facts are shown, with a list under them and without.
const WHY_LINES: (usize, usize) = (1, 4);
const FACT_LINES: (usize, usize) = (0, 4);
/// How many letters fit a line of facts.
const FACT_LETTERS: usize = 46;
/// How many commands are named that the line may become.
const HINTS: usize = 4;
/// The size of the mark in the middle of the view, in logical pixels.
const MARK_PX: f32 = 22.0;
/// How many frames the time of one is taken over.
const FRAMES_TIMED: usize = 120;
/// What is said where nothing is looked at.
const TITLE: &str = "Look at and change things";
const NOTHING: &str = "There is nothing to tell of";

/// What the inspector is at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Stage {
    /// Shut.
    #[default]
    Shut,
    /// What the view rests on is told of, while the player goes about as ever.
    Looking,
    /// One thing is held on to, and what to change about it is chosen.
    Choosing,
    /// A line is being typed.
    Typing,
}

/// How a world of the player's own goes, where they asked for that.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Goes {
    stands: bool,
    times: Option<f64>,
}

/// Something that may be used up on this device, and how much is.
pub(super) struct Budget {
    /// What it is called where it is changed.
    pub(super) name: &'static str,
    /// What is used of it and what it is, in words.
    pub(super) told: String,
}

/// The inspector and the console of one player.
#[derive(Debug, Default)]
pub(super) struct InspectLayer {
    stage: Stage,
    /// Whether the keys were for this in this frame.
    has_keys: bool,
    shown: Shown,
    /// What was answered last.
    said: Vec<String>,
    /// For each line that was sent and not answered yet, whether the answer is for the player.
    asked: VecDeque<bool>,
    /// What this device has to say before the server's answer to the same line.
    ahead: Vec<String>,
    /// Where the server was last told that the player looks, and for how long.
    looks: Option<(DVec3, Vec3)>,
    since_s: f64,
    /// Where they looked in the frame before, and for how long they have.
    rests: (Option<(DVec3, Vec3)>, f64),
    page: usize,
    /// Whether the answer to a line stands in the list: where letters are chosen on the
    /// screen, they lie over what is told.
    reads: bool,
    goes: Goes,
    /// What of this device is to be changed: its name and how much.
    budget: Option<(String, f64)>,
    frames_s: VecDeque<f64>,
}

/// Whether two ways to look are the same.
fn is_same(one: Option<(DVec3, Vec3)>, other: (DVec3, Vec3)) -> bool {
    one.is_some_and(|(eye, along)| {
        eye.distance(other.0) < MOVED_M && (along - other.1).length() < TURNED
    })
}

/// Facts put together on as few lines as they fit.
fn fact_lines(readout: &Readout) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for fact in &readout.facts {
        let words = format!("{}: {}", fact.name, fact.value);
        match lines.last_mut() {
            Some(line) if line.len() + words.len() + 2 <= FACT_LETTERS => {
                line.push_str(", ");
                line.push_str(&words);
            }
            _ => lines.push(words),
        }
    }
    lines
}

fn is_pressed(input: &[InputEvent], wanted: Key) -> bool {
    (input.iter())
        .any(|event| matches!(event, InputEvent::Key { key, pressed: true } if *key == wanted))
}

impl InspectLayer {
    /// Whether the keys were for this in this frame.
    pub(super) fn has_keys(&self) -> bool {
        self.has_keys
    }

    /// Whether its list is open.
    pub(super) fn is_up(&self) -> bool {
        self.stage == Stage::Choosing
    }

    /// Whether the line that is typed is for the console.
    pub(super) fn awaits_line(&self) -> bool {
        self.stage == Stage::Typing
    }

    /// What to frame.
    pub(super) fn mark(&self) -> Option<Offered> {
        (self.stage != Stage::Shut)
            .then_some(self.shown.mark)
            .flatten()
    }

    /// What of this device is to be changed, once: its name and how much it is to be.
    pub(super) fn take_budget(&mut self) -> Option<(String, f64)> {
        self.budget.take()
    }

    /// Tells of the budgets of this device.
    pub(super) fn tell_budgets(&mut self, budgets: Vec<Budget>) {
        self.said = budgets
            .into_iter()
            .map(|it| format!("{}: {}", it.name, it.told))
            .collect();
        let took = self.frames_s.iter().sum::<f64>() / self.frames_s.len().max(1) as f64;
        let longest = self.frames_s.iter().copied().fold(0.0, f64::max);
        self.said.push(format!(
            "a frame takes {:.1} ms, the longest of the last took {:.1}",
            took * 1000.0,
            longest * 1000.0
        ));
    }

    fn send(&mut self, line: &str, is_for_player: bool, context: &mut ClientContext<'_>) {
        let ask = Inspection::Line(line.to_owned());
        match context
            .ports
            .net
            .broadcast(Delivery::ReliableOrdered, ask.encode())
        {
            Ok(()) => {
                self.asked.push_back(is_for_player);
                self.nudge(context);
            }
            Err(error) => self.said = vec![format!("The server was not reached: {error}")],
        }
    }

    /// A world that stands still goes on for a tick to answer.
    fn nudge(&self, context: &mut ClientContext<'_>) {
        if self.goes.stands {
            context.have_it_step(1);
        }
    }

    fn shut(&mut self, context: &mut ClientContext<'_>) {
        // What does not get through is forgotten with the player when they leave.
        let close = Inspection::Close.encode();
        let _ = (context.ports.net).broadcast(Delivery::ReliableOrdered, close);
        self.nudge(context);
        self.stage = Stage::Shut;
        self.shown = Shown::default();
        self.said.clear();
        self.ahead.clear();
        self.looks = None;
        self.frames_s.clear();
    }

    /// Holds on to what is looked at and lists what may be changed about it.
    fn choose(&mut self, context: &mut ClientContext<'_>) {
        if self.shown.readout.is_some() && !self.shown.is_kept {
            self.send("keep", false, context);
        }
        self.page = 0;
        self.reads = false;
        self.stage = Stage::Choosing;
    }

    /// Whether the list is that of an answer.
    fn is_read(&self) -> bool {
        self.reads && self.said.len() > 1
    }

    /// Lets go of it and looks about again.
    fn look_about(&mut self, context: &mut ClientContext<'_>) {
        self.send("leave", false, context);
        self.said.clear();
        self.stage = Stage::Looking;
    }

    /// Takes what the player typed. Returns what they are to type next.
    pub(super) fn typed(
        &mut self,
        line: &str,
        context: &mut ClientContext<'_>,
    ) -> Option<Spelling> {
        let line = line.trim();
        if line.is_empty() {
            self.stage = Stage::Choosing;
            self.page = 0;
            self.reads = false;
            return None;
        }
        self.ahead.clear();
        self.reads = context.device != Device::Keyboard;
        match Command::parse(line) {
            Err(why) => {
                log(context, &format!("answered: {why}"));
                self.said = vec![why];
            }
            Ok(command) => self.follow(line, &command, context),
        }
        if self.reads {
            (self.stage, self.page) = (Stage::Choosing, 0);
            return None;
        }
        Some(Spelling::Commanding)
    }

    /// Does what this device can do by itself, and passes on the rest.
    fn follow(&mut self, line: &str, command: &Command, context: &mut ClientContext<'_>) {
        let is_own = context.world_can_wait();
        let said = match command {
            Command::Clear => String::new(),
            Command::Hold | Command::Run | Command::Step(_) | Command::Pace(_) if !is_own => {
                "Only a world of your own can be held, on the device it runs on".to_owned()
            }
            Command::Hold => {
                self.goes.stands = true;
                "The world stands still. Type run to have it go on, or step".to_owned()
            }
            Command::Run => {
                self.goes = Goes::default();
                "The world goes on as it did".to_owned()
            }
            Command::Step(ticks) => {
                self.goes.stands = true;
                context.have_it_step(*ticks);
                format!("It goes on for {ticks} ticks and stands still")
            }
            Command::Pace(times) => {
                self.goes = Goes {
                    stands: false,
                    times: Some(*times),
                };
                format!("The world goes {times} times as fast")
            }
            Command::Budget(None) => {
                self.budget = Some((String::new(), 0.0));
                return;
            }
            Command::Budget(Some((name, much))) => {
                self.budget = Some((name.clone(), *much));
                return;
            }
            Command::Ports => {
                self.ahead = adapters(context);
                self.send(line, true, context);
                return;
            }
            _ => {
                self.send(line, true, context);
                return;
            }
        };
        if !said.is_empty() {
            log(context, &format!("answered: {said}"));
        }
        self.said = (!said.is_empty()).then_some(said).into_iter().collect();
    }

    /// Follows where the player looks, and takes the keys that are for this. `busy` is whether
    /// the keys are for something else; `view` is where the eyes are, in Earth-centred metres,
    /// and which way they look. Returns what the player is to type.
    pub(super) fn step(
        &mut self,
        context: &mut ClientContext<'_>,
        busy: bool,
        view: (DVec3, Vec3),
    ) -> Option<Spelling> {
        self.has_keys = false;
        if self.goes != Goes::default() {
            context.have_world_go(self.goes.stands, self.goes.times);
        }
        let toggled = !busy && is_pressed(context.input, Key::Backquote);
        if self.stage == Stage::Shut {
            if toggled {
                self.stage = Stage::Looking;
            }
            return None;
        }
        self.hear(context);
        if self.frames_s.len() >= FRAMES_TIMED {
            self.frames_s.pop_front();
        }
        self.frames_s.push_back(context.real_seconds);
        self.look(view, context);

        let mut spelling = None;
        if self.stage == Stage::Looking {
            context.show_inspecting();
        }
        match self.stage {
            Stage::Looking if toggled => {
                self.has_keys = true;
                self.choose(context);
            }
            Stage::Choosing => {
                self.has_keys = true;
                spelling = self.take_choice(context);
            }
            _ => {}
        }
        if self.stage == Stage::Choosing {
            context.show_list(&self.lines());
            context.go_on();
        }
        spelling
    }

    /// Takes what the server says.
    fn hear(&mut self, context: &mut ClientContext<'_>) {
        for news in context.inspect_news {
            match news {
                Inspection::Shown(shown) => {
                    let title = |it: &Shown| it.readout.as_ref().map(|it| it.title.clone());
                    if title(&self.shown) != title(shown) {
                        self.page = 0;
                        log(context, &in_words(shown.readout.as_ref()));
                    }
                    self.shown = shown.clone();
                }
                Inspection::Said(lines) => {
                    // What nobody typed a line for is for them too: that they may not look.
                    if self.asked.pop_front().unwrap_or(true) {
                        self.said = std::mem::take(&mut self.ahead);
                        self.said.extend(lines.iter().cloned());
                        log(context, &format!("answered: {}", self.said.join(" | ")));
                    }
                }
                Inspection::Look { .. } | Inspection::Line(_) | Inspection::Close => {}
            }
        }
    }

    /// Tells the server where the player looks, when that is somewhere else.
    fn look(&mut self, view: (DVec3, Vec3), context: &mut ClientContext<'_>) {
        self.since_s += context.real_seconds;
        if is_same(self.rests.0, view) {
            self.rests.1 += context.real_seconds;
        } else {
            self.rests = (Some(view), 0.0);
        }
        let is_due = self.since_s >= LOOK_EVERY_S && !is_same(self.looks, view);
        let waits = self.goes.stands && self.rests.1 < RESTS_S;
        if self.stage != Stage::Looking || !is_due || waits {
            return;
        }
        let (eye, along) = view;
        let look = Inspection::Look { eye, along }.encode();
        if (context.ports.net)
            .broadcast(Delivery::ReliableOrdered, look)
            .is_ok()
        {
            (self.looks, self.since_s) = (Some(view), 0.0);
            self.nudge(context);
        }
    }

    /// Does what is chosen from the list. Returns what the player is to type.
    fn take_choice(&mut self, context: &mut ClientContext<'_>) -> Option<Spelling> {
        let input = context.input;
        for event in input {
            let InputEvent::Key { key, pressed: true } = event else {
                continue;
            };
            if *key == Key::Escape {
                self.look_about(context);
                return None;
            }
            if *key == Key::Backquote {
                self.stage = Stage::Typing;
                return Some(Spelling::Commanding);
            }
            let Some(number) = crate::play::digit(*key) else {
                continue;
            };
            match number {
                CLOSE => {
                    self.shut(context);
                    return None;
                }
                ELSEWHERE => {
                    self.look_about(context);
                    return None;
                }
                TYPE => {
                    self.stage = Stage::Typing;
                    return Some(Spelling::Commanding);
                }
                MORE if self.is_read() => self.said.clear(),
                number if self.is_read() => {
                    let wanted = format!("{number}: ");
                    if number <= CHANGES_A_PAGE as u8
                        && self.said.iter().any(|line| line.starts_with(&wanted))
                    {
                        self.send(&format!("pick {number}"), true, context);
                    }
                }
                MORE if self.pages() > 1 => self.page = (self.page + 1) % self.pages(),
                number => {
                    let line = self
                        .changes()
                        .nth(usize::from(number).saturating_sub(1))
                        .map(|change| change.line.clone());
                    if let Some(line) = line.filter(|_| number <= CHANGES_A_PAGE as u8) {
                        self.send(&line, true, context);
                    }
                }
            }
        }
        None
    }

    fn pages(&self) -> usize {
        let count = (self.shown.readout.as_ref()).map_or(0, |readout| readout.changes.len());
        count.div_ceil(CHANGES_A_PAGE).max(1)
    }

    /// The changes on the page that is open.
    fn changes(&self) -> impl Iterator<Item = &ow_inspect::Change> {
        let changes = self.shown.readout.iter().flat_map(|it| &it.changes);
        changes
            .skip(self.page * CHANGES_A_PAGE)
            .take(CHANGES_A_PAGE)
    }

    /// What is told of the thing: at most so many reasons and lines of facts.
    fn told_of(&self, most: impl Fn((usize, usize)) -> usize) -> Vec<String> {
        let Some(readout) = &self.shown.readout else {
            return vec![TITLE.to_owned(), NOTHING.to_owned()];
        };
        let mut lines = vec![format!("{}: {}", readout.title, readout.doing)];
        lines.extend(readout.why.iter().take(most(WHY_LINES)).cloned());
        lines.extend(fact_lines(readout).into_iter().take(most(FACT_LINES)));
        lines
    }

    fn lines(&self) -> Vec<String> {
        let mut lines = self.told_of(|most| most.0);
        if self.is_read() {
            let over = self.said.len().saturating_sub(READ_LINES);
            lines.truncate(1);
            lines.extend(self.said.iter().take(READ_LINES).map(|line| {
                // The first of what was found are chosen like all else on a list.
                match line.split_once(": ") {
                    Some((number, words))
                        if (number.parse::<usize>()).is_ok_and(|it| it <= CHANGES_A_PAGE) =>
                    {
                        format!("{number} {words}")
                    }
                    _ => line.clone(),
                }
            }));
            lines.extend((over > 0).then(|| format!("and {over} more")));
            lines.extend([
                format!("{MORE} More to change"),
                format!("{TYPE} Type a line"),
                format!("{CLOSE} Close"),
            ]);
            return lines;
        }
        match self.said.as_slice() {
            [] => {}
            [line] => lines.push(line.clone()),
            more => lines.push(format!(
                "{} lines were answered: choose {TYPE} to read them",
                more.len()
            )),
        }
        let changes = self.changes().enumerate();
        lines.extend(changes.map(|(number, it)| format!("{} {}", number + 1, it.words)));
        if self.pages() > 1 {
            lines.push(format!("{MORE} More to change"));
        }
        lines.extend([
            format!("{TYPE} Type a line"),
            format!("{ELSEWHERE} Look at something else"),
            format!("{CLOSE} Close"),
        ]);
        lines
    }

    /// The list, when it is open.
    pub(super) fn list(&self) -> Option<Vec<String>> {
        (self.stage == Stage::Choosing).then(|| self.lines())
    }

    /// What is told while no list is open, in place of the player's list, if this is open.
    /// `typed` is the line as far as it is typed, and `key` what the player calls the control
    /// that opens the list, if they have one; `on_board` is whether they choose letters on the
    /// screen.
    pub(super) fn told(
        &self,
        status: &PlayerStatus,
        typed: Option<&str>,
        key: Option<&str>,
        on_board: bool,
    ) -> Option<PlayerStatus> {
        let mut lines = match self.stage {
            Stage::Shut | Stage::Choosing => return None,
            _ if !status.panel.is_empty() => return None,
            Stage::Looking => {
                let mut lines = self.told_of(|most| most.1);
                lines.extend(self.said.iter().take(SAID_LINES).cloned());
                lines
            }
            Stage::Typing => {
                let what = self.shown.readout.as_ref();
                let about =
                    what.map_or(TITLE.to_owned(), |it| format!("{}: {}", it.title, it.doing));
                let mut lines = vec![about];
                lines.extend(self.said.iter().take(SAID_LINES).cloned());
                let over = self.said.len().saturating_sub(SAID_LINES);
                lines.extend((over > 0).then(|| format!("and {over} more")));
                lines
            }
        };
        match self.stage {
            Stage::Typing => {
                let told = lines.len();
                let hints = ow_inspect::hints(typed.unwrap_or_default());
                let hints = hints.iter().take(HINTS);
                lines.extend(hints.map(|it| {
                    let head = format!("{} {}", it.word, it.takes);
                    format!("{}: {}", head.trim_end(), it.says)
                }));
                if on_board {
                    // The letters on the screen leave one line free.
                    let hint = (lines.len() > told && typed.is_some_and(|it| !it.is_empty()))
                        .then(|| lines.swap_remove(told));
                    lines.truncate(1);
                    if let (Some(hint), Some(line)) = (hint, lines.first_mut()) {
                        *line = hint;
                    }
                } else if self.said.is_empty() && typed.is_none_or(str::is_empty) {
                    lines.push("Type help for what there is".to_owned());
                }
            }
            _ => {
                lines.push(match key {
                    Some(key) => format!("Hold on to it or type a line: {key}"),
                    None => "Choose it once more to hold on to this".to_owned(),
                });
            }
        }
        Some(PlayerStatus {
            panel: lines,
            prompt: String::new(),
            ..status.clone()
        })
    }

    /// The mark in the middle of the view.
    pub(super) fn widget(&self) -> Option<PlacedWidget> {
        (self.stage == Stage::Looking).then(|| PlacedWidget {
            anchor: Anchor::Center,
            offset_px: [-MARK_PX * 0.3, -MARK_PX * 0.6],
            widget: Widget::Text {
                text: "+".to_owned(),
                size_px: MARK_PX,
                color: [1.0, 0.72, 0.12, 0.9],
            },
        })
    }
}

/// All that is told of a thing on one line.
fn in_words(readout: Option<&Readout>) -> String {
    let Some(it) = readout else {
        return NOTHING.to_owned();
    };
    let mut words = format!("{}: {}", it.title, it.doing);
    for more in it.why.iter().cloned().chain(fact_lines(it)) {
        words.push_str("; ");
        words.push_str(&more);
    }
    words
}

/// Writes down what the player was told, for whoever reads the log of a session.
fn log(context: &mut ClientContext<'_>, words: &str) {
    let words = format!("inspect: {words}");
    (context.ports.telemetry).log(Severity::Info, "earth_viewer", &words);
}

/// Which library does what on this device.
fn adapters(context: &ClientContext<'_>) -> Vec<String> {
    let ports = &context.ports;
    [
        ("drawing", ports.render.capabilities().adapter_name),
        (
            "window and input",
            ports.platform.capabilities().adapter_name,
        ),
        ("sound", ports.audio.capabilities().adapter_name),
        ("words on the screen", ports.ui.capabilities().adapter_name),
        ("network", ports.net.capabilities().adapter_name),
        ("tiles", ports.geodata.capabilities().adapter_name),
        ("background work", ports.task.capabilities().adapter_name),
    ]
    .map(|(what, name)| format!("{what}: {name}"))
    .to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn looking_at(changes: usize) -> InspectLayer {
        let mut readout = Readout::of("Bo", "walks");
        readout.because("they are on their way home");
        readout.because("it rains");
        for (name, value) in [("speed", "4 km/h"), ("strength", "100%"), ("number", "7")] {
            readout.fact(name, value);
        }
        for number in 0..changes {
            readout.change(&format!("Change {number}"), &format!("set {number}"));
        }
        InspectLayer {
            stage: Stage::Choosing,
            shown: Shown {
                readout: Some(readout),
                ..Shown::default()
            },
            ..InspectLayer::default()
        }
    }

    #[test]
    fn the_list_fits_a_phone_and_has_every_change() {
        let mut layer = looking_at(8);
        layer.said = vec!["one".to_owned(), "two".to_owned()];
        assert_eq!(layer.pages(), 2);
        let mut found = Vec::new();
        for page in 0..layer.pages() {
            layer.page = page;
            let lines = layer.lines();
            assert!(lines.len() <= 12, "{lines:?}");
            assert!(lines.iter().any(|line| line.starts_with("6 ")));
            found.extend(layer.changes().map(|it| it.line.clone()));
        }
        let all: Vec<String> = (0..8).map(|number| format!("set {number}")).collect();
        assert_eq!(found, all);
        // A single page leads to no other.
        let lines = looking_at(3).lines();
        assert!(
            !lines.iter().any(|line| line.starts_with("6 ")),
            "{lines:?}"
        );
    }

    #[test]
    fn it_is_told_beside_play_but_not_over_a_list_of_the_servers() {
        let mut layer = looking_at(3);
        let status = PlayerStatus::default();
        assert!(layer.list().is_some());
        assert!(layer.told(&status, None, None, false).is_none());
        layer.stage = Stage::Looking;
        assert!(layer.list().is_none());
        let told = layer.told(&status, None, Some("K"), false).unwrap().panel;
        assert_eq!(told[0], "Bo: walks");
        assert_eq!(told[3], "speed: 4 km/h, strength: 100%, number: 7");
        assert!(told.last().unwrap().ends_with("type a line: K"), "{told:?}");
        // No line is one to choose from.
        assert!(
            told.iter()
                .all(|line| !line.starts_with(|it: char| it.is_ascii_digit()))
        );
        layer.stage = Stage::Typing;
        let told = layer.told(&status, Some("wea"), None, false).unwrap().panel;
        assert!(
            told.iter().any(|line| line.starts_with("weather ")),
            "{told:?}"
        );
        let shop = PlayerStatus {
            panel: vec!["A shop".to_owned()],
            ..status
        };
        assert!(layer.told(&shop, None, None, false).is_none());
        layer.stage = Stage::Shut;
        assert!(layer.mark().is_none() && layer.widget().is_none());
    }

    #[test]
    fn letters_on_the_screen_leave_room_for_what_is_told() {
        let mut layer = looking_at(3);
        layer.stage = Stage::Typing;
        layer.said = vec!["something".to_owned()];
        let status = PlayerStatus::default();
        let told = |layer: &InspectLayer, typed| layer.told(&status, typed, None, true);
        assert_eq!(told(&layer, Some("")).unwrap().panel, ["Bo: walks"]);
        let hint = told(&layer, Some("wea")).unwrap().panel;
        assert!(
            hint.len() == 1 && hint[0].starts_with("weather "),
            "{hint:?}"
        );
        // A longer answer then stands in the list, and its first lines are to choose from.
        layer.stage = Stage::Choosing;
        layer.said = (1..=10)
            .map(|number| format!("{number}: a crate"))
            .collect();
        layer.reads = true;
        let lines = layer.lines();
        assert_eq!(lines[1], "1 a crate");
        assert_eq!(lines[6], "6: a crate");
        assert_eq!(lines[8], "and 3 more");
        assert!(lines.len() <= 12, "{lines:?}");
        layer.said.truncate(1);
        assert!(layer.lines().contains(&"1 Change 0".to_owned()));
    }
}
