# 1242: Flowers are picked from what is drawn

Date: 2026-12-31. Status: accepted.

## Context

Beds before houses and the hills flower by season (0720, and the plants of the hills). Oranges and
lemons were picked, flowers were not.

## Decision

- **What is offered is what is drawn.** `ow_built::blossoms` lists the plants of a garden that are
  in flower on a day by the same rules that make their mesh, and wild plants are asked how far
  they are in flower. Six kinds grow in gardens and four in the wild: poppy, mustard, sand verbena
  and brittlebush.
- **A plant gives three flowers a day**, by the rule `refresh.flowers`. The picture of it does not
  change. What was picked is forgotten with the session.
- **A flower is an item** that is held in the hand, handed on and dropped, and that no shop buys.
- **It can be given to somebody of the town**, from the panel one talks to them with. They thank
  for it, and think better of whoever gave it, as after any kindness.
- **By day somebody kneels at one house in eight and cuts flowers.** They have a word for a player
  who picks theirs, and do nothing about it.

## Consequences

- The server lists wild herbs near a player as well as shrubs. It keeps apart those that are
  picked, so the ones a car runs into are still only the shrubs.

## Left out

Bunches and vases, flowers that wilt in the bag, bushes that look picked, and flowers sent as an
order.
