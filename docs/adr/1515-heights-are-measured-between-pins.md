# 1515: Heights are measured between pins

Status: accepted
Date: 2027-01-01

## Context

Pins told how far apart they are and not what lies between.

## Decision

- **`P` in the globe and the map**, and "Pins and heights" in the game's menu, draw the heights along
  the way from pin to pin: lowest and highest ground, all that is climbed and gone down, the
  steepest slope, and the tallest building if buildings are counted.
- `K` puts a pin in the **middle of the view** in the globe and the map, so that no mouse is needed.
- Heights are read from the **tiles that are loaded**, and read again as finer ones come. Where there
  are none a gap is left, and it is not guessed.
- The way is read at 240 places, however long it is, and what is climbed is the sum between them.
- On a phone only the picture and what is climbed are shown; the list has the rest.

## Consequences

- From high up the heights are as coarse as the tiles are. Going nearer makes them finer.
- Water is measured at the floor of it where the tile has one.
