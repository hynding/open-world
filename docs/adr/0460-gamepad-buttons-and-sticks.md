# 0460: A player chooses what each gamepad button and stick does

Date: 2026-12-29. Status: accepted. Builds on 0185.

## Context

Keys could be chosen, gamepad buttons could not. Somebody who cannot reach a trigger, has a
gamepad made for one hand, or one whose sticks no longer lie in the middle could not play
with it. On a touch screen the stick was always under the left thumb.

## Decision

- **A button is given the work of another, and the two change places**, so that no work is
  ever without a button. The start button alone keeps its work: it opens the way out.
- **The change is made where buttons are read.** All that asks "is the button to jump down"
  goes on asking for the usual one. Prompts name the button the player chose.
- **How far a stick may lie from its middle and be at rest is a setting**, 5 to 50 percent,
  and the sticks can change places. With the sides set to turn the player, a stick does too.
- **A left-handed touch screen is the usual one in a mirror**, for where buttons are drawn
  and for where a finger is felt alike.
- They are on a page of their own, "Gamepad and touch screen", under Controls, and are kept
  with the other settings as text.

## Consequences

- Real buttons are asked for in one place only, while the player is choosing one.
- Wheels and flight sticks keep their own page (0306).
