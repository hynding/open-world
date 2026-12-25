# 0130: What can be held, worn, thrown and fired is in the catalogue

Date: 2026-12-25. Status: accepted.

## Context

The plan asks for many tools, worn gear and ranged equipment. Each could be
code of its own, which would mean a change to the simulation for every item.

## Decision

- An item in the catalogue may say how it looks, that it is held, where it is
  worn and what share of a blow it guards against, what a swing with it is
  like, how it flies and what it does to whoever it hits, and what it fires.
- The strike control (R) uses whatever is in the hand: it swings a bat, throws
  a ball where the player looks, or fires a slingshot. No new keys are needed.
- One thing is held and one is worn in each of three places. What is worn on
  the body is shown as the figure's own colour.
- Nothing here is a real weapon and all names are made up. A blow with a bar
  hurts as a blow does, by the `strike` rules: nobody bleeds and nobody dies.
- Small things are sold by the pack. A shop buys back only what it deals in.
- A list in a panel shows seven things a page: 8 turns the page and 9 turns
  buying into selling, or using into putting down.

## Consequences

- A new bat, helmet or launcher is a few lines of text in a catalogue.
- What is in use is kept in saves and handed over between servers.
- What is carried does not slow anyone down yet.
