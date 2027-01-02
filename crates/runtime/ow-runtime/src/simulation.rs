//! The whole application as a host sees it: one call per frame.

use crate::speed_page::WHOLE;
use crate::{
    Client, ClientPorts, DoorRequest, DoorStands, Entry, Moderators, SaveKeeper, SaveNews,
    SaveSlot, SaveWish, Server, ServerPorts,
};
use ow_null::{LoopbackNet, NullNet};
use ow_port_net::NetPort;
use ow_port_platform::{FrameControl, FrameHandler};
use ow_port_telemetry::{Severity, SpanId};
use ow_session::SaveGame;
use ow_time::FixedStep;

/// Makes the server of a world that somebody steps into: from the adapters it is to
/// have, where they step in, and the game as they left it if they were in it before.
/// The adapters may have served an earlier world, so what holds something of it, such
/// as the physics, is to be replaced. Their network endpoint is right as it is.
pub type WorldMaker = Box<dyn FnMut(ServerPorts, Entry, Option<SaveGame>) -> Server + Send>;

/// The way in and out of a world that can also be looked at from outside.
struct Way {
    maker: WorldMaker,
    /// What the server is made from, while there is none.
    ports: Option<ServerPorts>,
    /// The game as the player left it.
    left: Option<SaveGame>,
}

/// A server half, a client half, or both, driven by real elapsed time.
pub struct Simulation {
    server: Option<Server>,
    client: Option<Client>,
    fixed_step: FixedStep,
    saves: Option<SaveKeeper>,
    way: Option<Way>,
}

impl Simulation {
    /// Single player: a server and a client in one process, joined by an
    /// in-process loopback connection. Whatever network adapters the two port
    /// sets carried are replaced.
    pub fn single_player(
        server_ports: ServerPorts,
        client_ports: ClientPorts,
        tick_rate_hz: f64,
    ) -> Self {
        let mut simulation = Self::hosting(server_ports, client_ports, tick_rate_hz, |own| own);
        if let Some(client) = &mut simulation.client {
            client.set_can_wait(true);
        }
        simulation
    }

    /// A game its player lets others into: a server and a client in one process, as in
    /// [`Simulation::single_player`]. `open` is given the server's end of the connection
    /// between the two and gives back that end together with those by which others come
    /// in. The world waits for nobody, as it is not one player's alone.
    pub fn hosting(
        mut server_ports: ServerPorts,
        mut client_ports: ClientPorts,
        tick_rate_hz: f64,
        open: impl FnOnce(Box<dyn NetPort>) -> Box<dyn NetPort>,
    ) -> Self {
        let (server_net, client_net) = LoopbackNet::pair();
        server_ports.net = open(Box::new(server_net));
        client_ports.net = Box::new(client_net);
        let server = Server::new(server_ports, tick_rate_hz);
        let fixed_step = FixedStep::new(server.clock().step_seconds());
        Self {
            server: Some(server),
            client: Some(Client::new(client_ports)),
            fixed_step,
            saves: None,
            way: None,
        }
    }

    /// A world looked at from outside that the player can step into and out of again,
    /// in one process. There is no server until they step in; `maker` makes it then,
    /// from `server_ports`.
    pub fn from_outside(
        server_ports: ServerPorts,
        client_ports: ClientPorts,
        tick_rate_hz: f64,
        maker: WorldMaker,
    ) -> Self {
        let mut client = Client::new(client_ports);
        client.set_can_wait(true);
        client.set_door(DoorStands::Outside);
        Self {
            server: None,
            client: Some(client),
            fixed_step: FixedStep::new(1.0 / tick_rate_hz.max(1.0)),
            saves: None,
            way: Some(Way {
                maker,
                ports: Some(server_ports),
                left: None,
            }),
        }
    }

    /// Lets the player of a world in this process step out of it, look at it from
    /// outside, and step in again, for which `maker` makes the server.
    pub fn open_door(&mut self, maker: WorldMaker) {
        let (Some(_), Some(client)) = (&self.server, &mut self.client) else {
            return;
        };
        client.set_door(DoorStands::Inside);
        self.way = Some(Way {
            maker,
            ports: None,
            left: None,
        });
    }

    /// A dedicated server with no client half.
    pub fn dedicated_server(server_ports: ServerPorts, tick_rate_hz: f64) -> Self {
        let server = Server::new(server_ports, tick_rate_hz);
        let fixed_step = FixedStep::new(server.clock().step_seconds());
        Self {
            server: Some(server),
            client: None,
            fixed_step,
            saves: None,
            way: None,
        }
    }

    /// A client connected to a server elsewhere through its network port.
    pub fn remote_client(client_ports: ClientPorts) -> Self {
        Self {
            server: None,
            client: Some(Client::new(client_ports)),
            fixed_step: FixedStep::new(1.0 / 60.0),
            saves: None,
            way: None,
        }
    }

    /// The server half, if this process runs one.
    pub fn server(&self) -> Option<&Server> {
        self.server.as_ref()
    }

    /// The server half, for adding modules.
    pub fn server_mut(&mut self) -> Option<&mut Server> {
        self.server.as_mut()
    }

    /// The client half, if this process runs one.
    pub fn client(&self) -> Option<&Client> {
        self.client.as_ref()
    }

    /// The client half, for adding modules.
    pub fn client_mut(&mut self) -> Option<&mut Client> {
        self.client.as_mut()
    }

    /// Saves the session with `keeper` from now on: when the player asks,
    /// as often as the keeper is set to, and as the simulation is dropped.
    /// Only a process with the server half has a game to save.
    pub fn keep_saves(&mut self, keeper: SaveKeeper) {
        self.saves = Some(keeper);
    }

    fn game_now(server: Option<&Server>) -> Option<SaveGame> {
        server?.world().resource::<SaveGame>().cloned()
    }

    fn log_save(&mut self, news: &SaveNews) {
        let severity = if news.failed {
            Severity::Warning
        } else {
            Severity::Info
        };
        let kept = self.way.as_mut().and_then(|way| way.ports.as_mut());
        let ports = self.server.as_mut().map(Server::ports_mut).or(kept);
        if let Some(ports) = ports {
            let words = format!("play: {}", news.words);
            ports.telemetry.log(severity, "saves", &words);
        }
    }

    /// Passes on the player's wish to save and tells them what came of it.
    fn step_saves(&mut self, elapsed_seconds: f64) {
        let wish = self.client.as_mut().and_then(Client::take_save_wish);
        if let Some(SaveWish::Back(slot)) = wish {
            let news = match self.go_back(slot) {
                Ok(()) => SaveNews {
                    words: "You are back in the game as it was saved".to_owned(),
                    failed: false,
                },
                Err(words) => SaveNews {
                    words,
                    failed: true,
                },
            };
            self.tell_save(&news);
            return;
        }
        let asked = wish.is_some();
        let news = match (&mut self.saves, &self.server) {
            (Some(keeper), Some(_)) => {
                let refused = match wish {
                    Some(SaveWish::Apart) => keeper.ask_apart().err(),
                    Some(SaveWish::Over(slot)) => {
                        keeper.ask_over(slot);
                        None
                    }
                    Some(_) => {
                        keeper.ask();
                        None
                    }
                    None => None,
                };
                let server = self.server.as_ref();
                let now = server.and_then(|server| server.world().resource::<SaveGame>());
                match now {
                    Some(game) if game.bearing.is_over => keeper.life_has_ended(game.life),
                    Some(_) => keeper.life_goes_on(),
                    None => {}
                }
                let news = keeper.step(elapsed_seconds, || Self::game_now(server));
                let refused = refused.map(|words| SaveNews {
                    words,
                    failed: true,
                });
                refused.or(news)
            }
            (_, None) if asked => Some(SaveNews {
                words: "The server keeps this game".to_owned(),
                failed: false,
            }),
            (None, Some(_)) if asked => Some(SaveNews {
                words: "This game was started with nowhere to save to".to_owned(),
                failed: true,
            }),
            _ => None,
        };
        if let Some(news) = news {
            self.tell_save(&news);
        }
        // What can be gone back to is of use only where there is a way back.
        if let (Some(keeper), Some(client), Some(_)) =
            (&mut self.saves, &mut self.client, &self.way)
            && let Some(games) = keeper.changed_games()
        {
            client.set_saved_games(games);
        }
    }

    fn tell_save(&mut self, news: &SaveNews) {
        self.log_save(news);
        if let Some(client) = &mut self.client {
            client.tell(&news.words);
        }
    }

    /// Ends the game that is being played, once it is saved, and goes on from one that was
    /// kept, or gives the words for why it does not.
    fn go_back(&mut self, slot: SaveSlot) -> Result<(), String> {
        let (Some(way), Some(client), Some(saves)) =
            (&mut self.way, &mut self.client, &mut self.saves)
        else {
            return Err("There is no way back to a saved game from here".to_owned());
        };
        // It is read first, as the save of this game may take its place.
        let game = saves.read(slot)?;
        let state = |save: Option<SaveGame>| save.map(|save| save.state);
        let here = state(Self::game_now(self.server.as_ref())).or(state(way.left.clone()));
        if here.is_some_and(|here| here != game.state) {
            return Err("That game was played on another state of the world".to_owned());
        }
        if let Some(server) = self.server.take() {
            let left = Self::game_now(Some(&server));
            way.ports = Some(server.into_ports());
            if let Some(news) = saves.finish(left).filter(|news| news.failed)
                && let Some(ports) = &mut way.ports
            {
                let words = format!("play: {}", news.words);
                ports.telemetry.log(Severity::Warning, "saves", &words);
            }
        }
        let Some(mut ports) = way.ports.take() else {
            return Err("There is no way back to a saved game from here".to_owned());
        };
        let (server_net, client_net) = LoopbackNet::pair();
        ports.net = Box::new(server_net);
        let entry = Entry {
            latitude_rad: game.latitude_rad,
            longitude_rad: game.longitude_rad,
            heading_rad: game.facing_rad,
            world_seconds: game.world_seconds,
            weather: None,
            as_left: true,
        };
        way.left = None;
        self.server = Some((way.maker)(ports, entry, Some(game)));
        client.join_server(Box::new(client_net));
        client.set_door(DoorStands::Inside);
        Ok(())
    }

    /// Lets the player in or out, if they asked for it.
    fn step_door(&mut self) {
        let (Some(way), Some(client)) = (&mut self.way, &mut self.client) else {
            return;
        };
        let told = match client.take_door_request() {
            Some(DoorRequest::Enter(entry)) => {
                let Some(mut ports) = way.ports.take() else {
                    return;
                };
                let (server_net, client_net) = LoopbackNet::pair();
                ports.net = Box::new(server_net);
                self.server = Some((way.maker)(ports, entry, way.left.take()));
                client.join_server(Box::new(client_net));
                client.set_door(DoorStands::Inside);
                None
            }
            Some(DoorRequest::Leave) => {
                let Some(server) = self.server.take() else {
                    return;
                };
                way.left = Self::game_now(Some(&server));
                way.ports = Some(server.into_ports());
                client.join_server(Box::new(NullNet));
                client.set_door(DoorStands::Outside);
                let game = way.left.clone();
                self.saves.as_mut().and_then(|saves| saves.finish(game))
            }
            None => None,
        };
        if let Some(news) = told {
            self.log_save(&news);
        }
    }

    /// Whoever keeps a game that others come into moderates it.
    fn appoint_host(&mut self) {
        let (Some(server), Some(client)) = (&mut self.server, &self.client) else {
            return;
        };
        let Some((name, token)) = client.identity().filter(|_| !client.is_alone()) else {
            return;
        };
        let world = server.world_mut();
        let known = world.resource::<Moderators>();
        if known.is_some_and(|known| known.0.holds(token)) {
            return;
        }
        let mut moderators = known.cloned().unwrap_or_default();
        if moderators.0.appoint(token, name) {
            world.insert_resource(moderators);
        }
    }

    /// Has both halves measure themselves while the player wants to see it, and begins the
    /// span of the whole frame.
    fn begin_frame(&mut self) -> Option<SpanId> {
        let client = self.client.as_mut()?;
        let shows_speed = client.shows_speed();
        client.ports_mut().telemetry.watch(shows_speed);
        if let Some(server) = &mut self.server {
            server.ports_mut().telemetry.watch(shows_speed);
        }
        Some(client.ports_mut().telemetry.begin_span(WHOLE))
    }

    /// Ends that span, and tells the client how the world's half is doing.
    fn end_frame(&mut self, span: Option<SpanId>) {
        let (Some(client), Some(span)) = (&mut self.client, span) else {
            return;
        };
        client.ports_mut().telemetry.end_span(span);
        let world = self.server.as_ref().map(|server| &server.ports().telemetry);
        client.know_world_speed(
            world.map(|world| world.recent()).unwrap_or_default(),
            || world.map(|world| world.measured()).unwrap_or_default(),
        );
    }

    /// Advances by `elapsed_seconds` of real time: as many fixed server ticks
    /// as are due, then one client frame. While the player of a world of
    /// their own takes pictures, no ticks are, and there are fewer where they slowed it down.
    pub fn advance(&mut self, elapsed_seconds: f64) -> FrameControl {
        let span = self.begin_frame();
        self.appoint_host();
        let pace = self.client.as_ref().map_or(1.0, Client::pace);
        let ticks = self.fixed_step.update(elapsed_seconds * pace);
        let waits = self.client.as_ref().is_some_and(Client::is_waiting);
        let ticks = match &mut self.client {
            Some(client) if !waits => client.let_pass(ticks),
            _ => ticks,
        };
        if let Some(server) = self.server.as_mut().filter(|_| !waits) {
            for _ in 0..ticks {
                server.tick();
            }
        }
        if let Some(client) = &mut self.client {
            client.frame(elapsed_seconds);
        }
        self.step_door();
        self.step_saves(elapsed_seconds);
        self.end_frame(span);
        if self.client.as_ref().is_some_and(Client::exit_requested) {
            return FrameControl::Exit;
        }
        FrameControl::Continue
    }
}

impl Drop for Simulation {
    /// The last save of a session that is kept.
    fn drop(&mut self) {
        let game = Self::game_now(self.server.as_ref());
        if let Some(news) = self.saves.as_mut().and_then(|saves| saves.finish(game)) {
            self.log_save(&news);
        }
    }
}

impl FrameHandler for Simulation {
    fn frame(&mut self, elapsed_seconds: f64) -> FrameControl {
        self.advance(elapsed_seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ClientContext, ClientModule, ServerContext, ServerModule};
    use ow_null::MemoryStorage;
    use ow_port_storage::StoragePort;
    use std::sync::{Arc, Mutex};

    /// A server whose game says how long it has been played.
    struct Game;

    impl ServerModule for Game {
        fn name(&self) -> &str {
            "game"
        }
        fn tick(&mut self, context: &mut ServerContext<'_>) {
            let world_seconds = context.clock.simulated_seconds();
            context.world.insert_resource(SaveGame {
                world_seconds,
                weather_seed: 0,
                state: "as-built".to_owned(),
                latitude_rad: 0.6,
                longitude_rad: -2.0,
                health: 1.0,
                ..SaveGame::default()
            });
        }
    }

    /// A player who has their world stand still, and go on for three ticks in the fifth frame.
    #[derive(Default)]
    struct Holds {
        frames: u32,
        with_list: bool,
    }

    impl ClientModule for Holds {
        fn name(&self) -> &str {
            "holds"
        }
        fn frame(&mut self, context: &mut ClientContext<'_>) {
            self.frames += 1;
            context.have_world_go(!self.with_list, None);
            if self.with_list {
                context.show_list(&["One".to_owned()]);
                context.go_on();
            } else if self.frames == 5 {
                context.have_it_step(3);
            }
        }
    }

    /// How many ticks a world of one's own went on for in twenty frames.
    fn ticks_of(holds: Holds, is_alone: bool) -> u64 {
        let (server, client) = (ServerPorts::null(), ClientPorts::null());
        let mut simulation = if is_alone {
            Simulation::single_player(server, client, 60.0)
        } else {
            Simulation::hosting(server, client, 60.0, |own| own)
        };
        let client = simulation.client_mut().unwrap();
        client.add_module(Box::new(holds));
        for _ in 0..20 {
            simulation.advance(1.01 / 60.0);
        }
        simulation.server().unwrap().clock().tick().0
    }

    #[test]
    fn a_world_of_ones_own_stands_still_and_steps() {
        // The first frame is over before anybody can have it stand still.
        assert_eq!(ticks_of(Holds::default(), true), 4);
        // One that others may be in goes on, and so does one with a list that lets it.
        assert_eq!(ticks_of(Holds::default(), false), 20);
        let lists = Holds {
            with_list: true,
            ..Holds::default()
        };
        assert_eq!(ticks_of(lists, true), 20);
    }

    /// A player who asks for a save on the third frame.
    struct Asks {
        frames: u32,
        heard: Arc<Mutex<Vec<String>>>,
    }

    impl ClientModule for Asks {
        fn name(&self) -> &str {
            "asks"
        }
        fn frame(&mut self, context: &mut ClientContext<'_>) {
            self.frames += 1;
            if self.frames == 3 {
                context.request_save();
            }
            let mut heard = self.heard.lock().unwrap();
            if heard.len() as u64 != context.session.notice_count {
                heard.push(context.session.notice.clone());
            }
        }
    }

    /// Steps in on the third frame, out on the sixth and in again on the ninth.
    struct GoesInAndOut {
        frames: u32,
        seen: Arc<Mutex<Vec<(DoorStands, bool)>>>,
    }

    impl ClientModule for GoesInAndOut {
        fn name(&self) -> &str {
            "goes_in_and_out"
        }
        fn frame(&mut self, context: &mut ClientContext<'_>) {
            self.frames += 1;
            let entry = Entry {
                latitude_rad: 0.5,
                longitude_rad: f64::from(self.frames),
                heading_rad: 0.0,
                world_seconds: 1.0e9,
                weather: None,
                as_left: false,
            };
            match self.frames {
                3 | 9 => context.ask_door(DoorRequest::Enter(entry)),
                6 => context.ask_door(DoorRequest::Leave),
                _ => {}
            }
            let hears = context.snapshot.tick > 0;
            self.seen.lock().unwrap().push((context.door(), hears));
        }
    }

    #[test]
    fn whoever_looks_from_outside_steps_in_and_out_and_finds_their_game_again() {
        let made = Arc::new(Mutex::new(Vec::new()));
        let told = Arc::clone(&made);
        let maker: WorldMaker = Box::new(move |ports, entry, left| {
            told.lock()
                .unwrap()
                .push((entry.longitude_rad, left.is_some()));
            let mut server = Server::new(ports, 60.0);
            server.add_module(Box::new(Game));
            server
        });
        let mut simulation =
            Simulation::from_outside(ServerPorts::null(), ClientPorts::null(), 60.0, maker);
        let store = MemoryStorage::new();
        simulation.keep_saves(SaveKeeper::new(Box::new(store), 0.0));
        let seen = Arc::new(Mutex::new(Vec::new()));
        simulation
            .client_mut()
            .unwrap()
            .add_module(Box::new(GoesInAndOut {
                frames: 0,
                seen: Arc::clone(&seen),
            }));
        for _ in 0..12 {
            simulation.advance(0.05);
        }
        assert_eq!(*made.lock().unwrap(), [(3.0, false), (9.0, true)]);
        let seen = seen.lock().unwrap();
        assert_eq!(seen[2], (DoorStands::Outside, false));
        assert_eq!(seen[4].0, DoorStands::Inside);
        assert_eq!(seen[7], (DoorStands::Outside, false));
        assert_eq!(seen[10].0, DoorStands::Inside);
        assert!(simulation.server().is_some());
    }

    /// Has the game kept apart on the third frame and goes back to it on the ninth.
    struct GoesBack {
        frames: u32,
        heard: Arc<Mutex<Vec<String>>>,
    }

    impl ClientModule for GoesBack {
        fn name(&self) -> &str {
            "goes_back"
        }
        fn frame(&mut self, context: &mut ClientContext<'_>) {
            self.frames += 1;
            let heard = &context.session.notice;
            if !heard.is_empty() && self.heard.lock().unwrap().last() != Some(heard) {
                self.heard.lock().unwrap().push(heard.clone());
            }
            match self.frames {
                3 => context.wish_save(crate::SaveWish::Apart),
                9 => {
                    let games = context.saved_games();
                    assert_eq!(games.len(), 1, "{games:?}");
                    assert_eq!(games[0].slot, SaveSlot::Apart(1));
                    context.wish_save(crate::SaveWish::Back(games[0].slot));
                }
                _ => {}
            }
        }
    }

    #[test]
    fn a_player_goes_back_to_a_game_they_had_kept_and_the_one_they_leave_is_saved() {
        let made = Arc::new(Mutex::new(Vec::new()));
        let told = Arc::clone(&made);
        let maker: WorldMaker = Box::new(move |ports, entry, save| {
            let save = save.map(|save| save.world_seconds);
            told.lock()
                .unwrap()
                .push((entry.as_left, save == Some(entry.world_seconds)));
            let mut server = Server::new(ports, 60.0);
            server.add_module(Box::new(Game));
            server
        });
        let mut simulation =
            Simulation::single_player(ServerPorts::null(), ClientPorts::null(), 60.0);
        simulation.open_door(maker);
        let store = MemoryStorage::new();
        simulation.keep_saves(SaveKeeper::new(Box::new(store), 0.0));
        simulation.server_mut().unwrap().add_module(Box::new(Game));
        let heard = Arc::new(Mutex::new(Vec::new()));
        simulation
            .client_mut()
            .unwrap()
            .add_module(Box::new(GoesBack {
                frames: 0,
                heard: Arc::clone(&heard),
            }));
        for _ in 0..12 {
            simulation.advance(0.05);
        }
        assert_eq!(*made.lock().unwrap(), [(true, true)]);
        let heard = heard.lock().unwrap();
        assert!(heard[0].starts_with("Kept apart"), "{heard:?}");
        assert!(heard[1].starts_with("You are back"), "{heard:?}");
        let games = simulation.saves.as_mut().unwrap();
        let slots: Vec<SaveSlot> = games.stored().iter().map(|game| game.slot).collect();
        assert_eq!(slots, [SaveSlot::ByItself(1), SaveSlot::Apart(1)]);
    }

    #[test]
    fn a_game_played_on_another_state_of_the_world_is_not_gone_back_to() {
        let mut store = MemoryStorage::new();
        let other = SaveGame {
            state: "after the storm".to_owned(),
            ..SaveGame::default()
        };
        store.write("apart-1.owsv", other.encode());
        let maker: WorldMaker = Box::new(|ports, _, _| Server::new(ports, 60.0));
        let mut simulation =
            Simulation::single_player(ServerPorts::null(), ClientPorts::null(), 60.0);
        simulation.open_door(maker);
        simulation.keep_saves(SaveKeeper::new(Box::new(store), 0.0));
        simulation.server_mut().unwrap().add_module(Box::new(Game));
        simulation.advance(0.05);
        let refused = simulation.go_back(SaveSlot::Apart(1)).unwrap_err();
        assert!(refused.contains("another state"), "{refused}");
        assert!(simulation.server().is_some());
    }

    fn played(mut simulation: Simulation, store: Option<MemoryStorage>) -> Vec<String> {
        let heard = Arc::new(Mutex::new(Vec::new()));
        if let Some(server) = simulation.server_mut() {
            server.add_module(Box::new(Game));
        }
        if let Some(client) = simulation.client_mut() {
            client.add_module(Box::new(Asks {
                frames: 0,
                heard: Arc::clone(&heard),
            }));
        }
        if let Some(store) = store {
            simulation.keep_saves(SaveKeeper::new(Box::new(store), 0.0));
        }
        for _ in 0..10 {
            simulation.advance(0.05);
        }
        drop(simulation);
        let heard = heard.lock().unwrap();
        heard.clone()
    }

    #[test]
    fn a_world_of_ones_own_goes_as_slowly_as_asked() {
        let ticks_at = |pace_percent| {
            let mut simulation =
                Simulation::single_player(ServerPorts::null(), ClientPorts::null(), 60.0);
            if let Some(client) = simulation.client_mut() {
                client.set_settings(crate::Settings {
                    pace_percent,
                    ..crate::Settings::default()
                });
            }
            for _ in 0..120 {
                simulation.advance(1.0 / 60.0);
            }
            simulation
                .server()
                .map_or(0, |server| server.clock().tick().0)
        };
        assert!((118..=120).contains(&ticks_at(100)));
        assert!((58..=60).contains(&ticks_at(50)));
    }

    #[test]
    fn a_player_who_asks_for_a_save_is_told_what_came_of_it() {
        let alone = || Simulation::single_player(ServerPorts::null(), ClientPorts::null(), 60.0);
        let saved = played(alone(), Some(MemoryStorage::new()));
        assert_eq!(saved.len(), 1);
        assert!(saved[0].starts_with("Game saved"), "{saved:?}");
        let refused = played(alone(), Some(MemoryStorage::new().read_only()));
        assert!(refused[0].contains("could not be saved"), "{refused:?}");
        let nowhere = played(alone(), None);
        assert!(nowhere[0].contains("nowhere"), "{nowhere:?}");
        let guest = played(Simulation::remote_client(ClientPorts::null()), None);
        assert!(guest[0].contains("server keeps"), "{guest:?}");
    }

    /// A client that takes pictures for some of its frames.
    struct Pictures {
        frames: std::ops::Range<u32>,
        at: u32,
    }

    impl ClientModule for Pictures {
        fn name(&self) -> &str {
            "pictures"
        }
        fn frame(&mut self, context: &mut ClientContext<'_>) {
            self.at += 1;
            if self.frames.contains(&self.at) {
                assert!(context.take_pictures());
            }
        }
    }

    #[test]
    fn a_world_of_ones_own_waits_while_pictures_are_taken() {
        let mut simulation =
            Simulation::single_player(ServerPorts::null(), ClientPorts::null(), 60.0);
        if let Some(client) = simulation.client_mut() {
            client.add_module(Box::new(Pictures {
                frames: 10..20,
                at: 0,
            }));
        }
        let mut ticks = Vec::new();
        for _ in 0..30 {
            simulation.advance(1.0 / 60.0);
            ticks.push(
                simulation
                    .server()
                    .map_or(0, |server| server.clock().tick().0),
            );
        }
        // It stops the frame after it is asked to, and goes on where it was
        // without making up for the time.
        assert_eq!(ticks[9], ticks[18]);
        assert!(ticks[8] < ticks[9] && ticks[18] < ticks[20]);
        assert!(ticks[29] <= ticks[18] + 12, "{ticks:?}");
    }
}
