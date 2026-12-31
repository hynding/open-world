# 1000: Buttons under the thumbs and words on the screen make room for each other

Date: 2026-12-31. Status: accepted.

## Context

Played at the size of a phone, the buttons for touch lay over the bars of health and breath and
over the names of those who made the map, which licences ask to be readable. The menu button
lay over the small map. A long place name was cut off at the side of a narrow window.

A quick swipe that began and ended between two frames did not turn the view at all. A phone with
slow frames has many of those.

## Decision

- The buttons at the top stand in rows beside the small map and never over it.
- The buttons for the thumbs stand above the credits as far as the height of the window allows.
  The client says each frame how much the credits take.
- Bars and words in the lower middle go beside the buttons where there is room, and above them
  where there is none. `Hud::clear_buttons` does it; it looks at where buttons are, so that
  the layout for the left hand is the same rule.
- What a finger did before it was lifted counts in the frame that hears of it, even when that
  frame hears of the touch for the first time.

## Consequences

- Something new in the lower middle of the screen is cleared of the buttons without being
  asked, as long as it is in the list of widgets by then.
- What the player is told at the top goes beside the money, and smaller, where a phone held
  upright has no room for it beside the time.
- In a very low window there is no room for the buttons and the credits, and the lowest
  buttons then lie over part of the credits.
