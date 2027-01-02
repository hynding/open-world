//! The servers there are to join, asked about before one is chosen.

use ow_port_net::{Delivery, NetEvent, NetPort};
use ow_session::{About, Ask, MessageKind, PLAY_FORMAT_VERSION, message_kind};

/// The most servers a board has: one for each digit from 1.
pub const MAX_SERVERS: usize = 9;
/// How often each server is asked again, in seconds.
const ASK_EVERY_S: f64 = 5.0;
/// How long after a server could not be reached it is tried again, in
/// seconds.
const RETRY_AFTER_S: f64 = 15.0;
/// How long a server has to answer before it is said not to, in seconds.
const ANSWER_WITHIN_S: f64 = 4.0;

/// How far the host has got with a connection a board asked it for.
pub enum Reached {
    /// It is still being made.
    Waiting,
    /// It is made.
    Here(Box<dyn NetPort>),
    /// It cannot be made, for this reason.
    Down(String),
}

/// Makes connections for a board. It is asked for the same address once a
/// frame until it says something other than [`Reached::Waiting`], and must
/// not hold the frame up.
pub type Reach = Box<dyn FnMut(&str) -> Reached + Send>;

/// What is known of one server.
enum State {
    /// A connection to it is being made.
    Reaching,
    /// It cannot be reached; it is tried again after this long, in seconds.
    Down { why: String, again_in_s: f64 },
    /// It is connected.
    Up {
        net: Box<dyn NetPort>,
        /// How long ago it was asked, in seconds, or `None` before the
        /// connection is ready.
        asked_ago_s: Option<f64>,
        answered: bool,
        /// What it last said, and how long it took to, in seconds.
        about: Option<(About, f64)>,
    },
}

struct Listed {
    address: String,
    state: State,
}

/// The servers a player may choose from, with what each says of itself.
pub struct ServerBoard {
    servers: Vec<Listed>,
    reach: Reach,
}

impl ServerBoard {
    /// A board of the servers at these addresses, the first nine of them,
    /// reached with `reach`.
    pub fn new(addresses: Vec<String>, reach: Reach) -> Self {
        Self {
            servers: addresses
                .into_iter()
                .take(MAX_SERVERS)
                .map(|address| Listed {
                    address,
                    state: State::Reaching,
                })
                .collect(),
            reach,
        }
    }

    /// Asks the servers about themselves and hears their answers. Called
    /// once a frame, `elapsed_s` seconds after the last time.
    pub fn poll(&mut self, elapsed_s: f64) {
        for server in &mut self.servers {
            let next = match &mut server.state {
                State::Reaching => match (self.reach)(&server.address) {
                    Reached::Waiting => None,
                    Reached::Here(net) => Some(State::Up {
                        net,
                        asked_ago_s: None,
                        answered: false,
                        about: None,
                    }),
                    Reached::Down(why) => Some(State::Down {
                        why,
                        again_in_s: RETRY_AFTER_S,
                    }),
                },
                State::Down { again_in_s, .. } => {
                    *again_in_s -= elapsed_s;
                    (*again_in_s <= 0.0).then_some(State::Reaching)
                }
                State::Up {
                    net,
                    asked_ago_s,
                    answered,
                    about,
                } => {
                    if let Some(ago) = asked_ago_s {
                        *ago += elapsed_s;
                    }
                    let mut ended = None;
                    let mut ask = asked_ago_s.is_some_and(|ago| ago >= ASK_EVERY_S);
                    for event in net.poll() {
                        match event {
                            NetEvent::Connected(_) => ask = true,
                            NetEvent::Disconnected(_, why) => ended = Some(why),
                            NetEvent::Message { bytes, .. } => {
                                if message_kind(&bytes) == Some(MessageKind::About)
                                    && let Ok(said) = About::decode(&bytes)
                                {
                                    *about = Some((said, asked_ago_s.unwrap_or(0.0)));
                                    *answered = true;
                                }
                            }
                        }
                    }
                    if ask {
                        let _ = net.broadcast(Delivery::ReliableOrdered, Ask.encode());
                        *asked_ago_s = Some(0.0);
                        *answered = false;
                    }
                    ended.map(|why| State::Down {
                        why,
                        again_in_s: RETRY_AFTER_S,
                    })
                }
            };
            if let Some(next) = next {
                server.state = next;
            }
        }
    }

    /// The board as lines to show, the servers numbered from 1.
    pub fn lines(&self) -> Vec<String> {
        if self.servers.is_empty() {
            return vec!["There are no servers on the list.".to_owned()];
        }
        let mut lines = vec!["Choose a server by its number:".to_owned()];
        for (index, server) in self.servers.iter().enumerate() {
            let says = match &server.state {
                State::Reaching => "...".to_owned(),
                State::Down { why, .. } => format!("cannot be reached: {why}"),
                State::Up {
                    asked_ago_s,
                    answered,
                    about,
                    ..
                } => match about {
                    _ if !answered && asked_ago_s.is_some_and(|ago| ago > ANSWER_WITHIN_S) => {
                        "does not answer".to_owned()
                    }
                    None => "...".to_owned(),
                    Some((about, _)) if about.play_version != PLAY_FORMAT_VERSION => {
                        format!("{}, another version of the game", about.name)
                    }
                    Some((about, took_s)) => format!(
                        "{}, {} of {} players, {:.0} ms{}",
                        about.name,
                        about.players,
                        about.max_players,
                        took_s * 1000.0,
                        if about.by_invitation {
                            ", by invitation"
                        } else {
                            ""
                        }
                    ),
                },
            };
            // An invitation is not for everybody who sees the screen.
            let address = server.address.split('?').next().unwrap_or_default();
            lines.push(format!("{} {address}: {says}", index + 1));
        }
        lines
    }

    /// The address of the server with a number, counted from 1, if it can
    /// be joined: it has answered, speaks this version and is not full.
    pub fn choose(&self, number: usize) -> Option<&str> {
        let server = self.servers.get(number.checked_sub(1)?)?;
        match &server.state {
            State::Up {
                about: Some((about, _)),
                ..
            } if about.play_version == PLAY_FORMAT_VERSION && about.players < about.max_players => {
                Some(&server.address)
            }
            _ => None,
        }
    }

    /// Lets go of every connection, when a server has been joined. The
    /// servers are reached again the next time the board is polled.
    pub fn rest(&mut self) {
        for server in &mut self.servers {
            server.state = State::Reaching;
        }
    }
}
