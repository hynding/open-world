# 0152: Players own houses

Date: 2026-12-25. Status: accepted.

## Decision

- **Every house with a front door of its own is for sale.** The door is the
  one that is drawn, given by `house_doors` from the same arithmetic. Blocks
  of flats and buildings with a shop are not for sale.
- **It costs by its floor, at least 400 dollars** (`property.*`): a price a
  player can earn, not one from life. Selling gives back four fifths.
- **At their own door a player rests**, which puts right what hurts, puts
  things away and takes them out, up to 400 kg.
- **A car left within 30 m of its owner's door stays there** instead of being
  taken away when everyone is far off.
- **A house is known by where its door is**, not by its number in a tile. It
  goes with its owner in saved games and between servers.
- Nobody buys a house that someone in the session owns, or someone who left
  a short while ago.

## Consequences

- Nobody went inside at first. They do since [0159](0159-players-walk-into-their-houses.md).
- Someone who leaves a server for good, without a saved game, leaves their
  house with what they carried.
- Only the first car of a session was saved, until
  [0156](0156-people-sit-and-every-car-is-kept.md).
- If the map's outlines change in newer tiles a house may lose its door. It is
  still in the save, but there is no step to use it from.
- What the catalogue no longer knows stays in the house.
