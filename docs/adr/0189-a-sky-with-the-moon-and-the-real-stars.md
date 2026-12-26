# 0189: A sky with the moon and the real stars

Date: 2026-12-26. Status: accepted.

## Context

The sky was one flat colour with clouds in it. The sun gave light from its true
place but was not to be seen, and nights had neither moon nor stars. The catalogue
has owed both since phase 1 (SKY-02, SKY-03).

## Decision

- `ow-sky` works out where the moon, Venus, Mars, Jupiter and Saturn are and how
  bright, from short published series. They are right to well under half a degree
  for the decades around the present, and the moon's phase follows from them.
- The 169 brightest named stars are in the code with their places, brightness and
  colour, moved on for the slow turn of the Earth's axis. 2,600 faint ones are made
  up from a fixed seed, thicker along the Milky Way, and are seen only from high up
  or out of the city's glow.
- A sphere round the eye carries the colour of the sky: pale along the horizon, deep
  overhead, and red round a low sun. It is drawn anew only when the light has
  changed enough to see.
- From above the air a thin band along the edge of the Earth stands for it, blue
  where the sun is up there, red where it is setting, and dark by night.
- All of it is drawn just inside the far plane, and materials gain `beyond_fog`,
  because the haze that hides distant hills must not hide the moon.
- The one directional light is the sun by day and the moon by night, so that a full
  moon lights the ground and throws faint shadows without a second light to pay for.
- How many stars are seen follows from the brightness of the sky, the moon, the cloud
  and the height, as it does in a city.

## Consequences

- Every render adapter must honour `beyond_fog`.
- Tides, grunion runs and eclipses can now be reckoned from the moon. None are yet.
- There is no scattering computed: the colours are a fit to how the sky looks.
