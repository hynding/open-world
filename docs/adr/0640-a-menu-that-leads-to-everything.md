# 0640: A menu leads to everything

Status: accepted. Builds on 0185.
Date: 2026-12-30

## Context

Each feature came with a key of its own, 27 of them, and most can only be learned from the
settings' list of keys. A gamepad had no button for the phone, the challenges, friends or the way out
of the world. A touch screen had a button for each, in three rows on a phone. Escape, which
opens a menu in every other game, closed the whole game at once.

## Decision

- Escape opens the menu, and so do Start on a gamepad and a "Menu" button on a touch screen,
  which takes the place of those for photos, settings, friends and the way out. The settings
  are in it, and O still opens them by itself.
- Its lines press keys. What is chosen is done in the next frame as if the player had used the
  key for it (`ClientContext::press_for_them`), so that nothing has a second way of working.
  Each line names the key, as this player has it.
- Leaving the game is a line on the second page. In a browser it is not there: there the page
  is closed.
- From outside the world the same keys open a menu of what can be done there.

## Consequences

- A new feature with a key needs one line in `Menu::ways` and has every device at once.
- Whoever closed the game with Escape now needs three keys: Escape, 9 and the line's number.
- The menu is a page of `Menu`, so a list of the client's own still has one owner.
