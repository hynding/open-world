//! Every line a mod may have, for pages that tell of them.

/// A kind of line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineForm {
    /// How it is written: words in lower case as they stand, and in capitals what goes there.
    /// What stands in square brackets may be left out.
    pub form: &'static str,
    /// What it says.
    pub says: &'static str,
}

/// Lines that belong together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineGroup {
    /// What they are for.
    pub title: &'static str,
    /// The line that the block they stand in begins with, or nothing for lines in no block.
    pub block: &'static str,
    /// The lines.
    pub lines: &'static [LineForm],
}

const fn line(form: &'static str, says: &'static str) -> LineForm {
    LineForm { form, says }
}

/// Every line of a mod.
pub const LINES: &[LineGroup] = &[
    LineGroup {
        title: "What the mod is",
        block: "",
        lines: &[
            line("mod NAME", "what it is known by; has to be there"),
            line("title WORDS", "what players see; has to be there"),
            line("version 1.2.3", "one to three numbers; has to be there"),
            line("for 1", "the version of this format; has to be there"),
            line("by WORDS", "who made it"),
            line("about WORDS", "what it is"),
            line(
                "may [players] [weather] [disasters]",
                "what its script may change",
            ),
        ],
    },
    LineGroup {
        title: "Other mods",
        block: "",
        lines: &[
            line(
                "needs NAME [VERSION]",
                "a mod that has to be there, of that version or a later one, and is laid down first",
            ),
            line("after NAME", "a mod that is laid down first if it is there"),
            line("not-with NAME", "a mod it cannot be together with"),
            line("borrow MOD MODEL", "a model of a mod it needs, to place"),
        ],
    },
    LineGroup {
        title: "Changing another mod",
        block: "change MOD",
        lines: &[
            line(
                "model NAME",
                "a model up to \"end model\", in place of the one with that name or beside the others",
            ),
            line(
                "place NAME MODEL LATITUDE LONGITUDE FACING",
                "the same for a place",
            ),
            line(
                "use PLACE METRES WORDS",
                "the same for what can be used there",
            ),
            line(
                "sound PLACE FILE METRES",
                "sounds of a place, in place of all it had",
            ),
            line(
                "person NAME LATITUDE LONGITUDE FACING",
                "the same for somebody",
            ),
            line(
                "says NAME WORDS",
                "what they say, in place of all they said",
            ),
            line("character NAME FILE", "the same for a character"),
            line(
                "without KIND NAME",
                "takes away a model, place, person, character, item or rule of that mod",
            ),
        ],
    },
    LineGroup {
        title: "Rules",
        block: "rules",
        lines: &[line("NAME VALUE", "a rule of the simulation")],
    },
    LineGroup {
        title: "Items",
        block: "items",
        lines: &[
            line(
                "item NAME",
                "an item begins; one with the name of one the world has takes its place",
            ),
            line("name WORDS", "what players read; has to be there"),
            line("mass KILOGRAMS", "the mass of one; has to be there"),
            line("price DOLLARS", "what one costs; has to be there"),
            line("pack NUMBER", "how many are bought at once"),
            line("sold-by KIND...", "the kinds of shop that sell it"),
            line(
                "look SHAPE WIDTH HEIGHT LENGTH RED GREEN BLUE",
                "how it looks: box, round, spade, detector or the word of a model",
            ),
            line("held", "it can be held in the hand"),
            line(
                "worn head|body|legs SHARE",
                "it is worn there, and takes that share of a blow",
            ),
            line(
                "swing TIMES METRES TIMES",
                "a blow with it: times the harm, how much farther it reaches, and times the wait",
            ),
            line(
                "flies METRES DRAG SHARE",
                "it can be thrown: its radius, its drag, and the share of speed a bounce keeps",
            ),
            line(
                "strikes smart TIMES",
                "what flies hurts, so many times as much as it would",
            ),
            line("strikes paint", "what flies leaves paint"),
            line("strikes hold SECONDS", "what flies holds whoever it hits"),
            line(
                "strikes sting SECONDS",
                "what flies stops whoever it hits for a while",
            ),
            line(
                "fires ITEM SPEED SECONDS",
                "it fires another item, at metres per second, once in so many seconds",
            ),
            line(
                "breaks glass|pottery|plastic|wood|food",
                "it breaks when it lands hard enough, as what it is made of does",
            ),
            line(
                "effect none",
                "using it only calls the script, as without this line",
            ),
            line(
                "effect eat SHARE SECONDS",
                "used up; health from 0 to 1, and seconds of sprinting",
            ),
            line("effect air SECONDS", "so much longer under water"),
            line(
                "effect fuel SHARE",
                "fills that much of a tank of a jetpack",
            ),
            line(
                "effect gear parachute|wingsuit|jetpack|grapple|rod",
                "it is that",
            ),
            line("effect light METRES", "it lights so far"),
            line("effect cut", "it cuts through fences"),
            line("effect unbolt", "it unbolts what stands along a street"),
            line(
                "effect demolish",
                "it knocks holes in the walls of buildings",
            ),
            line("effect spikes", "it lies on a road and lets tyres down"),
            line("effect dig", "it digs"),
            line("effect build", "it goes up as a floor, a wall or a ramp"),
            line("effect mould", "it makes castles of sand"),
            line("effect fell", "it fells trees"),
            line("effect look", "one looks through it"),
            line(
                "effect line",
                "it shoots lines that hold two things together",
            ),
            line("effect tent", "it is a tent to put up"),
            line("effect skateboard", "it is ridden"),
            line("effect skates", "they are worn to skate"),
            line(
                "effect mend SHARE",
                "mends a vehicle by so much of its strength, and is used up",
            ),
            line("effect paint RED GREEN BLUE", "paints a vehicle"),
            line("effect petrol LITRES", "fills up a vehicle"),
            line("effect jack", "it lifts a car to change a wheel"),
            line("effect wheel", "it is a spare wheel"),
            line(
                "effect tune engine|brakes|tyres",
                "makes that part of a car better",
            ),
            line(
                "effect pet dog|cat|rabbit|parrot",
                "it is an animal to keep",
            ),
            line("effect treat", "it is for a pet"),
            line("effect whistle", "it calls a pet"),
            line(
                "effect sow tomatoes|lettuce|beans|corn|pumpkins|sunflowers",
                "sown in a garden bed",
            ),
            line(
                "effect plant orange|lemon|avocado|fig|peach|pomegranate|olive|oak",
                "a young tree to plant",
            ),
            line("effect water", "it waters beds and young trees"),
        ],
    },
    LineGroup {
        title: "A model",
        block: "model NAME",
        lines: &[
            line(
                "piece SHAPE X Y Z WIDTH HEIGHT LENGTH RED GREEN BLUE [turn DEGREES] [tilt DEGREES] [lean DEGREES] [lit]",
                "a solid that is seen",
            ),
            line(
                "prop WORD X Y Z RED GREEN BLUE [turn DEGREES] [tilt DEGREES] [lean DEGREES] [lit]",
                "a model of the game",
            ),
            line(
                "mesh FILE X Y Z SCALE [turn DEGREES] [tilt DEGREES] [lean DEGREES]",
                "a model from a file",
            ),
            line(
                "picture FILE X Y Z WIDTH HEIGHT [turn DEGREES] [tilt DEGREES] [lean DEGREES] [lit]",
                "a picture from a file",
            ),
            line(
                "solid SHAPE X Y Z WIDTH HEIGHT LENGTH [turn DEGREES] [tilt DEGREES] [lean DEGREES]",
                "a solid that is not seen",
            ),
            line(
                "made-of MATERIAL",
                "wood, steel, aluminium, concrete, stone, plastic, glass or cloth: it breaks as that does",
            ),
        ],
    },
    LineGroup {
        title: "Places, people and files",
        block: "",
        lines: &[
            line(
                "file NAME [WORDS]",
                "a file beside the mod; of a sound, what is to be heard",
            ),
            line(
                "place NAME MODEL LATITUDE LONGITUDE FACING [raised METRES] [sized TIMES] [coloured RED GREEN BLUE]",
                "a model in the world",
            ),
            line(
                "use PLACE METRES WORDS",
                "what E does there; the words follow \"Press E to\"",
            ),
            line(
                "sound PLACE FILE METRES [every SECONDS]",
                "a sound that a place makes",
            ),
            line(
                "person NAME LATITUDE LONGITUDE FACING [raised METRES] [looks NUMBER] [stands|sits|dances|plays]",
                "somebody who stands about",
            ),
            line("says NAME WORDS", "something they say to who talks to them"),
            line("character NAME FILE", "somebody to play as"),
        ],
    },
    LineGroup {
        title: "The map",
        block: "",
        lines: &[
            line(
                "without KIND LATITUDE LONGITUDE",
                "takes something of the map away",
            ),
            line(
                "tree SPECIES LATITUDE LONGITUDE FACING base METRES tall METRES wide METRES",
                "a tree",
            ),
            line(
                "light LATITUDE LONGITUDE FACING base METRES tall METRES [charges]",
                "a street light",
            ),
            line(
                "street KIND LATITUDE LONGITUDE FACING base METRES like NUMBER",
                "one of the things along streets",
            ),
            line(
                "building LATITUDE LONGITUDE FACING base METRES tall METRES ...",
                "a building up to \"end building\", as \"Build a place\" writes it",
            ),
        ],
    },
    LineGroup {
        title: "An event",
        block: "event NAME",
        lines: &[
            line("title WORDS", "what players are told; has to be there"),
            line("about WORDS", "what follows the title as it begins"),
            line(
                "every NUMBER seconds|minutes|hours",
                "how often it may begin by itself, in time of play",
            ),
            line("chance PERCENT", "how likely it is to begin each time"),
            line("between HOUR HOUR", "the hours of the day it may begin in"),
            line("weather WORDS", "the kind of weather it waits for"),
            line(
                "lasts NUMBER seconds|minutes|hours",
                "how long it goes on; without it, it is over at once",
            ),
            line(
                "near PLACE METRES",
                "only those so near to a place of the mod are part of it",
            ),
        ],
    },
    LineGroup {
        title: "A panel",
        block: "panel NAME",
        lines: &[
            line("title WORDS", "its heading; has to be there"),
            line("text WORDS", "a line of text, at most two"),
            line("button NAME WORDS", "something to choose, at most eight"),
        ],
    },
];

/// The blocks a mod may have whose lines are not among [`LINES`], with what is in each.
pub const OTHER_BLOCKS: [(&str, &str); 3] = [
    ("items", "items, each from an \"item NAME\" line on"),
    (
        "mission NAME",
        "a mission, line for line as a scenario file has it after its first line",
    ),
    (
        "script",
        "the script, in Rhai or as a WebAssembly module in its text format",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Mod;

    /// Each line is known where it is said to stand: what is wrong with it is only that what
    /// stands in capitals is not filled in.
    #[test]
    fn every_line_there_is_said_to_be_is_known() {
        let others = |group: &&LineGroup| !["rules", "items"].contains(&group.block);
        for group in LINES.iter().filter(others) {
            for LineForm { form, .. } in group.lines {
                let block = group.block.to_lowercase();
                let text = format!("{block}\n{}\n", form.to_lowercase());
                let why = Mod::parse(&text).unwrap_err().to_string();
                let word = form.split(' ').next().unwrap_or_default();
                for unknown in ["unknown line", " lines and ends with", " lines, not"] {
                    assert!(!why.contains(unknown), "{word} in {block:?}: {why}");
                }
            }
        }
    }

    #[test]
    fn every_line_of_items_is_known_and_none_is_left_out() {
        let items = LINES.iter().find(|group| group.block == "items").unwrap();
        for LineForm { form, .. } in items.lines.iter().skip(1) {
            // The first of several words stands for them.
            let words = form.split(' ').map(|word| match word.split_once('|') {
                Some((first, _)) => first,
                None if word == "SHAPE" => "box",
                None if word == word.to_uppercase() => "1",
                None => word.trim_end_matches("..."),
            });
            let text: Vec<&str> = words.collect();
            let flies = if form.starts_with("strikes") {
                "flies 1 1 1\n"
            } else {
                ""
            };
            let item = format!("item a\nname A\nmass 1\nprice 1\n{flies}{}", text.join(" "));
            let why = ow_inventory::Catalogue::parse(&item);
            assert!(why.is_ok(), "{form}: {why:?}");
        }
        for line in ow_inventory::BUILT_IN_ITEMS
            .lines()
            .filter(|line| !line.is_empty())
        {
            let mut words = line.split(' ');
            let mut start = words.next().unwrap().to_owned();
            if ["effect", "strikes"].contains(&start.as_str()) {
                start = format!("{start} {}", words.next().unwrap());
            }
            let is_it =
                |it: &LineForm| it.form == start || it.form.starts_with(&format!("{start} "));
            assert!(items.lines.iter().any(is_it), "{start}");
        }
    }
}
