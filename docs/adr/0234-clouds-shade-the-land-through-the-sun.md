# 0234: Clouds shade the land through the sun's own light

Date: 2026-12-27. Status: accepted.

## Context

Clouds were drawn overhead but threw no shade: the weather dimmed the sun by the same
share everywhere. The feature list asks for shadows of clouds.

## Decision

- A directional light may shine through a picture (`LightMask` on `LightDesc`): its red is
  the share of the light that comes through. A renderer says whether it can show one
  (`RenderCapabilities::light_masks`); one that cannot ignores it.
- The picture is the pattern of the clouds as the sun sees it, over 14 km around the
  place where the eye's ray to the sun meets the clouds. It is made on the processor, moves
  with the wind, and is made again when the clouds, the sun or the eye have moved enough.
- With the picture the sun keeps its full strength between the clouds. The average over the
  land stays near what the weather says: a lone cloud stops 65% of the sunlight, a full
  cover 95%. The eye opens somewhat in the shade.
- Where the renderer cannot do it, all of the sunlight dims while a cloud stands between
  the sun and the eye.
- A sun less than 7 degrees up throws no shadows of clouds.

## Consequences

- Bevy shows the picture on native graphics. Browsers cannot yet, and get the plain dimming.
- Toward the edge of the picture the shade turns into the average, so no seam shows.
- The shadows are not known to the server: no rule of play depends on them.
