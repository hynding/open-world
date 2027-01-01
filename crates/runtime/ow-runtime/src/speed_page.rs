//! The page that shows how fast each part of the game is, over the game while it is played.

use crate::health::Health;
use crate::play::text_width_px;
use crate::settings::Interpreter;
use ow_port_platform::Viewport;
use ow_port_render::RenderStats;
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use ow_speed::Recent;

/// The span of the client half's telemetry that holds all the game does in a frame.
pub(crate) const WHOLE: &str = "game.frame";

/// How often the page is written anew, in seconds: a number that changes faster is not read.
const WRITTEN_EVERY_S: f64 = 0.5;
/// The height of its letters and its lines, in logical pixels.
const LETTER_PX: f32 = 13.0;
const LINE_PX: f32 = 17.0;
/// How far its right edge is from that of the screen, and its first line from the top, below
/// the money and the hour.
const MARGIN_PX: f32 = 12.0;
const TOP_PX: f32 = 72.0;
/// How far it is moved from the right edge on a screen that is wide enough, to leave the map
/// there free, and from which width on, in logical pixels.
const BESIDE_MAP_PX: f32 = 190.0;
const WIDE_PX: f32 = 1_200.0;
/// What is left free below it, for the names of who made the data.
const BELOW_PX: f32 = 64.0;
/// And on a wide screen, where it would stand on what can be done here and on the player's
/// health.
const BELOW_WIDE_PX: f32 = 146.0;
/// And on a narrower one that is high enough for it, where the map is below it.
const BELOW_MAP_PX: f32 = 236.0;
const HIGH_PX: f32 = 480.0;
/// How wide the two columns of numbers are, and the least for the words.
const COLUMN_PX: f32 = 56.0;
const WORDS_PX: f32 = 190.0;

const HEADING: [f32; 4] = [1.0, 0.82, 0.3, 1.0];
const PLAIN: [f32; 4] = [0.95, 0.95, 0.92, 1.0];
const SLOW: [f32; 4] = [1.0, 0.45, 0.35, 1.0];

/// From how many milliseconds a frame a part is shown as slow: a quarter of a frame of a
/// sixtieth of a second.
const SLOW_MS: f64 = 4.0;

/// The parts of a step of the world, with what they are called.
const WORLD: [(&str, &str); 11] = [
    ("play.ground", "Ground underfoot"),
    ("play.vehicles", "Vehicles"),
    ("play.walk", "Players on foot"),
    ("play.events", "Events"),
    ("play.town", "Townspeople"),
    ("play.equipment", "Things in hand"),
    ("play.traffic", "Traffic"),
    ("play.animals", "Animals"),
    ("play.damage", "Damage"),
    ("physics", "Physics"),
    ("views", "News for the players"),
];

/// The parts of a picture.
const PICTURE: [(&str, &str); 12] = [
    ("client.receive", "News from the world"),
    ("client.present", "People and vehicles"),
    ("client.terrain", "Ground"),
    ("client.built", "Buildings and streets"),
    ("view.near", "Rooms and goods near by"),
    ("view.sky", "Sky and weather"),
    ("view.plants", "Plants"),
    ("view.life", "Small animals"),
    ("view.sea", "Sea and beach"),
    ("view.effects", "Lights, rides and effects"),
    ("view.sound", "Sound"),
    ("client.interface", "Words and lists"),
];

/// How finely the world is drawn just now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Shown {
    /// The name of the quality the device was given.
    pub(crate) tier: &'static str,
    /// How many times coarser than that everything is drawn to hold the frame rate.
    pub(crate) for_time: f64,
    /// And how many times to spare the battery.
    pub(crate) for_battery: f64,
    /// The share of the screen's dots along each side that are drawn.
    pub(crate) sharpness: f32,
    /// The memory the tiles may take, in bytes.
    pub(crate) tile_memory_bytes: f64,
}

/// A line of the page.
#[derive(Debug, Clone, PartialEq)]
struct Line {
    words: String,
    /// The numbers at its right, if it has any.
    numbers: [String; 2],
    color: [f32; 4],
    /// How much is lost if there is no room for it: lines with the least go first.
    worth: f64,
}

impl Line {
    fn new(words: impl Into<String>) -> Self {
        Self {
            words: words.into(),
            numbers: [String::new(), String::new()],
            color: PLAIN,
            worth: f64::MAX,
        }
    }

    fn heading(words: impl Into<String>, numbers: [String; 2]) -> Self {
        Self {
            numbers,
            color: HEADING,
            ..Self::new(words)
        }
    }

    fn part(words: &str, mean_ms: f64, most_ms: f64) -> Self {
        Self {
            numbers: [format!("{mean_ms:.1}"), format!("{most_ms:.1}")],
            color: if mean_ms >= SLOW_MS { SLOW } else { PLAIN },
            worth: mean_ms,
            ..Self::new(words)
        }
    }
}

/// What a whole took and its parts, where anything was measured of it.
fn parts(
    lines: &mut Vec<Line>,
    recent: &Recent,
    (words, wholes): (&str, &[&str]),
    names: &[(&str, &str)],
) {
    let wholes = || wholes.iter().filter_map(|name| recent.span(name));
    let whole_ms: f64 = wholes().map(|whole| whole.mean_ms).sum();
    if wholes().next().is_none() {
        return;
    }
    let most_ms: f64 = wholes().map(|whole| whole.most_ms).sum();
    let numbers = [format!("{whole_ms:.1}"), format!("{most_ms:.1}")];
    lines.push(Line::heading(words, numbers));
    let mut known_ms = 0.0;
    for (name, words) in names {
        if let Some(part) = recent.span(name) {
            known_ms += part.mean_ms;
            lines.push(Line::part(words, part.mean_ms, part.most_ms));
        }
    }
    let rest_ms = (whole_ms - known_ms).max(0.0);
    let mut rest = Line::part("Everything else", rest_ms, 0.0);
    rest.numbers[1].clear();
    lines.push(rest);
}

fn megabytes(bytes: f64) -> String {
    format!("{:.0}", bytes / 1_048_576.0)
}

/// Everything the page has to say.
fn lines(client: &Recent, health: &Health, drawn: &RenderStats, fineness: &Shown) -> Vec<Line> {
    let columns = ["mean", "most"].map(str::to_owned);
    if client.frames == 0 {
        return vec![Line::heading("Speed: measuring", Default::default())];
    }
    let frames = f64::from(client.frames);
    let frame_ms = client.seconds * 1_000.0 / frames;
    let rate = frames / client.seconds;
    // Where there are few, the difference between one and two says much.
    let decimals = usize::from(rate < 9.95);
    let mut lines = vec![Line::heading(
        format!("{rate:.decimals$} pictures a second"),
        columns,
    )];
    let own_ms = client.span(WHOLE).map_or(0.0, |whole| whole.mean_ms);
    lines.push(Line {
        worth: f64::MAX,
        color: PLAIN,
        ..Line::part("A picture, in ms", frame_ms, client.longest_ms)
    });
    let mut waits = Line::part("Drawing and waiting", (frame_ms - own_ms).max(0.0), 0.0);
    waits.numbers[1].clear();
    waits.color = PLAIN;
    lines.push(waits);
    parts(
        &mut lines,
        health.world(),
        ("A step of the world", &["play", "physics", "views"]),
        &WORLD,
    );
    parts(
        &mut lines,
        client,
        (
            "What is seen and heard",
            &["client.receive", "client.present", "earth_viewer"],
        ),
        &PICTURE,
    );

    lines.push(Line::heading("Memory, in MB", Default::default()));
    let mut held = |words: &str, value: String, of: Option<String>| {
        let mut line = Line::new(words);
        line.numbers = match of {
            Some(of) => [value, format!("/ {of}")],
            None => [value, String::new()],
        };
        lines.push(line);
    };
    if let Some(bytes) = health.vitals().memory_used_bytes {
        held("The whole game", megabytes(bytes as f64), None);
    }
    let gauge = |name: &str| client.gauge(name);
    if let (Some(ground), Some(built)) = (gauge("terrain.megabytes"), gauge("built.megabytes")) {
        held("Ground", format!("{ground:.0}"), None);
        held("Buildings and streets", format!("{built:.0}"), None);
        held(
            "The map in all, and allowed",
            format!("{:.0}", ground + built),
            Some(megabytes(fineness.tile_memory_bytes)),
        );
    }
    if let Some(plants) = gauge("flora.megabytes") {
        held("Plants", format!("{plants:.0}"), None);
    }
    held(
        "Pictures on things",
        megabytes(drawn.texture_bytes as f64),
        None,
    );

    lines.push(Line::heading("How much there is", Default::default()));
    let mut count = |words: &str, value: String| {
        let mut line = Line::new(words);
        line.numbers[0] = value;
        line.worth = 0.05;
        lines.push(line);
    };
    let waiting =
        gauge("terrain.tiles_waiting").unwrap_or(0.0) + gauge("built.tiles_waiting").unwrap_or(0.0);
    count("Pieces of the map on their way", format!("{waiting:.0}"));
    count("Things drawn", drawn.instances.to_string());
    count("Lights", drawn.lights.to_string());
    count(
        "Triangles, in thousands",
        (drawn.mesh_triangles / 1_000).to_string(),
    );
    if let Some(entities) = health.world().gauge("server.entities") {
        count("Things in the world", format!("{entities:.0}"));
    }
    lines.push(Line::heading(
        format!("Detail: {}", fineness.tier),
        Default::default(),
    ));
    let mut dial = |words: &str, value: String| {
        let mut line = Line::new(words);
        line.numbers[0] = value;
        lines.push(line);
    };
    dial("Coarser, to keep up", format!("x{:.1}", fineness.for_time));
    if fineness.for_battery > 1.0 {
        dial(
            "Coarser, for the battery",
            format!("x{:.1}", fineness.for_battery),
        );
    }
    dial(
        "Sharpness",
        format!("{:.0}%", f64::from(fineness.sharpness) * 100.0),
    );
    if let Some(charge) = health.vitals().power.running_down() {
        dial("Battery", format!("{:.0}%", charge * 100.0));
    }
    lines
}

/// Leaves out the lines that say least until so many are left, and keeps the rest in their
/// order.
fn that_fit(mut lines: Vec<Line>, most: usize) -> Vec<Line> {
    while lines.len() > most {
        let least = lines
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.worth.total_cmp(&b.worth));
        match least {
            Some((at, line)) if line.worth < f64::MAX => {
                lines.remove(at);
            }
            // Only what says much is left: what stands last goes.
            _ => lines.truncate(most),
        }
        // A heading over nothing goes with what was under it.
        let is_bare = |line: &Line| line.color == HEADING && line.numbers[0].is_empty();
        let empty = lines
            .windows(2)
            .position(|pair| is_bare(&pair[0]) && pair[1].color == HEADING);
        if let Some(at) = empty {
            lines.remove(at);
        }
    }
    lines
}

/// The page, while it is up.
#[derive(Debug, Default)]
pub(crate) struct SpeedPage {
    widgets: Vec<PlacedWidget>,
    /// How long ago it was written, in seconds; nothing when it is not up.
    written_s: Option<f64>,
}

impl SpeedPage {
    /// Takes the page down.
    pub(crate) fn close(&mut self) {
        *self = Self::default();
    }

    /// The page, `real_seconds` after the last frame, for a screen and letters `text_scale`
    /// times as large as usual.
    pub(crate) fn widgets(
        &mut self,
        real_seconds: f64,
        (viewport, text_scale): (Viewport, f32),
        interpreter: &Interpreter,
        tell: impl FnOnce() -> (std::sync::Arc<Recent>, RenderStats, Shown),
        health: &Health,
    ) -> &[PlacedWidget] {
        let since_s = self.written_s.map(|since_s| since_s + real_seconds);
        if since_s.is_some_and(|since_s| since_s < WRITTEN_EVERY_S) {
            self.written_s = since_s;
            return &self.widgets;
        }
        self.written_s = Some(0.0);
        let (client, drawn, fineness) = tell();
        let dots = viewport.scale_factor.max(0.1);
        let high_px = viewport.height_px as f32 / dots;
        let is_wide = viewport.width_px as f32 / dots >= WIDE_PX * text_scale.max(1.0);
        let (beside_px, below_px) = if is_wide {
            let scale = text_scale.max(1.0);
            (BESIDE_MAP_PX * scale, BELOW_WIDE_PX * scale)
        } else if high_px >= HIGH_PX * text_scale.max(1.0) {
            (0.0, BELOW_MAP_PX * text_scale.max(1.0))
        } else {
            (0.0, BELOW_PX)
        };
        // It has to be read beside the game, so it grows by half of what the other words do.
        let scale = 1.0 + (text_scale - 1.0) * 0.5;
        let (line_px, letter_px) = (LINE_PX * scale, LETTER_PX * scale);
        let top_px = TOP_PX * text_scale.max(1.0);
        let most = ((high_px - top_px - below_px) / line_px).max(3.0) as usize;
        let lines = that_fit(lines(&client, health, &drawn, &fineness), most);
        let column_px = COLUMN_PX * scale;
        self.widgets.clear();
        let lines: Vec<(Line, f32)> = lines
            .into_iter()
            .map(|mut line| {
                interpreter.turn(&mut line.words);
                for number in &mut line.numbers {
                    interpreter.turn(number);
                }
                let wide_px = text_width_px(&line.words, letter_px);
                (line, wide_px)
            })
            .collect();
        let widest_px = lines.iter().map(|(_, wide_px)| *wide_px);
        let words_px = widest_px.fold(WORDS_PX * scale, f32::max);
        for (row, (line, wide_px)) in lines.into_iter().enumerate() {
            let y = top_px + row as f32 * line_px;
            let [mean, most] = line.numbers;
            // The words begin below each other, and the numbers end so.
            let ends = [2.0 * column_px + words_px - wide_px, column_px, 0.0];
            for (text, ends_px) in [line.words, mean, most].into_iter().zip(ends) {
                if text.is_empty() {
                    continue;
                }
                self.widgets.push(PlacedWidget {
                    anchor: Anchor::TopRight,
                    offset_px: [-MARGIN_PX - beside_px - ends_px, y],
                    widget: Widget::Text {
                        text,
                        size_px: letter_px,
                        color: line.color,
                    },
                });
            }
        }
        &self.widgets
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Language;
    use ow_speed::Reading;
    use std::sync::Arc;

    fn recent(spans: &[(&str, f64)], gauges: &[(&str, f64)]) -> Recent {
        let mut spans: Vec<Reading> = spans
            .iter()
            .map(|(name, mean_ms)| Reading {
                name: (*name).to_owned(),
                mean_ms: *mean_ms,
                most_ms: mean_ms * 2.0,
            })
            .collect();
        spans.sort_by(|a, b| a.name.cmp(&b.name));
        let mut gauges: Vec<_> = gauges
            .iter()
            .map(|(name, value)| ((*name).to_owned(), *value))
            .collect();
        gauges.sort_by(|a, b| a.0.cmp(&b.0));
        Recent {
            frames: 60,
            seconds: 1.0,
            longest_ms: 30.0,
            spans,
            gauges,
        }
    }

    fn fineness() -> Shown {
        Shown {
            tier: "high",
            for_time: 1.2,
            for_battery: 1.6,
            sharpness: 0.9,
            tile_memory_bytes: 1_152.0 * 1_048_576.0,
        }
    }

    fn played() -> (Recent, Health) {
        let client = recent(
            &[
                (WHOLE, 9.0),
                ("client.present", 1.0),
                ("client.receive", 0.5),
                ("client.terrain", 2.0),
                ("earth_viewer", 4.5),
                ("view.plants", 0.25),
            ],
            &[("terrain.megabytes", 100.0), ("built.megabytes", 200.0)],
        );
        let mut health = Health::default();
        health.know_world(Arc::new(recent(
            &[("physics", 0.5), ("play", 2.5), ("play.town", 1.5)],
            &[("server.entities", 812.0)],
        )));
        (client, health)
    }

    fn number(lines: &[Line], words: &str) -> String {
        let line = lines.iter().find(|line| line.words == words);
        line.unwrap_or_else(|| panic!("no line {words}")).numbers[0].clone()
    }

    #[test]
    fn the_parts_of_a_frame_add_up() {
        let (client, health) = played();
        let lines = lines(&client, &health, &RenderStats::default(), &fineness());
        assert_eq!(lines[0].words, "60 pictures a second");
        assert_eq!(number(&lines, "A picture, in ms"), "16.7");
        assert_eq!(number(&lines, "Drawing and waiting"), "7.7");
        assert_eq!(number(&lines, "A step of the world"), "3.0");
        assert_eq!(number(&lines, "Townspeople"), "1.5");
        // Of the world 1.0 of 3.0 is not told apart, and of the picture 2.75 of 6.0.
        let rest: Vec<_> = lines
            .iter()
            .filter(|line| line.words == "Everything else")
            .map(|line| line.worth)
            .collect();
        assert_eq!(rest, [1.0, 2.25]);
        assert_eq!(number(&lines, "The map in all, and allowed"), "300");
        assert_eq!(number(&lines, "Things in the world"), "812");
        assert_eq!(number(&lines, "Coarser, for the battery"), "x1.6");
    }

    #[test]
    fn a_small_screen_keeps_what_says_most() {
        let (client, health) = played();
        let all = lines(&client, &health, &RenderStats::default(), &fineness());
        let kept = that_fit(all.clone(), all.len() - 6);
        assert_eq!(kept.len(), all.len() - 6);
        assert!(kept.iter().all(|line| line.words != "Lights"));
        // Nothing is left under that heading.
        assert!(kept.iter().all(|line| line.words != "How much there is"));
        assert!(kept.iter().any(|line| line.words == "Townspeople"));
        assert_eq!(that_fit(all.clone(), 2), all[..2]);
    }

    #[test]
    fn it_is_written_anew_twice_a_second_and_stays_on_the_screen() {
        let (client, health) = played();
        let client = Arc::new(client);
        let mut page = SpeedPage::default();
        let interpreter = Interpreter::default();
        let mut told = 0;
        for (width_px, height_px) in [(1280, 720), (960, 540), (740, 360)] {
            let viewport = Viewport {
                width_px,
                height_px,
                scale_factor: 1.0,
            };
            page.close();
            for _ in 0..4 {
                let shown = page.widgets(
                    0.2,
                    (viewport, 1.0),
                    &interpreter,
                    || {
                        told += 1;
                        (Arc::clone(&client), RenderStats::default(), fineness())
                    },
                    &health,
                );
                let low = shown.iter().map(|placed| placed.offset_px[1]);
                assert!(low.fold(0.0, f32::max) < height_px as f32 - BELOW_PX);
                assert!(shown.iter().all(|placed| placed.offset_px[0] < 0.0));
                // It leaves the left half to the game.
                let half_px = width_px as f32 / 2.0;
                assert!(shown.iter().all(|placed| placed.offset_px[0] > -half_px));
            }
        }
        assert_eq!(told, 6);
    }

    #[test]
    fn every_line_is_in_every_book_and_so_is_what_is_told() {
        let (client, mut health) = played();
        let device = ow_null::NullDevice::new();
        device.set(ow_port_platform::Vitals {
            memory_used_bytes: Some(900_000_000),
            power: ow_port_platform::Power::Battery { charge: 0.5 },
        });
        health.watch(Box::new(device), "1");
        health.step(1.0);
        let mut said: Vec<String> = WORLD
            .iter()
            .chain(&PICTURE)
            .map(|(_, words)| (*words).to_owned())
            .collect();
        for client in [&client, &Recent::default()] {
            let lines = lines(client, &health, &RenderStats::default(), &fineness());
            said.extend(lines.iter().map(|line| line.words.clone()));
        }
        said.extend(["mean", "most"].map(str::to_owned));
        for tier in ow_world::QualityTier::ALL {
            said.push(format!("Detail: {}", tier.name()));
        }
        said.extend(crate::health::TOLD.map(str::to_owned));
        said.push("The report is gone".to_owned());
        said.push("It says where and why, and nothing of you. Nobody is sent it".to_owned());
        said.push("Throw the report away".to_owned());
        said.push("Keep the report in a file".to_owned());
        said.push("3 The game stopped by itself last time".to_owned());
        for language in [Language::Spanish, Language::Arabic] {
            for line in &said {
                assert_ne!(language.line(line), *line, "{language:?}");
            }
        }
    }
}
