# What a player can do, and where the game tells them

The full list is [the handbook of the game](../crates/runtime/ow-runtime/src/handbook.text). This
page says where a player comes across it, so that something new is told once, in the right place.

| Where | What it is for | File in `ow-runtime/src` |
| --- | --- | --- |
| First steps | The fourteen things everybody needs, done by doing them | `first_steps.rs` |
| A hint | The controls for what one is at, once, the first time | `doable.rs` |
| A prompt | What the thing in front of the player is for | where the thing is played |
| H, "What you can do here" | The controls that are of use at this moment, on one or two pages | `doable.rs` |
| "How to play" | Everything, by theme | `handbook.text` |
| "Things to do" | Places to go, by kind, and what is on | `earth/welcome.rs` |
| "Find a place", T | Places, kinds of places and topics by name | `earth/seek.rs` |
| The map, M | Where the things to do are | `earth/to_do_map.rs` |
| The phone, N | Weather, cabs, messages, jobs, help | `play/server/phone.rs` |

## Something new to do

1. Its line in `handbook.text`, with other words for it after `?`, and both books of phrases.
2. A line in `doable.rs` only if it has a control of its own that is used often.
3. A place to go to: an outing with its kind, given by whoever puts the world together.
4. No hint of its own, unless nobody could guess the control from the prompt.

A list shows at most nine choices and twelve lines: that is what a phone holds.
