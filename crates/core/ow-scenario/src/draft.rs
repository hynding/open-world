//! A challenge that is being laid out: places one after the other, a vehicle
//! to reach them in and times to beat.
//!
//! Whoever makes one goes where it is to lead and puts a place down there.
//! The draft knows nothing of keys or screens. It writes itself out as a
//! [`Scenario`] like any other, and reads one back to go on with it.

use crate::sharing::MAX_TITLE_CHARS;
use crate::{Activity, Goal, Medal, Prop, PropKind, Scenario, Start, Step, Timing, distance_m};

/// The most places a challenge made in the game has, with its start line.
pub const MAX_PLACES: usize = 40;
/// How near counts as having reached a place, in metres, as offered.
const SIZES_M: [f64; 5] = [5.0, 8.0, 12.0, 20.0, 40.0];
/// How much longer than the best time of whoever made it a gold medal allows.
const GOLD_SHARE: f64 = 1.05;
/// How much longer than gold silver and bronze allow.
const SILVER_SHARE: f64 = 1.25;
const BRONZE_SHARE: f64 = 1.6;
/// How long an attempt may take: so many times the time for gold, and so many seconds.
const LIMIT: (f64, f64) = (2.5, 30.0);
/// How much one press makes the time for gold longer or shorter.
const TIME_STEP_SHARE: f64 = 0.05;
/// The shortest time for gold, in seconds.
const LEAST_GOLD_S: f64 = 3.0;
/// How long turning at each place takes, in seconds, where nobody has tried.
const TURN_S: f64 = 1.0;
/// How far outside the start line players begin at least, in metres, where there is room.
const BEFORE_LINE_M: f64 = 2.0;
/// How many digits a latitude and a longitude are kept with: to the decimetre.
const PLACE_DIGITS: f64 = 1e6;

/// One place of a draft.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DraftPlace {
    /// Latitude in degrees.
    pub latitude_deg: f64,
    /// Longitude in degrees.
    pub longitude_deg: f64,
    /// The compass direction whoever put it there faced, in degrees clockwise from north.
    pub heading_deg: f64,
    /// How high they stood, in metres above the ellipsoid, if that is known.
    pub height_m: Option<f64>,
    /// How they were going.
    pub activity: Activity,
}

impl DraftPlace {
    fn at(&self) -> (f64, f64) {
        (self.latitude_deg, self.longitude_deg)
    }
}

/// A challenge being laid out.
#[derive(Debug, Clone, PartialEq)]
pub struct Draft {
    /// What it is called.
    pub title: String,
    /// Who makes it.
    pub author: String,
    start: Option<Start>,
    places: Vec<DraftPlace>,
    vehicle: Option<PropKind>,
    size_m: f64,
    gold_s: Option<f64>,
    tried_s: Option<f64>,
}

/// A number rounded to what a scenario file needs.
fn rounded(value: f64, digits: f64) -> f64 {
    (value * digits).round() / digits
}

/// How fast a vehicle goes along a course, in metres per second, for a guess at its time.
fn pace_m_s(kind: PropKind) -> f64 {
    match kind {
        PropKind::Car => 12.0,
        PropKind::Motorcycle => 13.0,
        PropKind::Bicycle => 6.0,
        PropKind::Boat => 10.0,
        PropKind::Aeroplane => 45.0,
        PropKind::Helicopter => 35.0,
        PropKind::Dinghy => 3.0,
        PropKind::JetSki => 14.0,
        PropKind::Seaplane => 35.0,
        PropKind::Paddleboard => 1.5,
        PropKind::Windsurfer => 6.0,
        PropKind::DirtBike => 10.0,
        PropKind::Kayak => 2.2,
        PropKind::Jet => 110.0,
        PropKind::HeavyHelicopter => 40.0,
    }
}

/// What a player is told to do to get into a vehicle.
pub(crate) fn getting_in(kind: PropKind) -> &'static str {
    match kind {
        PropKind::Car => "Get in the car.",
        PropKind::Motorcycle => "Get on the motorcycle.",
        PropKind::Bicycle => "Get on the bicycle.",
        PropKind::Boat => "Take the helm of the boat.",
        PropKind::Aeroplane => "Get in the aeroplane.",
        PropKind::Helicopter => "Get in the helicopter.",
        PropKind::Dinghy => "Get in the dinghy.",
        PropKind::JetSki => "Get on the jet ski.",
        PropKind::Seaplane => "Get in the seaplane.",
        PropKind::Paddleboard => "Get on the paddleboard.",
        PropKind::Windsurfer => "Get on the windsurfing board.",
        PropKind::DirtBike => "Get on the dirt bike.",
        PropKind::Kayak => "Get in the kayak.",
        PropKind::Jet => "Get in the jet.",
        PropKind::HeavyHelicopter => "Get in the heavy helicopter.",
    }
}

/// The short name of a challenge that goes by a title: small letters, digits and dashes.
pub(crate) fn id_of(title: &str) -> String {
    let mut id = String::new();
    for letter in title.chars() {
        if letter.is_ascii_alphanumeric() {
            id.push(letter.to_ascii_lowercase());
        } else if !id.is_empty() && !id.ends_with('-') {
            id.push('-');
        }
    }
    let id = id.trim_end_matches('-');
    if title.is_ascii() && !id.is_empty() {
        return id.to_owned();
    }
    // Titles that differ only in letters outside ASCII are told apart by a number.
    let number = title.bytes().fold(0x811c_9dc5_u32, |digest, byte| {
        (digest ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    let id = if id.is_empty() { "challenge" } else { id };
    format!("{id}-{number:08x}")
}

impl Draft {
    /// A draft with no places yet.
    pub fn new(title: &str, author: &str) -> Self {
        Self {
            title: title.to_owned(),
            author: author.to_owned(),
            start: None,
            places: Vec::new(),
            vehicle: None,
            size_m: SIZES_M[0],
            gold_s: None,
            tried_s: None,
        }
    }

    /// The places so far; the first is the start line.
    pub fn places(&self) -> &[DraftPlace] {
        &self.places
    }

    /// The vehicle that stands ready at the start line, if one does.
    pub fn vehicle(&self) -> Option<PropKind> {
        self.vehicle
    }

    /// How near counts as having reached a place, in metres.
    pub fn size_m(&self) -> f64 {
        self.size_m
    }

    /// The best time of whoever made it, in seconds, once they have finished it as it is now.
    pub fn tried_s(&self) -> Option<f64> {
        self.tried_s
    }

    /// The least that lies between two places one after the other, in metres: a place that
    /// touches the last is reached as soon as it is asked for.
    fn apart_m(&self) -> f64 {
        self.size_m * 2.0
    }

    /// Times are of the course as it was.
    fn changed(&mut self) {
        self.gold_s = None;
        self.tried_s = None;
    }

    /// Puts the next place down. `begins` is where a player stands before a start line that is
    /// put there now, and `vehicle` what they are in. Fails, with words for the player, where
    /// there cannot be one.
    pub fn add(
        &mut self,
        place: DraftPlace,
        begins: Start,
        vehicle: Option<PropKind>,
    ) -> Result<(), &'static str> {
        if self.places.len() >= MAX_PLACES {
            return Err("That is as many places as a challenge has");
        }
        match self.places.last() {
            Some(last) if distance_m(last.at(), place.at()) < self.apart_m() => {
                return Err("That is too near the last place");
            }
            Some(_) => {}
            None => {
                self.start = Some(begins);
                if vehicle.is_some() {
                    self.vehicle = vehicle;
                }
                if self.vehicle.is_some() {
                    self.size_m = self.size_m.max(SIZES_M[1]);
                }
            }
        }
        self.places.push(place);
        self.changed();
        Ok(())
    }

    /// Takes the last place away again. Returns whether there was one.
    pub fn take_back(&mut self) -> bool {
        let had = self.places.pop().is_some();
        if had {
            self.changed();
        }
        had
    }

    /// Has the next vehicle stand at the start line, or none after the last.
    pub fn next_vehicle(&mut self) {
        let place = self
            .vehicle
            .and_then(|vehicle| PropKind::ALL.iter().position(|kind| *kind == vehicle));
        self.vehicle = PropKind::ALL
            .get(place.map_or(0, |place| place + 1))
            .copied();
        self.changed();
    }

    /// Makes the places larger, or as small as they get after the largest. Sizes at which two
    /// places would touch are passed over.
    pub fn next_size(&mut self) {
        let fits = |size_m: f64| {
            self.places
                .windows(2)
                .all(|pair| distance_m(pair[0].at(), pair[1].at()) >= size_m * 2.0)
        };
        let larger = SIZES_M
            .into_iter()
            .find(|size_m| *size_m > self.size_m && fits(*size_m));
        let size_m = larger.unwrap_or(SIZES_M[0]);
        if size_m != self.size_m {
            self.size_m = size_m;
            self.changed();
        }
    }

    /// How long the course is from place to place, in metres.
    pub fn length_m(&self) -> f64 {
        self.places
            .windows(2)
            .map(|pair| distance_m(pair[0].at(), pair[1].at()))
            .sum()
    }

    /// A guess at how long the course takes, in seconds.
    fn guess_s(&self) -> f64 {
        let legs = self.places.windows(2);
        legs.map(|pair| {
            let pace_m_s = match (self.vehicle, pair[1].activity) {
                (Some(vehicle), _) => pace_m_s(vehicle),
                (None, Activity::Swimming) => 1.2,
                (None, Activity::Airborne) => 25.0,
                (None, _) => 4.5,
            };
            distance_m(pair[0].at(), pair[1].at()) / pace_m_s + TURN_S
        })
        .sum()
    }

    /// The longest time that earns gold, in whole seconds: what was chosen, or else what the
    /// maker's own time makes it, or else a guess.
    pub fn gold_s(&self) -> f64 {
        self.gold_s
            .or(self.tried_s.map(|tried_s| (tried_s * GOLD_SHARE).ceil()))
            .unwrap_or_else(|| self.guess_s().ceil())
            .max(LEAST_GOLD_S)
    }

    /// Makes the time for gold a step longer, or shorter. Silver and bronze go with it.
    pub fn change_gold(&mut self, longer: bool) {
        let gold_s = self.gold_s();
        let step_s = (gold_s * TIME_STEP_SHARE).ceil();
        let gold_s = if longer {
            gold_s + step_s
        } else {
            gold_s - step_s
        };
        self.gold_s = Some(gold_s.max(LEAST_GOLD_S));
    }

    /// Has the time for gold follow from the maker's own time again.
    pub fn forget_gold(&mut self) {
        self.gold_s = None;
    }

    /// What each medal asks for and how long an attempt may take.
    pub fn timing(&self) -> Timing {
        let gold_s = self.gold_s();
        let medals = [
            (Medal::Gold, 1.0),
            (Medal::Silver, SILVER_SHARE),
            (Medal::Bronze, BRONZE_SHARE),
        ];
        Timing {
            limit_s: Some((gold_s * LIMIT.0 + LIMIT.1).ceil()),
            medals_s: medals.map(|(_, share)| Some((gold_s * share).ceil())),
        }
    }

    /// Notes that whoever makes the draft finished it in so many seconds. The best is kept.
    pub fn tried(&mut self, seconds: f64) {
        if seconds.is_finite() && seconds > 0.0 {
            let best_s = self.tried_s.map_or(seconds, |tried_s| tried_s.min(seconds));
            self.tried_s = Some(rounded(best_s, 100.0));
        }
    }

    /// The short name the challenge goes by.
    pub fn id(&self) -> String {
        id_of(self.title.trim())
    }

    /// The draft as a challenge to play, or what is missing, in words for the player.
    pub fn scenario(&self) -> Result<Scenario, &'static str> {
        let (Some(first), Some(start)) = (self.places.first(), self.start) else {
            return Err("Put a start line down first");
        };
        if self.places.len() < 2 {
            return Err("Put a place to reach down first");
        }
        let plain = |text: &str| -> String {
            let one_line = text.trim().chars().filter(|letter| !letter.is_control());
            one_line.take(MAX_TITLE_CHARS).collect()
        };
        let title = plain(&self.title);
        if title.is_empty() {
            return Err("Give the challenge a name first");
        }
        let step = |place: &DraftPlace, within_m: f64, text: String| {
            let goal = Goal::Reach {
                latitude_deg: rounded(place.latitude_deg, PLACE_DIGITS),
                longitude_deg: rounded(place.longitude_deg, PLACE_DIGITS),
                within_m,
                // A race on foot is run.
                on_foot: self.vehicle.is_none() && place.activity == Activity::OnFoot,
            };
            Step::new(text, goal, String::new())
        };
        // The start line stays clear of where players begin, however large the places are:
        // the clock is to run once they set off.
        let begins_m = distance_m((start.latitude_deg, start.longitude_deg), first.at());
        let line_m = if begins_m > SIZES_M[0] + BEFORE_LINE_M {
            rounded(self.size_m.min(begins_m - BEFORE_LINE_M), 10.0)
        } else {
            self.size_m
        };
        let mut steps = vec![step(first, line_m, "Go to the start line.".to_owned())];
        if let Some(vehicle) = self.vehicle {
            let text = getting_in(vehicle).to_owned();
            steps.push(Step::new(text, Goal::Enter, String::new()));
        }
        let last = self.places.len() - 1;
        for (number, place) in self.places.iter().enumerate().skip(1) {
            steps.push(step(
                place,
                self.size_m,
                if number == last {
                    "On to the finish.".to_owned()
                } else {
                    format!("On to place {number} of {last}.")
                },
            ));
        }
        let props = self.vehicle.map(|kind| Prop {
            kind,
            latitude_deg: rounded(first.latitude_deg, PLACE_DIGITS),
            longitude_deg: rounded(first.longitude_deg, PLACE_DIGITS),
            heading_deg: rounded(first.heading_deg, 10.0),
            deck_m: first.height_m.map(|height_m| rounded(height_m, 100.0)),
            lies_low: false,
            is_towed: false,
        });
        Ok(Scenario {
            id: id_of(&title),
            title,
            author: plain(&self.author),
            start: Some(Start {
                latitude_deg: rounded(start.latitude_deg, PLACE_DIGITS),
                longitude_deg: rounded(start.longitude_deg, PLACE_DIGITS),
                heading_deg: rounded(start.heading_deg, 10.0),
                aloft_m: start.aloft_m.map(|aloft_m| rounded(aloft_m, 1.0)),
                deck_m: start.deck_m.map(|deck_m| rounded(deck_m, 100.0)),
            }),
            steps,
            timing: self.timing(),
            tried_s: self.tried_s,
            props: props.into_iter().collect(),
            ..Scenario::default()
        })
    }

    /// The draft that a challenge made in the game was written out from. `None` for a
    /// scenario that has more to it than a draft holds.
    pub fn of(scenario: &Scenario) -> Option<Self> {
        let vehicle = scenario.props.first().copied();
        if scenario.props.len() > 1
            || !scenario.script.is_empty()
            || !scenario.rules.is_empty()
            || scenario.steps.len() > MAX_PLACES + 1
        {
            return None;
        }
        let mut places = Vec::new();
        let mut size_m = SIZES_M[0];
        for (number, step) in scenario.steps.iter().enumerate() {
            match step.goal {
                Goal::Enter if number == 1 && vehicle.is_some() => {}
                Goal::Reach {
                    latitude_deg,
                    longitude_deg,
                    within_m,
                    on_foot,
                } => {
                    size_m = within_m;
                    places.push(DraftPlace {
                        latitude_deg,
                        longitude_deg,
                        heading_deg: vehicle.map_or(0.0, |prop| prop.heading_deg),
                        height_m: vehicle.and_then(|prop| prop.deck_m),
                        activity: match vehicle {
                            Some(_) => Activity::Driving,
                            None if on_foot => Activity::OnFoot,
                            // Whether they swam or flew is not kept: the time is.
                            None => Activity::Swimming,
                        },
                    });
                }
                _ => return None,
            }
        }
        // The height at the start line is no other place's.
        for place in places.iter_mut().skip(1) {
            place.height_m = None;
        }
        let gold_s = scenario.timing.medal_s(Medal::Gold);
        let mut draft = Self {
            title: scenario.title.clone(),
            author: scenario.author.clone(),
            start: Some(scenario.start?),
            places,
            vehicle: vehicle.map(|prop| prop.kind),
            size_m,
            gold_s: None,
            tried_s: scenario.tried_s,
        };
        if gold_s.is_some_and(|gold_s| gold_s != draft.gold_s()) {
            draft.gold_s = gold_s;
        }
        Some(draft)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(north_m: f64, activity: Activity) -> DraftPlace {
        DraftPlace {
            latitude_deg: 34.01 + north_m / 111_195.0,
            longitude_deg: -118.5,
            heading_deg: 0.0,
            height_m: Some(12.0),
            activity,
        }
    }

    fn begins(north_m: f64) -> Start {
        Start {
            latitude_deg: 34.01 + north_m / 111_195.0,
            longitude_deg: -118.5,
            heading_deg: 0.0,
            aloft_m: None,
            deck_m: Some(12.0),
        }
    }

    fn run(places: &[f64], vehicle: Option<PropKind>) -> Draft {
        let mut draft = Draft::new("Pier dash", "Ann");
        let activity = vehicle.map_or(Activity::OnFoot, |_| Activity::Driving);
        for north_m in places {
            let added = draft.add(place(*north_m, activity), begins(north_m - 10.0), vehicle);
            assert_eq!(added, Ok(()));
        }
        draft
    }

    #[test]
    fn a_run_on_foot_becomes_a_challenge_a_server_takes() {
        let draft = run(&[0.0, 100.0, 40.0], None);
        assert!((draft.length_m() - 160.0).abs() < 0.5);
        let scenario = draft.scenario().unwrap();
        assert_eq!(scenario.id, "pier-dash");
        assert_eq!(scenario.steps.len(), 3);
        assert_eq!(scenario.steps[2].text, "On to the finish.");
        let on_foot = |step: &Step| matches!(step.goal, Goal::Reach { on_foot: true, .. });
        assert!(scenario.steps.iter().all(on_foot));
        assert!(scenario.props.is_empty());
        let sent = Scenario::from_player(&scenario.to_text()).unwrap();
        assert_eq!(sent, scenario);
        assert_eq!(Draft::of(&sent).unwrap().scenario().unwrap(), scenario);
    }

    #[test]
    fn the_vehicle_someone_is_in_stands_at_the_start_line() {
        let draft = run(&[0.0, 200.0], Some(PropKind::Car));
        let scenario = draft.scenario().unwrap();
        assert_eq!(scenario.steps[1].goal, Goal::Enter);
        assert_eq!(scenario.steps[1].text, "Get in the car.");
        assert_eq!(scenario.props[0].kind, PropKind::Car);
        assert_eq!(scenario.props[0].deck_m, Some(12.0));
        // However large the places are, they stand outside the start line, so that no clock
        // runs before they set off.
        let mut large = draft.clone();
        while large.size_m() < 40.0 {
            large.next_size();
        }
        for draft in [&draft, &large] {
            let scenario = draft.scenario().unwrap();
            let start = scenario.start.unwrap();
            let from = (start.latitude_deg, start.longitude_deg);
            let Goal::Reach { within_m, .. } = scenario.steps[0].goal else {
                panic!("the first step leads to the start line");
            };
            assert!(distance_m(from, draft.places()[0].at()) > within_m + 1.0);
        }
        let sent = Scenario::from_player(&scenario.to_text()).unwrap();
        assert_eq!(Draft::of(&sent).unwrap().scenario().unwrap(), scenario);
    }

    #[test]
    fn places_do_not_touch_whatever_their_size() {
        let mut draft = run(&[0.0], None);
        let near = draft.add(place(6.0, Activity::OnFoot), begins(0.0), None);
        assert_eq!(near, Err("That is too near the last place"));
        assert!(draft.scenario().is_err());
        draft
            .add(place(18.0, Activity::OnFoot), begins(0.0), None)
            .unwrap();
        draft.next_size();
        assert_eq!(draft.size_m(), 8.0);
        // Twelve metres each would touch.
        draft.next_size();
        assert_eq!(draft.size_m(), 5.0);
        assert!(draft.take_back() && draft.take_back() && !draft.take_back());
        for number in 0..MAX_PLACES {
            let at = place(number as f64 * 20.0, Activity::OnFoot);
            draft.add(at, begins(0.0), None).unwrap();
        }
        let one_more = place(-100.0, Activity::OnFoot);
        assert!(draft.add(one_more, begins(0.0), None).is_err());
        Scenario::from_player(&draft.scenario().unwrap().to_text()).unwrap();
    }

    #[test]
    fn medals_follow_from_the_makers_own_time() {
        let mut draft = run(&[0.0, 89.0], None);
        assert_eq!(draft.gold_s(), 21.0);
        draft.tried(20.0);
        draft.tried(22.0);
        assert_eq!((draft.tried_s(), draft.gold_s()), (Some(20.0), 21.0));
        draft.change_gold(false);
        assert_eq!(draft.gold_s(), 19.0);
        draft.change_gold(true);
        draft.change_gold(true);
        assert_eq!(draft.gold_s(), 21.0);
        for _ in 0..40 {
            draft.change_gold(false);
        }
        assert_eq!(draft.gold_s(), LEAST_GOLD_S);
        Scenario::from_player(&draft.scenario().unwrap().to_text()).unwrap();
        draft.forget_gold();
        assert_eq!(draft.gold_s(), 21.0);
        // Another vehicle is another race.
        draft.next_vehicle();
        assert_eq!(
            (draft.vehicle(), draft.tried_s()),
            (Some(PropKind::Car), None)
        );
        for _ in PropKind::ALL {
            draft.next_vehicle();
        }
        assert_eq!(draft.vehicle(), None);
    }

    #[test]
    fn titles_make_short_names() {
        assert_eq!(id_of("Pier dash, no. 2!"), "pier-dash-no-2");
        assert!(id_of("Año").starts_with("a-o-"));
        assert_ne!(id_of("海"), id_of("山"));
        assert!(id_of("海").starts_with("challenge-"));
    }

    #[test]
    fn a_scenario_with_more_to_it_is_no_draft() {
        for text in [
            "scenario a\nstart 1 1 0\nstep travel 5 | Walk.\n",
            "scenario a\nstep reach 1 1 5 | There.\n",
            "scenario a\nstart 1 1 0\nrule x.y 2\nstep reach 1 1 5 | There.\n",
        ] {
            assert_eq!(Draft::of(&Scenario::parse(text).unwrap()), None);
        }
    }
}
