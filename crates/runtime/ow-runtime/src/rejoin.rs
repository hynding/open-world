//! Going back to a server whose connection was lost.
//!
//! A wireless connection drops for a moment, a phone changes from one mast to the
//! next, a server is started again. The server keeps a player's place for a while, so
//! the client only has to come back: it tries by itself, waiting longer after each try
//! that fails, and tells the player what it is doing. It does not go back to a server
//! that refused the player or put them out.

use crate::again::Again;
use crate::client::Client;
use crate::server_board::{Reach, Reached};
use ow_port_telemetry::Severity;

/// How long nothing at all may come from a server before the connection counts as
/// lost, in seconds. A server speaks to every player many times a second, and some
/// connections never say that they have died.
const SILENT_FOR_S: f64 = 10.0;
/// How long a server has to answer whoever comes back, in seconds.
const ANSWER_WITHIN_S: f64 = 10.0;
/// How long to go on trying, in seconds: long enough for a server to be started again.
const TRIES_FOR_S: f64 = 300.0;

/// How far coming back has got.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// The connection is there, or was never there.
    Fine,
    /// The next try is waited for.
    Waiting,
    /// A connection is being made.
    Reaching,
    /// The connection is made, or nearly, and the server's welcome is waited for: for
    /// this long so far, in seconds.
    Greeting(f64),
}

/// What brings a client back to the server it was on when the connection is lost.
pub struct Rejoin {
    reach: Reach,
    /// Where the server is reached, once there is one.
    address: Option<String>,
    stage: Stage,
    tries: Again,
    /// Whether the server has welcomed the player.
    was_in: bool,
    /// How long ago the connection was lost, in seconds.
    lost_for_s: f64,
}

impl Rejoin {
    /// Makes connections with `reach`, once it is told where the server is.
    pub fn new(reach: Reach) -> Self {
        Self {
            reach,
            address: None,
            stage: Stage::Fine,
            tries: Again::default(),
            was_in: false,
            lost_for_s: 0.0,
        }
    }

    /// Says which server the client is joining, by the address it is reached at.
    pub fn set_address(&mut self, address: &str) {
        self.was_in = false;
        self.follow_to(address);
    }

    /// Says that another server of the same map has the player now, and where it is
    /// reached. They are as much in the game as before, though it has not welcomed
    /// them yet.
    pub fn follow_to(&mut self, address: &str) {
        self.address = Some(address.to_owned());
        self.stage = Stage::Fine;
    }

    /// Whether the connection was lost and is being made again.
    pub fn is_trying(&self) -> bool {
        self.stage != Stage::Fine
    }

    fn give_up(&mut self, client: &mut Client) {
        self.stage = Stage::Fine;
        self.was_in = false;
        client.set_comes_back(false);
    }

    fn fail(&mut self, client: &mut Client, why: &str) {
        log(client, &format!("not back yet: {why}"));
        self.tries.failed();
        self.stage = Stage::Waiting;
    }

    /// Sees to the connection of `client`. Called once a frame, `elapsed_s` seconds of
    /// real time after the last time.
    pub fn poll(&mut self, client: &mut Client, elapsed_s: f64) {
        let Some(address) = self.address.clone() else {
            return;
        };
        if client.session().refusal.is_some() {
            // It is not to be asked again.
            if self.was_in || self.is_trying() {
                self.give_up(client);
            }
            return;
        }
        let ended = client.session().lost().cloned();
        let welcome = client.session().welcome.as_ref();
        let back = welcome.map(|welcome| welcome.back);
        self.lost_for_s += elapsed_s.max(0.0);
        match self.stage {
            Stage::Fine => match ended {
                None => {
                    if back.is_some() {
                        self.was_in = true;
                        client.set_comes_back(true);
                    }
                    if self.was_in && client.unheard_s() >= SILENT_FOR_S {
                        client.lose("nothing more came from it");
                    }
                }
                Some(why) if self.was_in => {
                    log(client, &format!("lost the server at {address}: {why}"));
                    client.set_comes_back(true);
                    self.lost_for_s = 0.0;
                    self.tries = Again::default();
                    self.tries.failed();
                    self.stage = Stage::Waiting;
                }
                // It was never reached, which trying again does not mend.
                Some(_) => {}
            },
            Stage::Waiting if self.lost_for_s > TRIES_FOR_S => self.give_up(client),
            Stage::Waiting => {
                if self.tries.is_due(elapsed_s) {
                    self.stage = Stage::Reaching;
                }
            }
            Stage::Reaching => match (self.reach)(&address) {
                Reached::Waiting => {}
                Reached::Here(net) => {
                    client.rejoin(net);
                    self.stage = Stage::Greeting(0.0);
                }
                Reached::Down(why) => self.fail(client, &why),
            },
            Stage::Greeting(waited_s) => {
                let waited_s = waited_s + elapsed_s.max(0.0);
                // Until there is a new connection, what ended is still the old one.
                let ended = ended.filter(|_| !client.is_rejoining());
                match (ended, back.filter(|_| !client.is_rejoining())) {
                    (Some(why), _) => self.fail(client, &why),
                    (None, Some(back)) => self.arrive(client, back),
                    (None, None) if waited_s > ANSWER_WITHIN_S => {
                        client.lose("no answer");
                        self.fail(client, "no answer");
                    }
                    (None, None) => self.stage = Stage::Greeting(waited_s),
                }
            }
        }
    }

    fn arrive(&mut self, client: &mut Client, back: bool) {
        log(
            client,
            &format!("back after {:.0} seconds", self.lost_for_s),
        );
        self.stage = Stage::Fine;
        client.tell(if back {
            "You are back in the game"
        } else {
            "You are in again, but the server had not kept your place"
        });
    }
}

fn log(client: &mut Client, words: &str) {
    client
        .ports_mut()
        .telemetry
        .log(Severity::Info, "session", &format!("session: {words}"));
}
