//! The whole application as a host sees it: one call per frame.

use crate::{Client, ClientPorts, Server, ServerPorts};
use ow_null::LoopbackNet;
use ow_port_platform::{FrameControl, FrameHandler};
use ow_time::FixedStep;

/// A server half, a client half, or both, driven by real elapsed time.
pub struct Simulation {
    server: Option<Server>,
    client: Option<Client>,
    fixed_step: FixedStep,
}

impl Simulation {
    /// Single player: a server and a client in one process, joined by an
    /// in-process loopback connection. Whatever network adapters the two port
    /// sets carried are replaced.
    pub fn single_player(
        mut server_ports: ServerPorts,
        mut client_ports: ClientPorts,
        tick_rate_hz: f64,
    ) -> Self {
        let (server_net, client_net) = LoopbackNet::pair();
        server_ports.net = Box::new(server_net);
        client_ports.net = Box::new(client_net);
        let server = Server::new(server_ports, tick_rate_hz);
        let fixed_step = FixedStep::new(server.clock().step_seconds());
        Self {
            server: Some(server),
            client: Some(Client::new(client_ports)),
            fixed_step,
        }
    }

    /// A dedicated server with no client half.
    pub fn dedicated_server(server_ports: ServerPorts, tick_rate_hz: f64) -> Self {
        let server = Server::new(server_ports, tick_rate_hz);
        let fixed_step = FixedStep::new(server.clock().step_seconds());
        Self {
            server: Some(server),
            client: None,
            fixed_step,
        }
    }

    /// A client connected to a server elsewhere through its network port.
    pub fn remote_client(client_ports: ClientPorts) -> Self {
        Self {
            server: None,
            client: Some(Client::new(client_ports)),
            fixed_step: FixedStep::new(1.0 / 60.0),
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

    /// Advances by `elapsed_seconds` of real time: as many fixed server ticks
    /// as are due, then one client frame.
    pub fn advance(&mut self, elapsed_seconds: f64) -> FrameControl {
        let ticks = self.fixed_step.update(elapsed_seconds);
        if let Some(server) = &mut self.server {
            for _ in 0..ticks {
                server.tick();
            }
        }
        if let Some(client) = &mut self.client {
            client.frame(elapsed_seconds);
            if client.exit_requested() {
                return FrameControl::Exit;
            }
        }
        FrameControl::Continue
    }
}

impl FrameHandler for Simulation {
    fn frame(&mut self, elapsed_seconds: f64) -> FrameControl {
        self.advance(elapsed_seconds)
    }
}
