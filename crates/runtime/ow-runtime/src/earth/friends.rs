//! The player's friends over the world: the list of who they are together with, where each
//! of them is, and the places they mark for one another.

use crate::earth::labels::project;
use crate::earth::pins::{covers, far};
use crate::play::{MapShape, MapSign};
use crate::{ClientContext, Device, INVITATION_GAP};
use ow_geo::{Geodetic, great_circle_distance_m};
use ow_math::DVec3;
use ow_port_platform::{InputEvent, Key, Viewport};
use ow_port_telemetry::Severity;
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use ow_session::{GroupAsk, GroupMark, GroupMember, GroupNews, GroupPlace, NetId, Snapshot};
use ow_world::View;
use std::collections::BTreeSet;

/// How many names one page of a list has. With the heading, the line under it and the other
/// choices a list then has ten lines, which is what fits on a low screen.
const NAMES_A_PAGE: usize = 3;
/// How far from the player a friend is before the view says where they are, in metres: nearer
/// ones have their name over their head as every player has.
const TOLD_FROM_M: f64 = 80.0;
/// How far above a friend's feet and above a marked place its words float, in metres.
const WORDS_LIFT_M: f64 = 2.15;
/// The height of the words at a friend or a mark, in logical pixels.
const WORDS_PX: f32 = 15.0;
/// How far apart words that would stand on each other are put, in logical pixels: room for
/// the ground behind them too.
const WORDS_APART_PX: f32 = 22.0;
/// The width of an average letter as a fraction of the text height.
const LETTER_WIDTH: f32 = 0.55;
/// The colour of a friend: the green of players' names, and stronger.
pub(super) const FRIEND_COLOR: [f32; 4] = [0.55, 1.0, 0.65, 1.0];
/// The colour of a marked place: a yellow no other words have.
pub(super) const MARK_COLOR: [f32; 4] = [1.0, 0.85, 0.25, 1.0];
/// The farthest place that can be marked by looking at it, in metres.
const MARK_REACH_M: f64 = 2_000.0;
/// The first step of a look for the ground, in metres.
const LOOK_STEP_M: f64 = 1.0;
/// How much longer each step of a look is than the one before.
const LOOK_STEP_GROWS: f64 = 1.05;
/// How often the last step of a look is halved: the place is then known to a few centimetres.
const LOOK_HALVINGS: u32 = 12;
/// Marking a place this near the player's own mark takes it away, in metres.
const SAME_PLACE_M: f64 = 4.0;
/// The same as a share of how far away the place is, as a far one is harder to aim at.
const SAME_PLACE_SHARE: f64 = 0.05;

/// What a line of the list does.
#[derive(Debug, Clone, PartialEq)]
enum Deed {
    /// Shows what can be done about a friend.
    About(String),
    /// Shows the next few names.
    More,
    /// Shows who can be asked into the group.
    Asking,
    /// Shows what the player can settle for themselves.
    Own,
    /// Goes back to the first list.
    Back,
    /// Marks the place looked at for the group.
    Mark,
    /// Gives the player their invitation to pass on.
    Copy,
    /// Shows the way to a friend.
    Way(String),
    /// Asks the server for something, and what the list says then.
    Ask(GroupAsk, String),
    /// Shows whom the player can report to whoever keeps order.
    Reporting,
    /// Shows what somebody can be reported for.
    ReportFor(String),
    /// Types a line that asks something of the server, and what the list says then.
    Say(String, String),
}

/// What somebody can be reported for from the list. In the chat it can be said in other words.
const REASONS: [&str; 5] = [
    "insults or threatens others",
    "harms others over and over",
    "spoils the game on purpose",
    "cheats",
    "has an offensive name",
];

/// Which list is open.
#[derive(Debug, Clone, PartialEq)]
enum Page {
    Main,
    Asking,
    Own,
    Friend(String),
    Reporting,
    Reasons(String),
}

/// What the lists are made of.
struct Known<'a> {
    group: &'a GroupNews,
    /// The names of those in the session who are not in the group.
    others: Vec<&'a str>,
    /// Where the player is, once they are anywhere.
    here: Option<Geodetic>,
    /// Whether the player only watches somebody now.
    watches: bool,
}

/// The player's friends, as the viewer shows them.
#[derive(Default)]
pub(super) struct FriendLayer {
    page: Option<Page>,
    /// The first of the names on the page.
    from: usize,
    /// What the open list says under its heading, or empty for the usual.
    hint: String,
    /// Whether the keys were for this in this frame.
    has_keys: bool,
    /// The group as it was last heard of.
    was: Option<GroupNews>,
    /// The friend the player wants shown the way to.
    way_to: Option<String>,
    /// Whether the list was asked for without its key.
    asked_for: bool,
    /// Whether the player chose to mark the place they look at.
    marks: bool,
}

/// Where a place told to a group is.
fn geodetic(place: GroupPlace) -> Geodetic {
    Geodetic::new(
        place.latitude_rad,
        place.longitude_rad,
        f64::from(place.height_m),
    )
}

/// Where a friend is: where they are drawn, or where the server last said.
fn place_of(member: &GroupMember, snapshot: &Snapshot) -> Option<Geodetic> {
    let (told, _) = member.at?;
    let drawn = member.figure.and_then(|figure| {
        let entity = snapshot
            .entities
            .iter()
            .find(|entity| entity.id == figure)?;
        Some(Geodetic::from_ecef(entity.transform.translation))
    });
    Some(drawn.unwrap_or_else(|| geodetic(told)))
}

/// Names one after the other.
fn names(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// What changed in a group that the player should be told, the weightiest last. `key` is
/// how to open the list, as in "Press Y to see your friends".
fn news(
    was: Option<&GroupNews>,
    is: &GroupNews,
    own: &str,
    here: Option<Geodetic>,
    key: &str,
) -> Vec<String> {
    let nobody = GroupNews::default();
    let first = was.is_none();
    let was = was.unwrap_or(&nobody);
    let had: BTreeSet<&str> = was.members.iter().map(|it| it.name.as_str()).collect();
    let has: BTreeSet<&str> = is.members.iter().map(|it| it.name.as_str()).collect();
    let came: Vec<&str> = has.difference(&had).copied().collect();
    let went: Vec<&str> = had.difference(&has).copied().collect();
    let mut told = Vec::new();
    if !went.is_empty() {
        told.push(if has.is_empty() && went.len() > 1 {
            "You are in a group of your own now".to_owned()
        } else {
            format!("{} left your group", names(&went))
        });
    }
    if !came.is_empty() {
        told.push(if first || had.is_empty() {
            format!("You are in a group with {}", names(&came))
        } else {
            format!("{} joined your group", names(&came))
        });
    }
    for mark in &is.marks {
        if mark.by != own && !was.marks.contains(mark) {
            let away = here.map_or_else(String::new, |here| {
                format!(
                    ", {} away",
                    far(great_circle_distance_m(here, geodetic(mark.at)))
                )
            });
            told.push(format!("{} marked a place{away}", mark.by));
        }
    }
    for name in &is.asked_by {
        if !was.asked_by.contains(name) {
            told.push(format!("{name} asks you into their group.{key}"));
        }
    }
    told
}

/// The first place on the ground or on a wall that is looked at from `eye` along the unit
/// vector `way`, both Earth-centred, within 2 km. `ground_m` gives the height of the ground
/// at a latitude and a longitude in radians, and `wall_m` how far from one place towards
/// another the first wall is, in metres. `None` where only sky is seen.
pub(super) fn looked_at(
    eye: DVec3,
    way: DVec3,
    ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    wall_m: &dyn Fn(Geodetic, Geodetic) -> Option<f64>,
) -> Option<Geodetic> {
    let at = |along_m: f64| Geodetic::from_ecef(eye + way * along_m);
    let is_under = |along_m: f64| {
        let place = at(along_m);
        ground_m(place.latitude_rad, place.longitude_rad)
            .is_some_and(|ground| place.height_m <= ground)
    };
    let (mut before_m, mut step_m, mut met_m) = (0.0, LOOK_STEP_M, None);
    while before_m < MARK_REACH_M {
        let next_m = before_m + step_m;
        if is_under(next_m) {
            let (mut over_m, mut under_m) = (before_m, next_m);
            for _ in 0..LOOK_HALVINGS {
                let middle_m = (over_m + under_m) * 0.5;
                if is_under(middle_m) {
                    under_m = middle_m;
                } else {
                    over_m = middle_m;
                }
            }
            met_m = Some(under_m);
            break;
        }
        before_m = next_m;
        step_m *= LOOK_STEP_GROWS;
    }
    let wall_m = wall_m(at(0.0), at(met_m.unwrap_or(MARK_REACH_M)));
    wall_m
        .into_iter()
        .chain(met_m)
        .min_by(f64::total_cmp)
        .map(at)
}

/// Words with their middle at a point of the screen, in logical pixels.
fn words_at(text: String, middle: [f32; 2], color: [f32; 4]) -> PlacedWidget {
    PlacedWidget {
        anchor: Anchor::TopLeft,
        offset_px: [
            middle[0] - text.chars().count() as f32 * WORDS_PX * LETTER_WIDTH / 2.0,
            middle[1] - WORDS_PX / 2.0,
        ],
        widget: Widget::Text {
            text,
            size_px: WORDS_PX,
            color,
        },
    }
}

/// Whether two places on the screen, each given by its left, top, right and bottom, have
/// something in common.
pub(super) fn overlap(one: &[f32; 4], other: &[f32; 4]) -> bool {
    one[0] < other[2] && other[0] < one[2] && one[1] < other[3] && other[1] < one[3]
}

/// What a friend's mark is called where places are looked up by name.
fn mark_name(mark: &GroupMark, own: &str) -> String {
    if mark.by == own {
        "Your mark".to_owned()
    } else {
        format!("{}'s mark", mark.by)
    }
}

/// Where the friends of a player are and what they marked: each one's name, place, and
/// whether it is a mark.
pub(super) fn places(
    group: &GroupNews,
    snapshot: &Snapshot,
    own: &str,
) -> Vec<(String, Geodetic, bool)> {
    let friends = group
        .members
        .iter()
        .filter_map(|member| Some((member.name.clone(), place_of(member, snapshot)?, false)));
    let marks = group
        .marks
        .iter()
        .map(|mark| (mark_name(mark, own), geodetic(mark.at), true));
    friends.chain(marks).collect()
}

/// The friends and marks as signs for the small map.
pub(super) fn map_signs(places: &[(String, Geodetic, bool)]) -> Vec<MapSign> {
    places
        .iter()
        .map(|(_, at, is_mark)| MapSign {
            at: *at,
            shape: if *is_mark {
                MapShape::Mark
            } else {
                MapShape::Friend
            },
        })
        .collect()
}

/// Says in the view where friends are who are too far off to have their name over their
/// head, and where the marks are. `from` is where the player is. `is_map` is whether the map
/// is seen, which shows no names over heads.
pub(super) fn signs(
    places: &[(String, Geodetic, bool)],
    from: Geodetic,
    view: &View,
    viewport: Viewport,
    is_map: bool,
) -> Vec<PlacedWidget> {
    let mut widgets = Vec::new();
    let mut taken: Vec<[f32; 4]> = Vec::new();
    for (name, at, is_mark) in places {
        let away_m = from.to_ecef().distance(at.to_ecef());
        if !is_mark && !is_map && away_m < TOLD_FROM_M {
            continue;
        }
        let feet = at.to_ecef();
        let Some(up) = feet.try_normalize() else {
            continue;
        };
        let color = if *is_mark { MARK_COLOR } else { FRIEND_COLOR };
        let Some(([x, y], _)) = project(view, viewport, feet + up * WORDS_LIFT_M) else {
            continue;
        };
        // A cross under a mark and a ring under a friend tell them apart without colour.
        let sign = if *is_mark { "x" } else { "o" };
        widgets.push(words_at(sign.to_owned(), [x, y], color));
        // A friend beside a mark, seen from afar, is at the same point of the screen: the
        // words of one then stand over those of the other.
        let words = format!("{name}, {}", far(away_m));
        let mut placed = words_at(words, [x, y - WORDS_PX], color);
        for _ in 0..places.len() {
            let Some(place) = covers(&placed) else {
                break;
            };
            if !taken.iter().any(|other| overlap(&place, other)) {
                taken.push(place);
                break;
            }
            placed.offset_px[1] -= WORDS_APART_PX;
        }
        widgets.push(placed);
    }
    widgets
}

impl FriendLayer {
    /// Whether the keys were for the list of friends in this frame.
    pub(super) fn has_keys(&self) -> bool {
        self.has_keys
    }

    /// Whether the list of friends is open.
    pub(super) fn is_up(&self) -> bool {
        self.page.is_some()
    }

    /// Opens the list in the next step, for whoever has no key for it.
    pub(super) fn ask_for(&mut self) {
        self.asked_for = true;
    }

    /// Whether the player chose in the list to mark the place they look at, once.
    pub(super) fn take_mark(&mut self) -> bool {
        std::mem::take(&mut self.marks)
    }

    /// The friend the player asked to be shown the way to, once.
    pub(super) fn take_way(&mut self) -> Option<String> {
        self.way_to.take()
    }

    /// The list, when it is open.
    pub(super) fn list(&self, context: &ClientContext<'_>) -> Option<Vec<String>> {
        self.is_up().then(|| self.lines(&known(context)))
    }

    /// Takes the keys that are for the list and says what is new. `busy` is whether the keys
    /// are for something else. Returns something to tell the player.
    pub(super) fn step(&mut self, context: &mut ClientContext<'_>, busy: bool) -> Option<String> {
        self.has_keys = false;
        let own = own_name(context).to_owned();
        let session = context.session;
        let group = &session.group;
        // On the way from one server to another there is no group to speak of.
        let is_open = !group.invitation.is_empty();
        let mut told = None;
        if is_open && self.was.as_ref() != Some(group) {
            let key = match context.device {
                Device::Keyboard => {
                    format!(
                        " Press {} to see your friends",
                        context.settings.keys.key_for(Key::Y).words()
                    )
                }
                Device::Touch => " Tap Menu to see your friends".to_owned(),
                Device::Gamepad => " Press Start to see your friends".to_owned(),
            };
            let lines = news(self.was.as_ref(), group, &own, here(context), &key);
            self.was = Some(group.clone());
            for line in &lines {
                log(context, line);
            }
            told = lines.into_iter().next_back();
        }
        let presses: Vec<Key> = context
            .input
            .iter()
            .filter_map(|event| match event {
                InputEvent::Key { key, pressed: true } => Some(*key),
                _ => None,
            })
            .collect();
        let asked_for = std::mem::take(&mut self.asked_for) || presses.contains(&Key::Y);
        if self.is_up() {
            self.has_keys = true;
            for key in presses {
                self.press(key, context);
                if !self.is_up() {
                    break;
                }
            }
        } else if !busy && context.status.is_none_or(|status| status.panel.is_empty()) && asked_for
        {
            if is_open {
                self.has_keys = true;
                self.turn_to(Page::Main);
            } else {
                told = Some("You play alone here. Friends can join on a server, or in a game you open to them".to_owned());
            }
        }
        if self.is_up() {
            let lines = self.lines(&known(context));
            context.show_list(&lines);
        }
        told
    }

    /// Marks a place for the friends, or takes the player's mark away where they look at it
    /// again or at the sky. Returns what to tell the player.
    pub(super) fn mark(context: &mut ClientContext<'_>, at: Option<Geodetic>) -> String {
        let session = context.session;
        let group = &session.group;
        if group.invitation.is_empty() {
            return "Marks are for playing with friends on a server".to_owned();
        }
        let own = own_name(context).to_owned();
        let marked = group
            .marks
            .iter()
            .find(|mark| mark.by == own)
            .map(|mark| geodetic(mark.at));
        let here = here(context);
        let again = marked.zip(at).is_some_and(|(marked, at)| {
            let away_m = here.map_or(0.0, |here| great_circle_distance_m(here, at));
            great_circle_distance_m(marked, at) <= SAME_PLACE_M.max(away_m * SAME_PLACE_SHARE)
        });
        let words = match (at, marked) {
            (Some(at), _) if !again => {
                context.ask_group(&GroupAsk::Mark(Some(GroupPlace {
                    latitude_rad: at.latitude_rad,
                    longitude_rad: at.longitude_rad,
                    height_m: at.height_m as f32,
                })));
                let away = here.map_or(0.0, |here| great_circle_distance_m(here, at));
                format!("You marked a place, {} away", far(away))
            }
            (_, Some(_)) => {
                context.ask_group(&GroupAsk::Mark(None));
                "Your mark is gone".to_owned()
            }
            _ => "Look at a place to mark it".to_owned(),
        };
        log(context, &words);
        words
    }

    fn turn_to(&mut self, page: Page) {
        self.page = Some(page);
        self.from = 0;
        self.hint.clear();
    }

    fn press(&mut self, key: Key, context: &mut ClientContext<'_>) {
        let number = match key {
            Key::Escape | Key::Y => 0,
            other => match crate::play::digit(other) {
                Some(number) => usize::from(number),
                None => return,
            },
        };
        let Some(place) = number.checked_sub(1) else {
            self.page = None;
            return;
        };
        let deed = self.offers(&known(context)).into_iter().nth(place);
        match deed.map(|(_, deed)| deed) {
            Some(Deed::About(name)) => self.turn_to(Page::Friend(name)),
            Some(Deed::More) => self.from += NAMES_A_PAGE - 1,
            Some(Deed::Asking) => self.turn_to(Page::Asking),
            Some(Deed::Own) => self.turn_to(Page::Own),
            Some(Deed::Back) => self.turn_to(Page::Main),
            Some(Deed::Mark) => {
                self.marks = true;
                self.page = None;
            }
            Some(Deed::Copy) => self.hint = copy(context),
            Some(Deed::Way(name)) => {
                log(context, &format!("the way to {name} is asked for"));
                self.way_to = Some(name);
                self.page = None;
            }
            Some(Deed::Ask(ask, words)) => {
                context.ask_group(&ask);
                if matches!(ask, GroupAsk::GoTo(_)) {
                    self.page = None;
                } else {
                    self.turn_to(Page::Main);
                    self.hint = words;
                }
            }
            Some(Deed::Reporting) => self.turn_to(Page::Reporting),
            Some(Deed::ReportFor(name)) => self.turn_to(Page::Reasons(name)),
            Some(Deed::Say(line, words)) => {
                context.say(&line);
                if words.is_empty() {
                    self.page = None;
                } else {
                    self.turn_to(Page::Main);
                    self.hint = words;
                }
            }
            None => {}
        }
    }

    /// Names a few at a time, each with what it does, and a line for the next few.
    fn few(&self, all: Vec<(String, Deed)>) -> Vec<(String, Deed)> {
        if all.len() <= NAMES_A_PAGE {
            return all;
        }
        let shown = NAMES_A_PAGE - 1;
        let pages = all.len().div_ceil(shown);
        let page = self.from / shown % pages;
        let mut few: Vec<_> = all.into_iter().skip(page * shown).take(shown).collect();
        few.push((format!("More, {} of {pages}", page + 1), Deed::More));
        few
    }

    /// What can be chosen, in the order of its numbers.
    fn offers(&self, known: &Known<'_>) -> Vec<(String, Deed)> {
        let group = known.group;
        match self.page.as_ref().unwrap_or(&Page::Main) {
            Page::Main => {
                let friends = group.members.iter().map(|member| {
                    let words = match (member.at, known.here) {
                        (Some((at, activity)), Some(here)) => format!(
                            "{}: {} away, {}",
                            member.name,
                            far(great_circle_distance_m(here, geodetic(at))),
                            activity.words()
                        ),
                        _ => format!("{}: hidden", member.name),
                    };
                    (words, Deed::About(member.name.clone()))
                });
                let mut offers = self.few(friends.collect());
                if let Some(name) = group.asked_by.last() {
                    offers.push((
                        format!("Join the group of {name}"),
                        Deed::Ask(GroupAsk::Join(name.clone()), String::new()),
                    ));
                }
                if !known.others.is_empty() {
                    offers.push(("Ask someone here into your group".to_owned(), Deed::Asking));
                }
                offers.push(("Copy the invitation for a friend".to_owned(), Deed::Copy));
                offers.push(("Hide, leave or renew the invitation".to_owned(), Deed::Own));
                if known.watches {
                    offers.push((
                        "Play yourself again".to_owned(),
                        Deed::Say("/play".to_owned(), String::new()),
                    ));
                }
                offers
            }
            Page::Asking => {
                let others = known.others.iter().map(|name| {
                    (
                        (*name).to_owned(),
                        Deed::Ask(
                            GroupAsk::Invite((*name).to_owned()),
                            format!("{name} is asked into your group"),
                        ),
                    )
                });
                let mut offers = self.few(others.collect());
                offers.push(("Back to your friends".to_owned(), Deed::Back));
                offers
            }
            Page::Own => {
                let mut offers = vec![(
                    if group.hides {
                        "Show friends where you are"
                    } else {
                        "Hide where you are from friends"
                    }
                    .to_owned(),
                    Deed::Ask(
                        GroupAsk::Hide(!group.hides),
                        if group.hides {
                            "Friends see where you are"
                        } else {
                            "Friends do not see where you are"
                        }
                        .to_owned(),
                    ),
                )];
                offers.push((
                    "Make a new invitation: the old one is void".to_owned(),
                    Deed::Ask(
                        GroupAsk::Renew,
                        "Your invitation is a new one, the old one is void".to_owned(),
                    ),
                ));
                offers.push(("Mark the place you look at".to_owned(), Deed::Mark));
                if !known.others.is_empty() || !group.members.is_empty() {
                    offers.push(("Report a player".to_owned(), Deed::Reporting));
                }
                if !group.members.is_empty() {
                    offers.push((
                        "Leave the group".to_owned(),
                        Deed::Ask(GroupAsk::Leave, "You left the group".to_owned()),
                    ));
                }
                offers.push(("Back to your friends".to_owned(), Deed::Back));
                offers
            }
            Page::Friend(name) => {
                let member = group.members.iter().find(|member| member.name == *name);
                let mut offers = Vec::new();
                if member.is_some_and(|member| member.at.is_some()) {
                    offers.push(("Show the way there".to_owned(), Deed::Way(name.clone())));
                    offers.push((
                        "Take a cab there".to_owned(),
                        Deed::Ask(GroupAsk::GoTo(name.clone()), String::new()),
                    ));
                    offers.push((
                        "Watch them instead of playing".to_owned(),
                        Deed::Say(format!("/watch {name}"), String::new()),
                    ));
                }
                offers.push(("Back to your friends".to_owned(), Deed::Back));
                offers
            }
            Page::Reporting => {
                let friends = group.members.iter().map(|member| member.name.as_str());
                let names = known.others.iter().copied().chain(friends);
                let names = names.map(|name| (name.to_owned(), Deed::ReportFor(name.to_owned())));
                let mut offers = self.few(names.collect());
                offers.push(("Back to your friends".to_owned(), Deed::Back));
                offers
            }
            Page::Reasons(name) => {
                let reasons = REASONS.iter().map(|reason| {
                    (
                        (*reason).to_owned(),
                        Deed::Say(
                            format!("/report {name} {reason}"),
                            format!("{name} is reported"),
                        ),
                    )
                });
                let mut offers: Vec<_> = reasons.collect();
                offers.push(("Back to your friends".to_owned(), Deed::Back));
                offers
            }
        }
    }

    /// The open list: a heading, what there is to say, and the choices.
    fn lines(&self, known: &Known<'_>) -> Vec<String> {
        let page = self.page.as_ref().unwrap_or(&Page::Main);
        let heading = match page {
            Page::Main => "Friends".to_owned(),
            Page::Asking => "Who shall join your group?".to_owned(),
            Page::Own => "You and your group".to_owned(),
            Page::Friend(name) => name.clone(),
            Page::Reporting => "Whom do you report?".to_owned(),
            Page::Reasons(name) => format!("What did {name} do?"),
        };
        let hint = if !self.hint.is_empty() {
            self.hint.clone()
        } else if known.group.members.is_empty() {
            "Whoever comes with your invitation starts beside you".to_owned()
        } else if known.group.hides {
            "Friends do not see where you are".to_owned()
        } else {
            "Say /g and some words to talk to your group only".to_owned()
        };
        let mut lines = vec![heading, hint];
        let offers = self.offers(known).into_iter().enumerate();
        lines.extend(offers.map(|(place, (words, _))| format!("{} {words}", place + 1)));
        lines.push("0 Back to the game".to_owned());
        lines
    }
}

/// The name the player goes by, or empty.
fn own_name<'a>(context: &'a ClientContext<'_>) -> &'a str {
    let welcome = context.session.welcome.as_ref();
    welcome.map_or("", |welcome| welcome.name.as_str())
}

/// Where the player is.
fn here(context: &ClientContext<'_>) -> Option<Geodetic> {
    let own: NetId = context.status?.follow?;
    let mut entities = context.snapshot.entities.iter();
    let figure = entities.find(|entity| entity.id == own)?;
    Some(Geodetic::from_ecef(figure.transform.translation))
}

fn known<'a>(context: &'a ClientContext<'_>) -> Known<'a> {
    let own = own_name(context);
    let group = &context.session.group;
    let others = context.session.roster.members.iter();
    Known {
        group,
        others: others
            .map(|(name, _)| name.as_str())
            .filter(|name| *name != own && group.members.iter().all(|member| member.name != *name))
            .collect(),
        here: here(context),
        // Who came to watch and finds nobody to watch follows nobody.
        watches: (context.status)
            .is_some_and(|status| !status.watches.is_empty() || status.follow.is_none()),
    }
}

/// Copies what a friend needs to come here. Returns what to tell the player.
fn copy(context: &mut ClientContext<'_>) -> String {
    let session = context.session;
    let invitation = &session.group.invitation;
    let way_in = if session.way_in.is_empty() {
        invitation.clone()
    } else {
        session.way_in.replace(INVITATION_GAP, invitation)
    };
    match context.ports.platform.copy_text(&way_in) {
        Ok(()) => {
            log(context, "the invitation is copied");
            "Copied. Send it to a friend, and they start beside you".to_owned()
        }
        Err(error) => {
            log(context, &format!("the invitation is not copied: {error}"));
            format!("It cannot be copied here. Your invitation is {invitation}")
        }
    }
}

fn log(context: &mut ClientContext<'_>, words: &str) {
    context
        .ports
        .telemetry
        .log(Severity::Info, "earth_viewer", &format!("group: {words}"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_session::PlayerActivity;

    fn at(latitude_deg: f64) -> GroupPlace {
        GroupPlace {
            latitude_rad: latitude_deg.to_radians(),
            longitude_rad: (-118.5_f64).to_radians(),
            height_m: 0.0,
        }
    }

    fn friend(name: &str) -> GroupMember {
        GroupMember {
            name: name.to_owned(),
            figure: None,
            at: Some((at(34.001), PlayerActivity::Driving)),
        }
    }

    fn group(friends: &[&str]) -> GroupNews {
        GroupNews {
            invitation: "abcdefghjkmnpqrs".to_owned(),
            members: friends.iter().map(|name| friend(name)).collect(),
            ..GroupNews::default()
        }
    }

    fn lines(layer: &FriendLayer, group: &GroupNews, others: &[&str]) -> Vec<String> {
        layer.lines(&Known {
            group,
            others: others.to_vec(),
            here: Some(Geodetic::from_degrees(34.0, -118.5, 0.0)),
            watches: false,
        })
    }

    #[test]
    fn the_list_says_how_far_friends_are_and_what_they_do() {
        let layer = FriendLayer::default();
        let mut group = group(&["Ann", "Bo"]);
        group.members[1].at = None;
        let lines = lines(&layer, &group, &[]);
        assert_eq!(lines[2], "1 Ann: 111 m away, driving");
        assert_eq!(lines[3], "2 Bo: hidden");
    }

    #[test]
    fn no_list_is_longer_than_a_low_screen_is_high() {
        let mut layer = FriendLayer::default();
        let mut group = group(&["A", "B", "C", "D", "E"]);
        group.asked_by = vec!["F".to_owned(), "G".to_owned()];
        for page in [
            Page::Main,
            Page::Asking,
            Page::Own,
            Page::Friend("A".to_owned()),
        ] {
            layer.turn_to(page);
            let lines = lines(&layer, &group, &["H", "I", "J", "K"]);
            assert!(lines.len() <= 10, "{lines:?}");
        }
    }

    #[test]
    fn more_goes_round_through_all_friends() {
        let mut layer = FriendLayer::default();
        let group = group(&["A", "B", "C", "D", "E"]);
        let mut seen = BTreeSet::new();
        for _ in 0..3 {
            let lines = lines(&layer, &group, &[]);
            for line in &lines {
                if let Some((name, _)) = line.split_once(": ") {
                    seen.insert(name.to_owned());
                }
            }
            layer.from += NAMES_A_PAGE - 1;
        }
        assert_eq!(seen.len(), 5, "{seen:?}");
        assert!(lines(&layer, &group, &[])[2].contains("A:"));
    }

    #[test]
    fn what_changes_in_a_group_is_told_once() {
        let here = Some(Geodetic::from_degrees(34.0, -118.5, 0.0));
        let alone = group(&[]);
        let told = |was: Option<&GroupNews>, is: &GroupNews| {
            news(was, is, "Me", here, " Press Y to see your friends")
        };
        assert!(told(None, &alone).is_empty());
        let mut both = group(&["Ann"]);
        assert_eq!(told(Some(&alone), &both), ["You are in a group with Ann"]);
        let three = group(&["Ann", "Bo"]);
        assert_eq!(told(Some(&both), &three), ["Bo joined your group"]);
        assert_eq!(told(Some(&three), &both), ["Bo left your group"]);
        assert_eq!(
            told(Some(&three), &alone),
            ["You are in a group of your own now"]
        );
        let before = both.clone();
        for by in ["Me", "Ann"] {
            both.marks.push(GroupMark {
                by: by.to_owned(),
                at: at(34.01),
            });
        }
        assert_eq!(
            told(Some(&before), &both),
            ["Ann marked a place, 1.11 km away"]
        );
        assert!(told(Some(&both), &both).is_empty());
        let mut asked = alone.clone();
        asked.asked_by.push("Bo".to_owned());
        assert_eq!(
            told(Some(&alone), &asked),
            ["Bo asks you into their group. Press Y to see your friends"]
        );
    }

    #[test]
    fn words_of_a_friend_beside_a_mark_do_not_cover_each_other() {
        let screen = Viewport {
            width_px: 1_280,
            height_px: 720,
            scale_factor: 1.0,
        };
        let from = Geodetic::from_degrees(34.0, -118.5, 0.0);
        let there = Geodetic::from_degrees(34.001, -118.5, 0.0);
        let pose = crate::earth::CameraPose::from_degrees(34.0, -118.5, 2.0, 0.0, 0.0);
        let view = crate::earth::FlyCamera::new(pose).view(screen);
        let places = [
            ("Ann".to_owned(), there, false),
            ("Ann's mark".to_owned(), there, true),
        ];
        let widgets = signs(&places, from, &view, screen, false);
        let words: Vec<[f32; 4]> = [1, 3]
            .iter()
            .filter_map(|place| covers(widgets.get(*place)?))
            .collect();
        assert_eq!(words.len(), 2);
        assert!(!overlap(&words[0], &words[1]), "{words:?}");
        // One close by has their name over their head like everybody.
        let near = [("Ann".to_owned(), from, false)];
        assert!(signs(&near, from, &view, screen, false).is_empty());
    }

    #[test]
    fn a_look_meets_the_ground_or_the_wall_before_it_and_the_sky_nowhere() {
        let eye = Geodetic::from_degrees(34.0, -118.5, 10.0);
        let up = eye.to_ecef().try_normalize().unwrap();
        let east = DVec3::Z.cross(up).try_normalize().unwrap();
        let level = |_: f64, _: f64| Some(0.0);
        let no_wall = |_: Geodetic, _: Geodetic| None;
        // Down one in ten: the ground is 100 m on.
        let down = (east - up * 0.1).try_normalize().unwrap();
        let met = looked_at(eye.to_ecef(), down, &level, &no_wall).unwrap();
        let away = great_circle_distance_m(eye, met);
        assert!((away - 100.0).abs() < 1.5, "{away}");
        assert!(met.height_m.abs() < 0.05, "{}", met.height_m);
        let wall = |_: Geodetic, _: Geodetic| Some(30.0);
        let met = looked_at(eye.to_ecef(), down, &level, &wall).unwrap();
        assert!((great_circle_distance_m(eye, met) - 29.9).abs() < 0.5);
        assert_eq!(looked_at(eye.to_ecef(), up, &level, &no_wall), None);
    }
}
