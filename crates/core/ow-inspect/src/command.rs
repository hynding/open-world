//! What can be typed into the console.
//!
//! A line is a word and what it takes, with spaces between: `set fuel 50%`, `weather rain`,
//! `near tree 40`. [`COMMANDS`] lists them all with what each does.

/// The longest line the console takes, in bytes.
pub const MOST_LINE_BYTES: usize = 200;
/// How many letters may be wrong in a word for the right one to be offered.
const MOST_WRONG: usize = 2;
/// The most ticks a world is stepped on at once.
const MOST_STEPS: f64 = 3_600.0;
/// How far around somebody things are listed at most, in metres.
const MOST_NEAR_M: f64 = 2_000.0;
/// How many of an item are given at most at once.
const MOST_GIVEN: f64 = 100.0;

/// What a command takes of whoever gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Needs {
    /// Nothing but that they may look at all.
    Look,
    /// That they may see what is not in plain sight.
    Everything,
    /// That they may change the world.
    Change,
    /// That the world is their own and runs on their device.
    OwnWorld,
}

/// A command, as it is explained.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandHelp {
    /// The word it begins with.
    pub word: &'static str,
    /// What comes after that, for a reader; what is in brackets may be left out.
    pub takes: &'static str,
    /// What it does, in a few words.
    pub says: &'static str,
    /// Who may give it.
    pub needs: Needs,
}

const fn it(
    word: &'static str,
    takes: &'static str,
    says: &'static str,
    needs: Needs,
) -> CommandHelp {
    CommandHelp {
        word,
        takes,
        says,
        needs,
    }
}

/// Every command there is.
pub const COMMANDS: [CommandHelp; 54] = [
    it(
        "help",
        "[command]",
        "lists the commands, or explains one",
        Needs::Look,
    ),
    it(
        "leave",
        "",
        "lets go of the thing you hold on to",
        Needs::Look,
    ),
    it("keep", "", "holds on to the thing you look at", Needs::Look),
    it("me", "", "takes yourself", Needs::Look),
    it("mine", "", "takes what you drive or ride", Needs::Look),
    it("count", "", "how many of everything there are", Needs::Look),
    it("ports", "", "which library does what", Needs::Look),
    it(
        "budget",
        "[name] [number]",
        "what may be used up, and how much is; changes one",
        Needs::Look,
    ),
    it(
        "near",
        "[kind] [metres]",
        "lists what is around you",
        Needs::Everything,
    ),
    it(
        "pick",
        "number",
        "takes one from the last list",
        Needs::Everything,
    ),
    it(
        "find",
        "name",
        "finds somebody or something by name",
        Needs::Everything,
    ),
    it(
        "rule",
        "name [number]",
        "tells a rule of the world, or changes it",
        Needs::Everything,
    ),
    it(
        "set",
        "what number",
        "sets fuel, health, speed, walk or tame",
        Needs::Change,
    ),
    it("mend", "", "makes it as good as new", Needs::Change),
    it(
        "wreck",
        "",
        "leaves it with hardly any strength",
        Needs::Change,
    ),
    it("fill", "", "fills its tank or its battery", Needs::Change),
    it("stop", "", "has it stay where it is", Needs::Change),
    it(
        "on",
        "",
        "has it go on with what it was doing",
        Needs::Change,
    ),
    it("breakdown", "", "has its engine give up", Needs::Change),
    it("flat", "", "gives it a flat tyre", Needs::Change),
    it("frighten", "", "has it run away", Needs::Change),
    it("knock", "", "knocks it over", Needs::Change),
    it("heal", "", "makes somebody well again", Needs::Change),
    it("push", "", "gives it a push away from you", Needs::Change),
    it("fell", "", "brings a tree down", Needs::Change),
    it("burn", "", "sets fire to a tree", Needs::Change),
    it("douse", "", "puts its fire out", Needs::Change),
    it("collapse", "", "brings a building down", Needs::Change),
    it("remove", "", "takes it out of the world", Needs::Change),
    it("go", "", "puts you beside it", Needs::Change),
    it("bring", "", "puts it before you", Needs::Change),
    it(
        "travel",
        "latitude longitude",
        "puts you somewhere else, in degrees",
        Needs::Change,
    ),
    it(
        "hour",
        "0 to 24",
        "moves the clock on to that hour",
        Needs::Change,
    ),
    it(
        "weather",
        "kind",
        "holds a kind of weather; \"weather free\" lets it change",
        Needs::Change,
    ),
    it(
        "money",
        "dollars",
        "gives you money, or takes it",
        Needs::Change,
    ),
    it(
        "give",
        "item [number]",
        "puts something into your bag",
        Needs::Change,
    ),
    it(
        "quake",
        "magnitude",
        "starts an earthquake under you",
        Needs::Change,
    ),
    it("surge", "metres", "starts a storm surge", Needs::Change),
    it("tsunami", "metres", "has a tsunami come", Needs::Change),
    it("blackout", "seconds", "cuts the power", Needs::Change),
    it("landslide", "", "brings a steep bank down", Needs::Change),
    it(
        "bridge",
        "",
        "brings a part of a bridge down",
        Needs::Change,
    ),
    it("sewer", "", "has a sewer blocked", Needs::Change),
    it("main", "", "bursts a water main near by", Needs::Change),
    it("gas", "", "has a gas main leak near by", Needs::Change),
    it(
        "fire",
        "[metres]",
        "sets fire to the nearest tree",
        Needs::Change,
    ),
    it(
        "hold",
        "",
        "stops your world; \"run\" has it go on",
        Needs::OwnWorld,
    ),
    it("run", "", "has your world go on", Needs::OwnWorld),
    it(
        "step",
        "[ticks]",
        "has your world go on a little and stop",
        Needs::OwnWorld,
    ),
    it(
        "pace",
        "0.1 to 4",
        "how fast your world goes",
        Needs::OwnWorld,
    ),
    it(
        "kinds",
        "",
        "the kinds of thing that \"near\" knows",
        Needs::Look,
    ),
    it(
        "items",
        "[word]",
        "lists what \"give\" knows",
        Needs::Everything,
    ),
    it(
        "rules",
        "word",
        "lists the rules with a word in their name",
        Needs::Everything,
    ),
    it("clear", "", "clears what is written here", Needs::Look),
];

/// A sort of thing that can be looked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// People of the town.
    Person,
    /// Players.
    Player,
    /// Everything that is driven, ridden or flown.
    Vehicle,
    /// Wild animals and pets.
    Animal,
    /// Buildings.
    Building,
    /// Trees.
    Tree,
    /// What stands or lies about.
    Thing,
}

impl Kind {
    /// All of them, with the words for each.
    pub const ALL: [(Self, &'static str); 7] = [
        (Self::Person, "person"),
        (Self::Player, "player"),
        (Self::Vehicle, "vehicle"),
        (Self::Animal, "animal"),
        (Self::Building, "building"),
        (Self::Tree, "tree"),
        (Self::Thing, "thing"),
    ];

    /// The kind a word means, also in the plural.
    fn named(word: &str) -> Option<Self> {
        let word = match word {
            "people" => "person",
            "car" | "cars" | "bike" | "bikes" | "boat" | "boats" | "plane" | "planes"
            | "aeroplane" | "aeroplanes" | "helicopter" | "helicopters" => "vehicle",
            "house" | "houses" => "building",
            word => word.strip_suffix('s').unwrap_or(word),
        };
        let all = Self::ALL.iter();
        all.copied().find(|(_, it)| *it == word).map(|(it, _)| it)
    }
}

/// A number about a thing that can be set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Field {
    /// How full its tank or its battery is, 0 to 1.
    Fuel,
    /// How whole or how well it is, 0 to 1.
    Health,
    /// How fast it goes, in metres per second.
    Speed,
    /// How fast somebody walks, in metres per second.
    Walk,
    /// How well a pet knows its owner, 0 to 1.
    Tame,
}

impl Field {
    /// All of them, with the word for each and between what numbers it is.
    pub const ALL: [(Self, &'static str, (f64, f64)); 5] = [
        (Self::Fuel, "fuel", (0.0, 1.0)),
        (Self::Health, "health", (0.0, 1.0)),
        (Self::Speed, "speed", (0.0, 60.0)),
        (Self::Walk, "walk", (0.3, 3.0)),
        (Self::Tame, "tame", (0.0, 1.0)),
    ];

    /// The word for it.
    pub fn word(self) -> &'static str {
        let mut all = Self::ALL.iter();
        all.find(|(it, ..)| *it == self).map_or("", |it| it.1)
    }
}

/// Something done to a thing with one word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs, reason = "each is explained among the commands")]
pub enum Action {
    Mend,
    Wreck,
    Fill,
    Stop,
    On,
    BreakDown,
    Flat,
    Frighten,
    Knock,
    Heal,
    Push,
    Fell,
    Burn,
    Douse,
    Collapse,
    Remove,
    Go,
    Bring,
}

impl Action {
    /// All of them, with the word for each.
    pub const ALL: [(Self, &'static str); 18] = [
        (Self::Mend, "mend"),
        (Self::Wreck, "wreck"),
        (Self::Fill, "fill"),
        (Self::Stop, "stop"),
        (Self::On, "on"),
        (Self::BreakDown, "breakdown"),
        (Self::Flat, "flat"),
        (Self::Frighten, "frighten"),
        (Self::Knock, "knock"),
        (Self::Heal, "heal"),
        (Self::Push, "push"),
        (Self::Fell, "fell"),
        (Self::Burn, "burn"),
        (Self::Douse, "douse"),
        (Self::Collapse, "collapse"),
        (Self::Remove, "remove"),
        (Self::Go, "go"),
        (Self::Bring, "bring"),
    ];

    /// The word for it.
    pub fn word(self) -> &'static str {
        let mut all = Self::ALL.iter();
        all.find(|(it, _)| *it == self).map_or("", |it| it.1)
    }
}

/// Something that befalls the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Happening {
    /// An earthquake of a magnitude.
    Quake(f64),
    /// A storm surge that rises so many metres.
    Surge(f64),
    /// A tsunami that comes up so many metres.
    Tsunami(f64),
    /// No power for so many seconds.
    Blackout(f64),
    /// A bank that comes down.
    Landslide,
    /// The nearest part of a bridge that gives way.
    Bridge,
    /// A sewer that is blocked and runs over.
    Sewer,
    /// A water main that bursts.
    Main,
    /// A gas main that leaks.
    Gas,
    /// The nearest tree within so many metres catches fire.
    Fire(f64),
}

/// What somebody asks of the console.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// To list the commands or explain one.
    Help(Option<String>),
    /// To let go of the thing that is held on to.
    Leave,
    /// To hold on to the thing that is looked at.
    Keep,
    /// To hold on to oneself.
    Me,
    /// To hold on to what one drives or rides.
    Mine,
    /// To count what there is.
    Count,
    /// To say which adapters are in use.
    Ports,
    /// To tell of the budgets, or to change the one with a name.
    Budget(Option<(String, f64)>),
    /// To list what is around, of one kind or all, within so many metres.
    Near(Option<Kind>, Option<f64>),
    /// To take one from the last list, counted from 1.
    Pick(usize),
    /// To find something by a part of its name.
    Find(String),
    /// To tell of a rule, or to change it.
    Rule(String, Option<f64>),
    /// To list the rules with a word in their names.
    Rules(String),
    /// To list the items with a word in their names.
    Items(String),
    /// To list the kinds of thing.
    Kinds,
    /// To set a number about the thing.
    Set(Field, f64),
    /// To do something to the thing.
    Do(Action),
    /// To go to a latitude and a longitude in degrees.
    Travel(f64, f64),
    /// To move the clock on to an hour of the day.
    Hour(f64),
    /// To hold a kind of weather, or to let it change.
    Weather(Option<String>),
    /// To get money, in cents.
    Money(i64),
    /// To get so many of an item.
    Give(String, u32),
    /// To have something happen.
    Happen(Happening),
    /// To stop one's own world.
    Hold,
    /// To have it go on.
    Run,
    /// To have it go on for so many ticks.
    Step(u32),
    /// To have it go so many times as fast as it should.
    Pace(f64),
    /// To clear what is written.
    Clear,
}

/// What comes after the word of a command, taken one after the other.
struct Rest<'a> {
    help: &'static CommandHelp,
    words: std::str::SplitWhitespace<'a>,
}

impl<'a> Rest<'a> {
    /// What to say when something is missing or wrong.
    fn usage(&self) -> String {
        format!("It goes: {} {}", self.help.word, self.help.takes)
    }

    fn word(&mut self) -> Result<&'a str, String> {
        self.words.next().ok_or_else(|| self.usage())
    }

    /// The next word as a number; `50%` is a half.
    fn read(word: &str) -> Result<f64, String> {
        let (digits, share) = match word.strip_suffix('%') {
            Some(digits) => (digits, 0.01),
            None => (word.trim_start_matches('$'), 1.0),
        };
        let number: Option<f64> = digits.parse().ok();
        number
            .filter(|number| number.is_finite())
            .map(|number| number * share)
            .ok_or_else(|| format!("\"{word}\" is no number"))
    }

    fn number(&mut self, (least, most): (f64, f64)) -> Result<f64, String> {
        let word = self.word()?;
        within(Self::read(word)?, (least, most))
    }

    fn number_or(&mut self, other: f64, range: (f64, f64)) -> Result<f64, String> {
        match self.words.next() {
            Some(word) => within(Self::read(word)?, range),
            None => Ok(other),
        }
    }

    /// Everything that is left, with one space between the words.
    fn all(&mut self) -> String {
        self.words.by_ref().collect::<Vec<_>>().join(" ")
    }
}

/// A number, if it is between two others.
fn within(number: f64, (least, most): (f64, f64)) -> Result<f64, String> {
    if (least..=most).contains(&number) {
        Ok(number)
    } else {
        Err(format!("That goes from {least} to {most}"))
    }
}

/// The command a word begins, if there is one.
pub fn help(word: &str) -> Option<&'static CommandHelp> {
    COMMANDS.iter().find(|it| it.word == word)
}

/// The name of a rule whose underscores were typed as hyphens, which every keyboard and the
/// letters on a screen have.
fn with_underscores(name: &str) -> String {
    name.replace('-', "_")
}

/// The commands that somebody may mean who has typed `line` so far: the one it begins with, or
/// those that begin with what is there.
pub fn hints(line: &str) -> Vec<&'static CommandHelp> {
    let line = line.trim_start();
    let word = line.split_whitespace().next().unwrap_or_default();
    let word = word.to_lowercase();
    if line.len() > word.len() {
        return help(&word).into_iter().collect();
    }
    let all = COMMANDS.iter();
    all.filter(|it| !word.is_empty() && it.word.starts_with(&word))
        .collect()
}

/// What `line` is once the word that is being typed at its start is finished as far as the
/// commands that it may be agree.
pub fn finished(line: &str) -> String {
    let line = line.trim_start();
    if line.contains(char::is_whitespace) {
        return line.to_owned();
    }
    let may_be = hints(line);
    let Some((first, others)) = may_be.split_first() else {
        return line.to_owned();
    };
    let same = |other: &&CommandHelp| {
        let pairs = first.word.chars().zip(other.word.chars());
        pairs.take_while(|(one, other)| one == other).count()
    };
    let common = others.iter().map(same).min();
    let letters = first.word.chars();
    match common {
        Some(common) => letters.take(common).collect(),
        None => format!("{} ", first.word),
    }
}

/// How many letters have to be put in, taken out or changed to make one word of another.
fn wrong_letters(one: &str, other: &str) -> usize {
    let other: Vec<char> = other.chars().collect();
    let mut row: Vec<usize> = (0..=other.len()).collect();
    for (down, letter) in one.chars().enumerate() {
        let mut slant = std::mem::replace(&mut row[0], down + 1);
        for (right, its) in other.iter().enumerate() {
            let above = row[right + 1];
            let here = (slant + usize::from(letter != *its))
                .min(above + 1)
                .min(row[right] + 1);
            slant = std::mem::replace(&mut row[right + 1], here);
        }
    }
    row.last().copied().unwrap_or_default()
}

/// What to say of a word that begins no command.
fn unknown(word: &str) -> String {
    let near = COMMANDS
        .iter()
        .map(|it| (wrong_letters(word, it.word), it.word))
        .filter(|(wrong, it)| *wrong <= MOST_WRONG && *wrong < it.len())
        .min();
    match near {
        Some((_, right)) => format!("There is no \"{word}\". Do you mean \"{right}\"?"),
        None => format!("There is no \"{word}\". Type help for what there is"),
    }
}

impl Command {
    /// Reads a line somebody typed. An error is a sentence for them.
    pub fn parse(line: &str) -> Result<Self, String> {
        if line.len() > MOST_LINE_BYTES {
            return Err("That line is too long".to_owned());
        }
        let line = line.trim().trim_start_matches('/').to_lowercase();
        let mut words = line.split_whitespace();
        let Some(word) = words.next() else {
            return Err("Type help for what there is".to_owned());
        };
        let Some(help) = help(word) else {
            return Err(unknown(word));
        };
        let mut rest = Rest { help, words };
        let command = Self::of(word, &mut rest)?;
        if rest.words.next().is_some() {
            return Err(rest.usage());
        }
        Ok(command)
    }

    fn of(word: &str, rest: &mut Rest<'_>) -> Result<Self, String> {
        if let Some((action, _)) = Action::ALL.iter().find(|(_, it)| *it == word) {
            return Ok(Self::Do(*action));
        }
        Ok(match word {
            "help" => Self::Help(rest.words.next().map(str::to_owned)),
            "leave" => Self::Leave,
            "keep" => Self::Keep,
            "me" => Self::Me,
            "mine" => Self::Mine,
            "count" => Self::Count,
            "ports" => Self::Ports,
            "kinds" => Self::Kinds,
            "clear" => Self::Clear,
            "hold" => Self::Hold,
            "run" => Self::Run,
            "budget" => match rest.words.next() {
                Some(name) => Self::Budget(Some((name.to_owned(), rest.number((0.0, 1e9))?))),
                None => Self::Budget(None),
            },
            "near" => {
                let mut next = rest.words.next();
                let kind = match next {
                    Some(word) if Rest::read(word).is_err() => {
                        next = rest.words.next();
                        let of = Kind::named(word);
                        Some(of.ok_or_else(|| {
                            format!("\"{word}\" is no kind of thing. Type kinds for those")
                        })?)
                    }
                    _ => None,
                };
                let within_m = next
                    .map(|word| within(Rest::read(word)?, (1.0, MOST_NEAR_M)))
                    .transpose()?;
                Self::Near(kind, within_m)
            }
            "pick" => Self::Pick(rest.number((1.0, 1_000.0))? as usize),
            "find" | "rules" => {
                let name = rest.all();
                if name.is_empty() {
                    return Err(rest.usage());
                }
                if word == "find" {
                    Self::Find(name)
                } else {
                    Self::Rules(with_underscores(&name))
                }
            }
            "items" => Self::Items(rest.all()),
            "rule" => {
                let name = with_underscores(rest.word()?);
                let number = rest.words.next().map(Rest::read).transpose()?;
                Self::Rule(name, number)
            }
            "set" => {
                let name = rest.word()?;
                let Some((field, _, range)) = Field::ALL.iter().find(|it| it.1 == name) else {
                    let all: Vec<&str> = Field::ALL.iter().map(|it| it.1).collect();
                    return Err(format!("What can be set is {}", all.join(", ")));
                };
                Self::Set(*field, rest.number(*range)?)
            }
            "travel" => Self::Travel(rest.number((-85.0, 85.0))?, rest.number((-180.0, 180.0))?),
            "hour" => Self::Hour(rest.number((0.0, 24.0))?),
            "weather" => {
                let kind = rest.all();
                match kind.as_str() {
                    "" => return Err(rest.usage()),
                    "free" => Self::Weather(None),
                    _ => Self::Weather(Some(kind)),
                }
            }
            "money" => Self::Money((rest.number((-1e9, 1e9))? * 100.0).round() as i64),
            "give" => {
                let mut words: Vec<&str> = rest.words.by_ref().collect();
                let count = match words.last().map(|word| Rest::read(word)) {
                    Some(Ok(count)) if words.len() > 1 => {
                        words.pop();
                        within(count, (1.0, MOST_GIVEN))? as u32
                    }
                    _ => 1,
                };
                if words.is_empty() {
                    return Err(rest.usage());
                }
                Self::Give(words.join(" "), count)
            }
            "quake" => Self::Happen(Happening::Quake(rest.number((3.0, 8.5))?)),
            "surge" => Self::Happen(Happening::Surge(rest.number((0.1, 20.0))?)),
            "tsunami" => Self::Happen(Happening::Tsunami(rest.number((0.1, 30.0))?)),
            "blackout" => Self::Happen(Happening::Blackout(rest.number((1.0, 86_400.0))?)),
            "landslide" => Self::Happen(Happening::Landslide),
            "bridge" => Self::Happen(Happening::Bridge),
            "sewer" => Self::Happen(Happening::Sewer),
            "main" => Self::Happen(Happening::Main),
            "gas" => Self::Happen(Happening::Gas),
            "fire" => Self::Happen(Happening::Fire(rest.number_or(50.0, (1.0, 200.0))?)),
            "step" => Self::Step(rest.number_or(1.0, (1.0, MOST_STEPS))? as u32),
            "pace" => Self::Pace(rest.number((0.1, 4.0))?),
            _ => return Err(unknown(word)),
        })
    }

    /// What it takes to give it.
    pub fn needs(&self) -> Needs {
        match self {
            Self::Help(_)
            | Self::Leave
            | Self::Keep
            | Self::Me
            | Self::Mine
            | Self::Count
            | Self::Ports
            | Self::Kinds
            | Self::Clear
            | Self::Budget(_) => Needs::Look,
            Self::Near(..)
            | Self::Pick(_)
            | Self::Find(_)
            | Self::Rules(_)
            | Self::Items(_)
            | Self::Rule(_, None) => Needs::Everything,
            Self::Rule(_, Some(_))
            | Self::Set(..)
            | Self::Do(_)
            | Self::Travel(..)
            | Self::Hour(_)
            | Self::Weather(_)
            | Self::Money(_)
            | Self::Give(..)
            | Self::Happen(_) => Needs::Change,
            Self::Hold | Self::Run | Self::Step(_) | Self::Pace(_) => Needs::OwnWorld,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(line: &str) -> Command {
        Command::parse(line).unwrap_or_else(|error| panic!("{line}: {error}"))
    }

    #[test]
    fn lines_mean_what_they_say() {
        assert_eq!(parsed("help"), Command::Help(None));
        assert_eq!(parsed(" /HELP set "), Command::Help(Some("set".to_owned())));
        assert_eq!(parsed("set fuel 50%"), Command::Set(Field::Fuel, 0.5));
        assert_eq!(parsed("near"), Command::Near(None, None));
        assert_eq!(
            parsed("near trees 40"),
            Command::Near(Some(Kind::Tree), Some(40.0))
        );
        assert_eq!(parsed("near 25"), Command::Near(None, Some(25.0)));
        assert_eq!(
            parsed("near people"),
            Command::Near(Some(Kind::Person), None)
        );
        assert_eq!(parsed("weather free"), Command::Weather(None));
        assert_eq!(
            parsed("weather light rain"),
            Command::Weather(Some("light rain".to_owned()))
        );
        assert_eq!(parsed("money -12.5"), Command::Money(-1_250));
        assert_eq!(parsed("give rope 3"), Command::Give("rope".to_owned(), 3));
        assert_eq!(parsed("give rope"), Command::Give("rope".to_owned(), 1));
        assert_eq!(parsed("mend"), Command::Do(Action::Mend));
        assert_eq!(parsed("step"), Command::Step(1));
        assert_eq!(
            parsed("rule traffic.density 2"),
            Command::Rule("traffic.density".to_owned(), Some(2.0))
        );
        assert_eq!(parsed("fire"), Command::Happen(Happening::Fire(50.0)));
    }

    #[test]
    fn what_is_wrong_is_said_in_a_sentence() {
        for (line, says) in [
            ("", "Type help"),
            ("wether rain", "\"weather\""),
            ("xyzzy", "Type help"),
            ("set", "It goes: set"),
            ("set colour 1", "fuel, health"),
            ("set fuel 2", "from 0 to 1"),
            ("set fuel nan", "no number"),
            ("hour", "It goes: hour"),
            ("hour 25", "from 0 to 24"),
            ("mend it", "It goes: mend"),
            ("near dragon", "no kind"),
            ("travel 91 0", "from -85"),
            ("quake inf", "no number"),
        ] {
            let error = Command::parse(line).unwrap_err();
            assert!(error.contains(says), "{line}: {error}");
        }
        assert!(Command::parse(&"a".repeat(MOST_LINE_BYTES + 1)).is_err());
    }

    /// A line that gives each command, by its word.
    fn example(word: &str) -> String {
        let rest = match word {
            "pick" | "hour" | "money" | "surge" | "tsunami" | "blackout" | "pace" => "1",
            "find" | "rules" | "give" | "rule" => "rope",
            "set" => "fuel 1",
            "travel" => "1 2",
            "weather" => "rain",
            "quake" => "5",
            _ => "",
        };
        format!("{word} {rest}")
    }

    #[test]
    fn every_command_reads_and_needs_what_its_help_says() {
        for (index, help) in COMMANDS.iter().enumerate() {
            let command = parsed(&example(help.word));
            assert_eq!(command.needs(), help.needs, "{}", help.word);
            assert!(!help.says.is_empty());
            assert!(COMMANDS[..index].iter().all(|it| it.word != help.word));
        }
        // What only looks when it is asked changes the world when it is told.
        assert_eq!(parsed("rule a 1").needs(), Needs::Change);
        // A budget is that of the player's own device, and nobody else's.
        assert_eq!(parsed("budget a 1").needs(), Needs::Look);
    }

    #[test]
    fn rules_are_named_with_hyphens_too() {
        let rule = Command::Rule("world.gravity_m_s2".to_owned(), Some(-5.0));
        assert_eq!(parsed("rule world.gravity-m-s2 -5"), rule);
        assert_eq!(parsed("rules m-s2"), Command::Rules("m_s2".to_owned()));
    }

    #[test]
    fn hints_follow_what_is_typed() {
        assert!(hints("").is_empty());
        let words: Vec<&str> = hints("we").iter().map(|it| it.word).collect();
        assert_eq!(words, ["weather"]);
        assert_eq!(hints("set fu").len(), 1);
        assert!(hints("nothing at").is_empty());
        assert_eq!(finished("weat"), "weather ");
        assert_eq!(finished("weather ra"), "weather ra");
        assert_eq!(finished("zzz"), "zzz");
        // As far as "fell" and its like agree, and no farther.
        let word = finished("fe");
        assert!(word.starts_with("fe") && hints(&word).len() == hints("fe").len());
    }

    #[test]
    fn letters_are_counted_as_they_are_mended() {
        assert_eq!(wrong_letters("weather", "weather"), 0);
        assert_eq!(wrong_letters("wether", "weather"), 1);
        assert_eq!(wrong_letters("", "abc"), 3);
        assert_eq!(wrong_letters("kitten", "sitting"), 3);
    }
}
