# 2002: Towering clouds are pictures painted in the game

Date: 2027-01-02. Status: accepted.

## Context

All clouds lay in flat layers. Thunder came from a grey sky, and nothing heaped up over the land of a
summer afternoon. Clouds worked out along each line of sight cost more than a browser has.

## Decision

- Where clouds heap up follows from the weather, the sun and how far inland a place is (`Weather::heaping`),
  and which stand there from the place and the clock (`towers_near`): small ones inland on warm
  afternoons, a few towers over the mountains when it is hot, and towers wherever it thunders or pours.
- Each is one flat piece that faces the eye, 6 to 48 km off, with a picture of its own of 176 by 176 dots. The
  picture is painted from some 1,900 balls with light from where the sun is, shade between them, a flat
  foot, and a flat top on a tower.
- It is painted 150 balls a frame and shown when all are in it. One is painted anew when it has grown by
  6 percent, or the light on it has turned by 7 degrees.
- A flash of lightning lights the towers from within.
- Under a whole cover of cloud none is drawn.

## Consequences

At most 14 pictures of 124 kB each are held. From close by, or from above 1,100 m, the flatness would show,
so they are not drawn there, and one cannot fly through them.
