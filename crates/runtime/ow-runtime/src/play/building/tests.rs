use super::*;
use ow_built::{Changes, Purpose, Roof, Style, TakenKind, TreeSpecies};
use ow_geo::LocalFrame;
use ow_null::MemoryStorage;
use ow_session::{ModShown, PlaceList, PutUp};

const HOME: (f64, f64) = (34.01, -118.5);
/// How far apart two places may be that are taken for the same, in metres.
const NEAR_M: f64 = 0.02;

fn home() -> Geodetic {
    Geodetic::from_degrees(HOME.0, HOME.1, 0.0)
}

/// Somebody who builds places, and the world they do it in.
struct Player {
    builder: Builder,
    store: MemoryStorage,
    list: PlaceList,
    up: BTreeMap<u32, PlaceUp>,
    is_own: bool,
    /// A building of the map: how far north of home its side is, and how high it is, in metres.
    house_m: Option<(f64, f64)>,
    /// What else the map has.
    owns: Vec<Own>,
}

impl Player {
    fn new() -> Self {
        Self {
            builder: Builder::default(),
            store: MemoryStorage::new(),
            list: PlaceList::default(),
            up: BTreeMap::new(),
            is_own: true,
            house_m: None,
            owns: Vec::new(),
        }
    }

    fn with<T>(&mut self, work: impl FnOnce(&mut Builder, &Around<'_>, Store<'_>) -> T) -> T {
        let around = Around {
            is_own: self.is_own,
            has_files: true,
            up: &self.up,
            name: "Ann",
            here: Some(home()),
        };
        work(&mut self.builder, &around, Some(&mut self.store))
    }

    fn lines(&mut self) -> Vec<String> {
        let lines = self.with(|builder, around, _| builder.lines(around));
        assert!(lines.len() <= 12, "too many to choose from: {lines:?}");
        lines
    }

    fn choose(&mut self, words: &str) -> Vec<Deed> {
        let lines = self.lines();
        let line = lines.iter().skip(2).find(|line| line.contains(words));
        let line = line.unwrap_or_else(|| panic!("no {words:?} in {lines:?}"));
        let key = crate::play::key_of(line.chars().next().unwrap()).unwrap();
        self.with(|builder, around, store| builder.press(key, around, 0.0, store))
    }

    /// Looks from 10 m south of home and 10 m up at a place so far east, up and north of it.
    fn look_at(&mut self, east_m: f64, up_m: f64, north_m: f64) {
        let frame = LocalFrame::at(home());
        let eye = frame.to_world(DVec3::new(0.0, 10.0, 10.0));
        let along = frame.to_world(DVec3::new(east_m, up_m, -north_m)) - eye;
        let house_m = self.house_m;
        let wall_m = |from: Geodetic, to: Geodetic| {
            let (north_m, high_m) = house_m?;
            let (from, to) = (from.to_ecef(), to.to_ecef());
            let (a, b) = (frame.to_local(from), frame.to_local(to));
            let steps = 4000;
            (0..=steps).find_map(|step| {
                let share = f64::from(step) / f64::from(steps);
                let at = a + (b - a) * share;
                (-at.z >= north_m && at.y <= high_m).then(|| from.distance(to) * share)
            })
        };
        let site = Site {
            ground_m: &|_, _| Some(0.0),
            wall_m: &wall_m,
            top_m: &|_| house_m.map(|(_, high_m)| high_m),
            own: &|eye, along, far_m| own_along(&self.owns, eye, along, far_m),
            stands: &|_| false,
        };
        self.builder
            .look(eye, Some(along.try_normalize().unwrap()), &site);
    }

    fn tool(&mut self, key: Key) -> Vec<Deed> {
        self.builder.tool(key, Some(&mut self.store))
    }

    /// Lets time go by, with the server doing what it is asked. Returns how often it was.
    fn wait(&mut self, seconds: f64) -> usize {
        let mut asks = 0;
        for _ in 0..(seconds * 10.0) as usize {
            let deeds = self.with(|builder, around, store| builder.follow(around, 0.1, store));
            for deed in deeds {
                let Deed::Ask(ask) = deed else {
                    panic!("{deed:?}");
                };
                asks += 1;
                self.answer(ask);
            }
        }
        asks
    }

    fn answer(&mut self, ask: PlaceAsk) {
        match ask {
            PlaceAsk::Put(text) => {
                let place = place_from(&text).unwrap();
                self.list.put(7, "Ann", place, 8).unwrap();
            }
            PlaceAsk::TakeDown(number) => {
                self.list.take_down(number, 7, true).unwrap();
            }
        }
        let up = self.list.iter().map(|it| {
            let shown = ModShown {
                id: it.place.id.clone(),
                title: it.place.title.clone(),
                version: it.place.version,
                things_text: it.place.things_text.clone(),
                things: it.place.things.clone(),
                files: Vec::new(),
            };
            let feet = (0..it.place.things.places.len() as u32).map(|number| (number, 0.0));
            let up = PlaceUp {
                put: PutUp {
                    number: it.number,
                    by: it.owner.clone(),
                    own: it.token == 7,
                    shown,
                },
                feet: feet.collect(),
                since: 0,
            };
            (it.number, up)
        });
        self.up = up.collect();
    }

    fn begin(&mut self) {
        self.builder.open();
        assert!(self.choose("Build a place here").is_empty());
        assert!(self.builder.is_flying());
    }

    /// Takes a model of the kit in hand, wherever it is in the lists.
    fn hold(&mut self, word: &str) {
        let mut themes = kit().iter().enumerate();
        let path = themes
            .find_map(|(theme, it)| {
                let mut groups = it.groups.iter().enumerate();
                groups.find_map(|(group, it)| {
                    let at = it.models.iter().position(|model| model.word == word)?;
                    Some([theme, group, at])
                })
            })
            .unwrap();
        self.builder.page = Some(Page::Themes);
        let [theme, group, model] = path;
        let to_theme = match theme.checked_sub(FIRST_THEMES) {
            None => vec![theme],
            Some(more) => {
                let on = (0..more / A_PAGE).map(|_| A_PAGE);
                let first = [FIRST_THEMES].into_iter();
                first.chain(on).chain([more % A_PAGE]).collect()
            }
        };
        for number in to_theme.into_iter().chain([group, model]) {
            let digit = char::from_digit(number as u32 + 1, 10).unwrap();
            let key = crate::play::key_of(digit).unwrap();
            self.with(|builder, around, store| builder.press(key, around, 0.0, store));
        }
        assert!(self.builder.is_holding(), "{word} is not held");
    }

    fn puts(&self) -> &[Put] {
        self.builder.layout().unwrap().puts()
    }

    /// How far east and north of home something was put, in metres.
    fn at_m(&self, number: usize) -> (f64, f64) {
        let (north, east) = self.puts()[number].at_deg;
        let at = Geodetic::from_degrees(north, east, 0.0).to_ecef();
        let at = LocalFrame::at(home()).to_local(at);
        (at.x, -at.z)
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < NEAR_M
}

#[test]
fn a_place_is_built_kept_and_put_up_in_ones_own_world() {
    let mut player = Player::new();
    player.begin();
    player.hold("house");
    assert_eq!(player.builder.words().1, "My place: 0 things");
    player.look_at(0.0, 0.0, 12.0);
    assert_eq!(
        player
            .with(|it, around, _| it.drawn(around, &|_| false))
            .len(),
        1
    );
    assert_eq!(player.wait(1.0), 0, "nothing is there to put up yet");
    player.tool(Key::Space);
    let (east_m, north_m) = player.at_m(0);
    assert!(near(east_m, 0.0) && near(north_m, 12.0), "{north_m}");
    // It looks back at whoever put it there, and there is another one in hand.
    assert_eq!(player.puts()[0].facing_deg, 180.0);
    assert!(player.builder.is_holding());

    assert_eq!(player.wait(1.0), 1);
    assert_eq!(player.up.len(), 1);
    player.tool(Key::C);
    assert!(
        player
            .with(|it, around, _| it.drawn(around, &|_| false))
            .is_empty()
    );

    // What is taken in hand is not up meanwhile, and is again where it was once put back.
    player.look_at(0.0, 1.0, 9.1);
    player.tool(Key::Enter);
    assert!(player.builder.is_holding());
    player.wait(1.0);
    assert!(player.up.values().all(|up| up.feet.is_empty()));
    player.tool(Key::Escape);
    player.wait(1.0);
    assert_eq!(player.up.values().next().unwrap().feet.len(), 1);

    // It is there the next time they play, without anybody asking.
    player.builder = Builder::default();
    player.up.clear();
    player.list = PlaceList::default();
    assert_eq!(player.wait(1.0), 1);
    assert_eq!(player.up.len(), 1);
    player.builder.open();
    player.choose("Your places: 1");
    player.choose("My place: 1 thing");
    player.choose("Take it out of your world");
    assert_eq!(player.wait(1.0), 1);
    assert!(player.up.is_empty());
}

#[test]
fn the_camera_comes_out_of_a_house_put_down_round_it() {
    let mut player = Player::new();
    player.begin();
    player.hold("house");
    let site = Site {
        ground_m: &|_, _| Some(0.0),
        wall_m: &|_, _| None,
        top_m: &|_| None,
        own: &|_, _, _| None,
        stands: &|_| false,
    };
    let frame = LocalFrame::at(home());
    let at = |up_m: f64| frame.to_world(DVec3::new(0.0, up_m, -12.0));
    let back = frame.direction_to_world(DVec3::new(0.0, 0.6, 0.8));
    // Nothing is put down yet.
    assert_eq!(player.builder.way_out(at(1.5), back, &site), None);
    player.look_at(0.0, 0.0, 12.0);
    player.tool(Key::Space);
    let out = player.builder.way_out(at(1.5), back, &site).unwrap();
    let far_m = out.distance(at(1.5));
    assert!((9.0..35.0).contains(&far_m), "{far_m}");
    // It has come out of that one, and stays wherever it goes next.
    assert_eq!(player.builder.way_out(at(1.5), back, &site), None);
    // From over it one sees it well.
    player.look_at(40.0, 0.0, 12.0);
    player.tool(Key::Space);
    assert_eq!(player.builder.way_out(at(30.0), back, &site), None);
}

#[test]
fn things_go_on_top_of_beside_and_in_line_with_others() {
    let mut player = Player::new();
    player.begin();
    player.hold("house");
    player.look_at(0.0, 0.0, 12.0);
    player.tool(Key::Space);

    // Beside its front, which is at 9 m, and not in it.
    player.look_at(1.0, 1.0, 8.9);
    player.tool(Key::Space);
    assert_eq!(player.puts().len(), 2);
    let (_, north_m) = player.at_m(1);
    assert!((5.0..6.6).contains(&north_m), "{north_m}");
    // In line with the first, half a metre at a time.
    for (measure, value) in [player.at_m(1).0, north_m].into_iter().enumerate() {
        assert!(
            near(value * 2.0, (value * 2.0).round()),
            "{measure}: {value}"
        );
    }

    // On the ground of its own choice, higher, larger and turned.
    player.builder.open();
    player.choose("Things line up: yes");
    player.builder.page = None;
    player.look_at(20.3, 0.0, 3.2);
    for key in [Key::R, Key::I, Key::I, Key::Period, Key::G] {
        player.tool(key);
    }
    player.look_at(20.3, 0.0, 3.2);
    player.tool(Key::Space);
    let put = player.puts()[2].clone();
    assert!(near(player.at_m(2).0, 20.3), "{:?}", player.at_m(2));
    assert_eq!(
        (put.facing_deg, put.raised_m, put.sized),
        (195.0, 0.5, 1.25)
    );
    assert!(put.color.is_some());
    assert!(player.builder.words().0.contains("125%, 0.50 m up"));

    // And one step after the other can be taken back.
    player.tool(Key::Z);
    assert_eq!(player.puts().len(), 2);
    player.tool(Key::Y);
    assert_eq!(player.puts().len(), 3);
    for _ in 0..3 {
        assert!(player.tool(Key::Z).is_empty());
    }
    assert!(matches!(player.tool(Key::Z).as_slice(), [Deed::Tell(_)]));
}

#[test]
fn a_flat_roof_of_the_map_is_built_on_and_its_wall_is_built_against() {
    let mut player = Player::new();
    player.house_m = Some((20.0, 6.0));
    player.begin();
    player.builder.page = Some(Page::People);
    player.choose("stands");
    player.look_at(0.0, 6.0, 25.0);
    player.tool(Key::Space);
    assert!((player.puts()[0].raised_m - 6.0).abs() < 0.1);
    assert!((player.at_m(0).1 - 25.0).abs() < 0.1);

    player.builder.page = Some(Page::People);
    player.choose("dances");
    player.builder.work.as_mut().unwrap().lines_up = false;
    player.look_at(0.0, 2.0, 20.0);
    player.tool(Key::Space);
    assert_eq!(player.puts()[1].raised_m, 0.0);
    let north_m = player.at_m(1).1;
    assert!((19.5..19.8).contains(&north_m), "{north_m}");
}

#[test]
fn people_have_names_looks_and_things_to_say() {
    let mut player = Player::new();
    player.begin();
    for does in ["stands", "sits"] {
        player.builder.page = Some(Page::People);
        player.choose(does);
        player.look_at(if does == "sits" { 3.0 } else { 0.0 }, 0.0, 5.0);
        player.tool(Key::Space);
        assert!(!player.builder.is_holding(), "there is one of each");
    }
    player.look_at(0.0, 1.0, 5.0);
    assert!(player.builder.is_somebody());
    player.tool(Key::G);
    assert_eq!(player.lines()[0], "Rosa");
    let looks = |player: &Player| match &player.puts()[0].content {
        Content::Person { looks, .. } => *looks,
        other => panic!("{other:?}"),
    };
    let before = looks(&player);
    player.choose("Another look");
    assert_ne!(looks(&player), before);
    player.choose("Somebody who stands");
    player.choose("Somebody who sits");

    let deeds = player.choose("Something more they say");
    assert_eq!(deeds, [Deed::Type(Typing::Line)]);
    assert!(player.builder.awaits_words() && !player.builder.is_open());
    player.with(|it, _, store| it.typed("  Mind the step ", Language::English, store));
    let [Deed::Type(Typing::Name)] = player.choose("Give them a name").as_slice() else {
        panic!("no name is typed");
    };
    player.with(|it, _, store| it.typed("Leo", Language::English, store));
    let Content::Person {
        name, says, does, ..
    } = &player.puts()[0].content
    else {
        panic!("nobody");
    };
    // The other one is called that already.
    assert_eq!((name.as_str(), *does), ("leo-2", Does::Dances));
    assert_eq!(says.as_slice(), ["Mind the step"]);

    player.builder.page = None;
    player.look_at(0.0, 1.0, 5.0);
    player.tool(Key::V);
    player.look_at(-3.0, 0.0, 5.0);
    player.tool(Key::Space);
    assert_eq!(player.puts().len(), 3);
    player.look_at(-3.0, 1.0, 5.0);
    player.tool(Key::Backspace);
    assert_eq!(player.puts().len(), 2);
}

#[test]
fn a_place_goes_to_friends_and_back_as_a_file() {
    let mut player = Player::new();
    player.begin();
    player.hold("house");
    player.look_at(0.0, 0.0, 12.0);
    player.tool(Key::Space);
    player.tool(Key::Escape);
    player.tool(Key::Escape);
    player.choose("Name it and share it");
    player.choose("Give it a name");
    player.with(|it, _, store| it.typed("Beach camp", Language::English, store));
    assert_eq!(player.lines()[0], "Beach camp");
    let deeds = player.choose("Make a file to send to friends");
    let [Deed::Give(name, text)] = deeds.as_slice() else {
        panic!("{deeds:?}");
    };
    assert_eq!(name, "beach-camp.mod");
    assert!(text.contains("by Ann\n"), "{text}");
    player.builder.open();
    let deeds = player.choose("Keep it and stop building");
    assert_eq!(
        deeds,
        [Deed::Tell("Beach camp is with your places".to_owned())]
    );
    assert!(!player.builder.is_building());
    player.wait(1.0);
    assert_eq!(player.up.len(), 1, "the one of the earlier name is gone");

    let take = |player: &mut Player, text: &str| {
        player.with(|it, _, store| it.take_in(&[text.to_owned()], store))
    };
    assert_eq!(take(&mut player, text), "You have it already");
    let another = text.replace(" 180\n", " 90\n");
    assert_ne!(another, *text);
    assert_eq!(
        take(&mut player, &another),
        "Beach camp 2 is with your places"
    );
    let mut friend = Player::new();
    assert_eq!(take(&mut friend, text), "Beach camp is with your places");
    friend.wait(1.0);
    assert_eq!(friend.up.len(), 1);
    assert!(!take(&mut friend, "nonsense").is_empty());
    friend.builder.open();
    friend.choose("Your places: 1");
    friend.choose("Beach camp");
    friend.choose("Throw it away");
    friend.choose("Yes, throw it away");
    friend.wait(1.0);
    assert!(friend.up.is_empty());
}

#[test]
fn a_server_is_asked_for_what_is_built_and_no_more_than_once_a_second() {
    let mut player = Player::new();
    player.is_own = false;
    player.begin();
    player.hold("house");
    for east in 0..4 {
        player.look_at(f64::from(east) * 12.0 - 20.0, 0.0, 12.0);
        player.tool(Key::Space);
    }
    assert_eq!(player.puts().len(), 4);
    assert_eq!(player.wait(3.0), 1);
    // By another name it is still the same place, and stands there once.
    player.builder.typed_for = Some(TypedFor::Title);
    player.with(|it, _, store| it.typed("Camp", Language::English, store));
    player.wait(4.0);
    let titles: Vec<_> = player.up.values().map(|up| &up.put.shown.title).collect();
    assert_eq!(titles, ["Camp"]);
    player.builder.typed_for = Some(TypedFor::Title);
    player.with(|it, _, store| it.typed("My place", Language::English, store));
    player.wait(4.0);
    assert_eq!(player.up.len(), 1);
    player.builder.page = None;
    player.tool(Key::Escape);
    player.tool(Key::Escape);
    player.choose("Keep it and stop building");
    // On a server it stays until somebody takes it down.
    assert_eq!(player.wait(3.0), 0);
    player.builder.open();
    player.choose("Your places: 1");
    player.choose("My place");
    let deeds = player.choose("Take it down here");
    let [Deed::Ask(PlaceAsk::TakeDown(number))] = deeds.as_slice() else {
        panic!("{deeds:?}");
    };
    player.answer(PlaceAsk::TakeDown(*number));
    assert_eq!(player.wait(3.0), 0);
    player.builder.open();
    player.choose("Your places: 1");
    player.choose("My place");
    let deeds = player.choose("Put it up here for everybody");
    assert!(matches!(deeds.as_slice(), [Deed::Ask(PlaceAsk::Put(_))]));

    // Others keep a copy of what they like.
    for deed in deeds {
        let Deed::Ask(ask) = deed else { continue };
        player.answer(ask);
    }
    player.builder.open();
    player.choose("Places on this server: 1");
    player.choose("My place, by Ann");
    player.choose("Keep a copy of it");
    assert_eq!(player.lines()[1], "You have it already");
}

#[test]
fn a_place_that_a_server_refuses_is_not_asked_for_for_ever() {
    let mut player = Player::new();
    player.is_own = false;
    player.begin();
    player.hold("house");
    player.look_at(0.0, 0.0, 12.0);
    player.tool(Key::Space);
    let mut asks = 0;
    for _ in 0..600 {
        asks += player
            .with(|it, around, store| it.follow(around, 0.1, store))
            .len();
    }
    assert_eq!(asks, MOST_ASKS as usize);
}

#[test]
fn every_page_can_be_chosen_from_with_the_digits() {
    let mut player = Player::new();
    player.begin();
    for (theme, it) in kit().iter().enumerate() {
        player.builder.page = Some(Page::Theme(theme));
        assert_eq!(player.lines().len(), it.groups.len() + 3, "{}", it.title);
        for (group, it) in it.groups.iter().enumerate() {
            player.builder.page = Some(Page::Group(theme, group));
            assert_eq!(player.lines().len(), it.models.len() + 3, "{}", it.title);
        }
    }
    // From a group back to its theme, and from there to all of them.
    player.builder.page = Some(Page::Group(2, 1));
    player.choose("Back");
    assert_eq!(player.builder.page, Some(Page::Theme(2)));
    player.choose("Back");
    assert_eq!(player.builder.page, Some(Page::Themes));
}

#[test]
fn small_things_stand_side_by_side_on_a_table_and_not_on_the_air_over_it() {
    let mut player = Player::new();
    player.begin();
    // Its lamp and its laptop reach higher than its top does.
    player.hold("writing-desk");
    player.look_at(0.0, 0.0, 5.0);
    player.tool(Key::Space);
    for (number, (word, east_m)) in [("apple", 0.0), ("mug", 0.2)].into_iter().enumerate() {
        player.hold(word);
        player.look_at(east_m, 0.75, 5.25);
        player.tool(Key::Space);
        let put = &player.puts()[number + 1];
        assert!((0.7..0.8).contains(&put.raised_m), "{word}: {put:?}");
    }
    let apart_m = player.at_m(2).0 - player.at_m(1).0;
    assert!(near(apart_m, 0.2), "{apart_m}");
    // What stands on it can be taken again, and so can the desk under it.
    player.tool(Key::C);
    let (east_m, north_m) = player.at_m(1);
    player.look_at(east_m, 0.79, north_m);
    assert_eq!(player.builder.words().0, "An apple, 0.75 m up");
    player.look_at(-0.4, 0.3, 5.0);
    assert!(player.builder.words().0.starts_with("A desk"));
}

#[test]
fn a_place_has_no_more_detail_than_can_be_drawn() {
    let mut player = Player::new();
    player.begin();
    player.builder.work.as_mut().unwrap().lines_up = false;
    player.hold("drum-kit");
    let mut told = Vec::new();
    while player.puts().len() < ow_mods::MOST_PLACES && told.is_empty() {
        player.look_at(0.0, 0.0, 5.0 + player.puts().len() as f64 * 0.01);
        told = player.tool(Key::Space);
    }
    // One place full of the largest of them still stands.
    assert_eq!(player.puts().len(), ow_mods::MOST_PLACES, "{told:?}");
}

/// Which of some things of the map a look meets first.
fn own_along(owns: &[Own], eye: DVec3, along: DVec3, far_m: f64) -> Option<Own> {
    (owns.iter())
        .filter_map(|own| {
            let far_m = meets(&own.boxes, (own.foot, own.facing_deg), (eye, along), far_m)?;
            Some(Own {
                far_m,
                ..own.clone()
            })
        })
        .min_by(|a, b| a.far_m.total_cmp(&b.far_m))
}

/// Something of the map so far east and north of home.
fn own(thing: MapThing, (east_m, north_m): (f64, f64)) -> Own {
    let place =
        Geodetic::from_ecef(LocalFrame::at(home()).to_world(DVec3::new(east_m, 0.0, -north_m)));
    let at = GeoPoint::new(place.longitude_deg(), place.latitude_deg());
    let put = put_of(&Added {
        thing: thing.clone(),
        at,
        base_m: 0.0,
        facing_rad: 0.0,
    });
    Own {
        without: without(thing.kind(), at),
        put: Some(put),
        name: thing.name(),
        foot: Geodetic {
            height_m: 0.0,
            ..place
        },
        facing_deg: 0.0,
        boxes: boxes_of(&thing),
        far_m: 0.0,
    }
}

fn tree() -> MapThing {
    MapThing::Tree {
        species: TreeSpecies::ALL[2],
        height_m: 6.0,
        crown_m: 2.0,
    }
}

fn house() -> MapThing {
    MapThing::Building(Arc::new(Shell {
        outline_m: vec![(-4.0, -3.0), (4.0, -3.0), (4.0, 3.0), (-4.0, 3.0)],
        ground_m: vec![0.0, 1.0, 1.0, 0.0],
        height_m: 5.0,
        roof: Roof::Flat,
        roof_height_m: 0.0,
        wall_color: [200, 190, 180],
        roof_color: [90; 3],
        purpose: Purpose::House,
        style: Style::Plain,
        inside: Vec::new(),
    }))
}

/// Who builds in a world of a tree 5 m west and a house 15 m north.
fn neighbour() -> Player {
    let mut player = Player::new();
    player.owns = vec![own(tree(), (-5.0, 0.0)), own(house(), (0.0, 15.0))];
    player.with(|builder, _, _| builder.open());
    player.choose("Build a place here");
    player.tool(Key::Escape);
    if player.with(|builder, _, _| builder.is_open()) {
        player.tool(Key::Escape);
        player.with(|builder, around, store| builder.press(Key::Digit0, around, 0.0, store));
    }
    player
}

fn contents(player: &Player) -> Vec<&Content> {
    let puts = player.builder.layout().unwrap().puts();
    puts.iter().map(|put| &put.content).collect()
}

fn shown_changes(player: &Player) -> Changes {
    let up = player.up.values().map(|up| &up.put.shown.things.map);
    Changes::of_all(up)
}

#[test]
fn a_tree_of_the_map_is_moved_in_one_step() {
    let mut player = neighbour();
    player.look_at(-5.0, 1.0, 0.0);
    assert!(player.builder.words().0.len() > 2);
    assert_eq!(player.builder.is_of_map(), (true, false));
    assert!(player.tool(Key::Space).is_empty());
    assert!(player.builder.is_holding());
    // It is gone where it stood as long as it is held, as others see it.
    player.look_at(3.0, 0.0, 2.0);
    player.tool(Key::R);
    player.tool(Key::I);
    player.look_at(3.0, 0.0, 2.0);
    assert!(player.tool(Key::Space).is_empty());
    assert!(!player.builder.is_holding(), "there is one of it");
    let [
        Content::Without(TakenKind::Tree),
        Content::Map { thing, base_m },
    ] = contents(&player)[..]
    else {
        panic!("{:?}", contents(&player));
    };
    assert_eq!((thing, *base_m), (&tree(), LIFT_M));
    player.wait(3.0);
    let changes = shown_changes(&player);
    assert_eq!((changes.taken.len(), changes.added.len()), (1, 1));
    assert!((changes.added[0].facing_rad.to_degrees() - TURN_DEG).abs() < 0.1);

    player.tool(Key::Z);
    assert!(contents(&player).is_empty());
    player.wait(3.0);
    assert!(shown_changes(&player).is_empty());
    player.tool(Key::Y);
    assert_eq!(contents(&player).len(), 2);
}

#[test]
fn what_is_held_of_the_map_goes_back_when_it_is_let_go() {
    let mut player = neighbour();
    player.look_at(3.0, 0.0, 2.0);
    player.with(|builder, _, _| {
        let content = Content::Thing("bench".to_owned());
        builder.work.as_mut().unwrap().hold(content, 0.0);
    });
    player.look_at(3.0, 0.0, 2.0);
    player.tool(Key::Space);
    player.tool(Key::C);
    player.look_at(-5.0, 1.0, 0.0);
    player.tool(Key::Space);
    player.wait(3.0);
    assert_eq!(shown_changes(&player).taken.len(), 1);
    player.tool(Key::C);
    player.wait(3.0);
    assert!(shown_changes(&player).is_empty());
}

#[test]
fn a_house_of_the_map_finds_its_feet_where_it_is_put() {
    let mut player = neighbour();
    player.look_at(0.0, 5.0, 15.0);
    assert_eq!(player.builder.words().0, "Building");
    // It keeps its colour, and is turned in the hands.
    for key in [Key::G, Key::Period, Key::R] {
        assert!(matches!(player.tool(key)[..], [Deed::Tell(_)]), "{key:?}");
    }
    player.tool(Key::Space);
    player.owns.clear();
    player.look_at(0.0, 0.0, 30.0);
    player.tool(Key::Space);
    let [
        Content::Without(TakenKind::Building),
        Content::Map { thing, base_m },
    ] = contents(&player)[..]
    else {
        panic!("{:?}", contents(&player));
    };
    let MapThing::Building(shell) = thing else {
        panic!("{thing:?}");
    };
    assert!(shell.ground_m.is_empty(), "the ground is level there");
    assert_eq!(*base_m, 0.0);
    // It is one of the things of the place now.
    player.look_at(0.0, 5.0, 30.0);
    assert!(player.builder.aimed().is_some());
}

#[test]
fn what_is_taken_from_the_map_can_be_put_back() {
    let mut player = neighbour();
    player.look_at(-5.0, 1.0, 0.0);
    player.tool(Key::Backspace);
    player.look_at(0.0, 5.0, 15.0);
    player.tool(Key::Backspace);
    assert!(player.builder.words().1.ends_with(", 2 taken from the map"));
    player.with(|builder, _, _| builder.open());
    player.choose("Taken from the map: 2");
    player.choose("Building");
    assert!(matches!(
        contents(&player)[..],
        [Content::Without(TakenKind::Tree)]
    ));
    player.choose("Tree");
    assert!(contents(&player).is_empty());
}

#[test]
fn a_copy_leaves_the_map_as_it_is_and_a_fence_only_goes() {
    let mut player = neighbour();
    player.look_at(-5.0, 1.0, 0.0);
    player.tool(Key::V);
    for east_m in [2.0, 5.0] {
        player.look_at(east_m, 0.0, 2.0);
        player.tool(Key::Space);
    }
    assert!(player.builder.is_holding(), "there is another");
    assert_eq!(contents(&player).len(), 2);
    player.tool(Key::C);
    let mut fence = own(tree(), (-5.0, 0.0));
    (fence.put, fence.name) = (None, "fence");
    (fence.without.content) = Content::Without(TakenKind::Fence);
    player.owns = vec![fence];
    player.look_at(-5.0, 1.0, 0.0);
    assert_eq!(player.builder.is_of_map(), (true, true));
    assert!(matches!(player.tool(Key::Space)[..], [Deed::Tell(_)]));
    assert!(player.tool(Key::V).is_empty());
    assert_eq!(contents(&player).len(), 3);
}

#[test]
fn every_theme_can_be_reached_and_gone_back_from() {
    let mut player = Player::new();
    player.begin();
    for theme in kit() {
        player.hold(theme.groups[0].models[0].word);
        player.builder.work.as_mut().unwrap().held = None;
    }
    let last = kit().len() - 1;
    let more = (last - FIRST_THEMES) / A_PAGE * A_PAGE;
    for (page, before) in [
        (Page::Group(last, 0), Page::Theme(last)),
        (Page::Theme(last), Page::MoreThemes(more)),
        (Page::MoreThemes(more), Page::Themes),
        (Page::Theme(0), Page::Themes),
        (Page::Found(Vec::new(), 0), Page::Themes),
    ] {
        assert_eq!(player.builder.before(&page), Some(before));
    }
}

#[test]
fn things_are_found_by_what_they_are_called() {
    let mut player = Player::new();
    player.begin();
    player.builder.page = Some(Page::Themes);
    let deeds = player.choose("Look for a thing by its name");
    assert_eq!(deeds, [Deed::Type(Typing::Thing)]);
    player.with(|it, _, store| it.typed("sail boat xyz", Language::English, store));
    assert_eq!(player.lines()[1], "Nothing is called that");
    for (words, language, wanted) in [
        ("Greenhouse", Language::English, "greenhouse"),
        ("  shipping CONT", Language::English, "shipping-container"),
        (
            "contenedor maritimo",
            Language::Spanish,
            "shipping-container",
        ),
        ("دفيئة", Language::Arabic, "greenhouse"),
        ("greenh", Language::Arabic, "greenhouse"),
        ("دفيئة", Language::English, ""),
        ("", Language::English, ""),
    ] {
        let found = found(words, language);
        let is_there = found.contains(&wanted);
        assert_eq!(is_there, !wanted.is_empty(), "{words}: {found:?}");
    }
    // What is called so comes first, then all that is in a group called so.
    let harbor = found("harbor", Language::English);
    assert_eq!(harbor.first(), Some(&"harbor-light"), "{harbor:?}");
    assert!(harbor.contains(&"crab-pot"), "{harbor:?}");

    player.builder.page = None;
    player.builder.have_typed(TypedFor::Thing);
    player.with(|it, _, store| it.typed("a", Language::English, store));
    player.choose("More");
    player.choose("1 ");
    assert!(player.builder.is_holding());
}
