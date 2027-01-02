# 0182: Gamepads and touch screens press keys

Date: 2026-12-26. Status: accepted.

## Context

The plan has gamepads from phase 3 and full play by touch in phase 7. The input
port had gamepad events that nobody read, and nothing for fingers.

## Decision

- The input port says what fingers do: which one, where, and whether it came,
  moved or left. The adapters pass on what the device says and decide nothing.
- The client's `Devices` stands between the port and everything else. A button,
  or a button drawn on the screen, comes out as the key it stands for just then,
  so that whatever has a key works on every device with no code of its own.
  Which key that is depends on what is being done: a trigger strikes on foot,
  drives a car and lifts a helicopter.
- Sticks and drags are finer than keys. They come out as `Steering`, which the
  player's controls and the free camera add to what the keys ask for.
- A button stays the key it was pressed as until it is let go, so choosing from a
  list does not also jump when the list closes.
- Prompts are written with keys, by the server. The client says them again with
  the names of the buttons in use, and changes over as soon as another device is
  touched. An open list has a mark a gamepad moves, and its lines can be touched.
- On a touch screen a stick is wherever the left thumb lands, buttons for what is
  being done are under the right, and the rest of the screen looks around. The
  small map moves out of the way of them. Over the globe one finger pulls the
  ground, two turn the view, and a pinch goes up and down.

## Consequences

- The server and its messages know nothing of devices.
- A helicopter's stick leans and turns it, as the keys do, and the triggers climb
  and descend. The plan's table had the two sticks the other way about.
- There is no way yet to type a name or a message, or to choose other buttons,
  without a keyboard, and no rumble.
