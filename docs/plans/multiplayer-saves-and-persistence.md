# Open World Earth: multiplayer, saves and persistence
_Mirrored from the plan document at https://claude.ai/artifact/YCtQYub4qUTpJn23tkFX7W on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

The simulation always runs as a server and a client, even for one player on one machine, so multiplayer and saved worlds use the code path that single player already exercises. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Ways to play

| Mode | Description | Phase |
| --- | --- | --- |
| Solo, offline | Server and client in one process; position and settings are kept from phase 3, and full saves arrive in phase 5 | 3 |
| Private session | A host or dedicated server for invited players | 6 |
| Public server | A dedicated headless server, native and browser clients together | 6 |
| Large shared world | Several servers each running part of the map, with players handed between them | 7 |

## Networking features

| Feature | Sub-features | Phase |
| --- | --- | --- |
| Authority | The server decides outcomes; clients send intents | 0 |
| Prediction | The client moves its own character and vehicle at once and corrects when the server disagrees | 6 |
| Smoothing | Other players and objects are shown slightly in the past, blended between updates | 6 |
| Lag compensation | The server rewinds to what a player saw when judging fast interactions | 6 |
| Interest management | Each client receives only what is near it, using the streaming cells | 6 |
| Priority and bandwidth | Updates ranked by distance, size and relevance within a data budget | 6 |
| Physics sync | Vehicles and loose objects by state; destruction by event and seed | 6 |
| Shared world functions | Ocean, weather, flocks and time computed locally from shared seeds and the server clock | 6 |
| Transports | UDP natively, WebTransport in browsers, WebSocket as a fallback | 6 |
| Clock sync | A shared simulation clock with drift correction | 6 |
| Sessions | Join, leave, reconnect, invitations, server browser | 6 |
| Communication | Text chat, positioned voice, quick signals, with mute and block | 6 |
| Fair play | The server validates movement and actions; rate limits; reports | 6 |
| Administration | Kick, ban, roles, rule set control, server console | 6 |
| Accounts | A port with adapters for none, a platform account, or a custom service | 6 |

## Persistence features

| Feature | Sub-features | Phase |
| --- | --- | --- |
| World changes | Each cell stores only its differences from the base tiles: damage, moved objects, marks, states | 5 |
| Player state | Position, appearance, belongings, vehicles, money, reputation, progress | 5 |
| People and animals | Persistent individuals with memory; populations as numbers | 5 |
| Event log | The record that drives replays and resuming events in progress | 4 |
| Save slots and autosave | Manual and automatic saves, with safe writes and rolling backups | 5 |
| Versioning | Every save names its format and content versions; migrations upgrade old saves | 5 |
| Storage | Disk natively, browser storage on the web, a database on servers, cloud saves through a port | 5 |
| Reset rules | What returns to normal over time, such as debris and parked cars, and what never does | 5 |

## Scale targets

Proposed: 8 players per session at the phase 6 gate, 32 after tuning, and 100 or more per server region in phase 7.

## Design

- **One simulation, two roles.** Core systems are written once and tagged as server, client or both.
- **Network port.** The core describes what to replicate and with what priority. The lightyear adapter does the transport, prediction and interpolation.
- **Determinism where it pays.** Fixed time step and seeded functions keep shared effects identical without sending them.
- **Small saves.** Because only differences are stored, an untouched world costs nothing to save.
- **Reference.** The prediction and correction approach follows the model described in the [Overwatch gameplay architecture and netcode talk](https://gdcvault.com/play/1024001).

## Edge cases

- A player who disconnects while driving leaves the vehicle coasting to a stop, and can reconnect into it for a short time.
- A player who joins during a collapse receives the current state, not a replay.
- Clients and server compare state checksums, and a client that drifts is resynchronised.
- A crash during saving cannot corrupt the previous save, because writes go to a new file first.
- Native and browser players must see identical physics outcomes for shared objects, so the server’s result always wins.
- A client with a different rule set or mod list is told what to load before joining.
- Packet loss and high delay degrade smoothness first, never correctness.
- Players interfering with each other is governed by server settings such as collision between players and protected areas.

## Decisions

- **World copies.** Each server has its own persistent world, and each solo player has their own. One world shared by everyone is the phase 7 large shared world, as an option.
- **Who runs servers.** Both. The dedicated server is a program anyone can run, and the project can host official servers later.
- **Accounts.** None required at first: a display name and a private token stored on the device identify a player to a server. Platform accounts plug into the accounts port later.
