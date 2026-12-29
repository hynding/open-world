# 0185: Settings belong to the player and are lists

Date: 2026-12-26. Status: accepted.

## Context

The plan asks for remappable keys, larger text, contrast, a still camera,
captions and volumes, kept between sessions (UIX-06). Volumes and
captions could only be given on the command line, and keys not at all.

## Decision

- O opens the settings, or Start on a gamepad and "Set" on a touch screen. They
  are drawn and chosen from like every other list in the game, so every device
  can already use them.
- `Settings` live in the client. The server never hears of them, and no message
  or save changes. The world waits while they are open where photo mode would
  make it wait (0184), and otherwise the player stands with nothing pressed.
- A key that a player moves is turned into the usual one where devices are read,
  before anything else sees it. What was on the new key moves to the old one, so
  no action is ever without a key. Escape and the digits keep their meaning, and
  while something is typed keys are only letters. Prompts name the player's keys.
- Text grows up to twice its size, and never beyond what leaves ten lines of a
  list on the screen; a low window is laid out like a phone's. The interface grows from its corners; names that belong to
  places keep their size.
- `UiFrame::backing` is the ground to draw behind text. An adapter that cannot
  draw one may leave it out. `UiFrame::enlarged` says how much larger to draw
  what has no size of its own, such as bars.
- They are kept as `settings.txt` through a `StoragePort`: a name and a value to a
  line. Lines that mean nothing are passed over, so older and newer versions can
  read each other's. What a session is started with goes before what was kept.

## Consequences

- A new setting needs a field, a line in the text and a line in a list.
- Buttons of a gamepad could not be moved (since 0460 they can), and there are no presets to share.
- Menus are not read aloud, and text does not grow in the names on the map.
