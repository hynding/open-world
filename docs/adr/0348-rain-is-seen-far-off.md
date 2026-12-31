# 0348. Rain is seen far off

Date: 2026-12-30. Status: replaced by 0940.

## Context

Changes of the weather cross the region like fronts, but nobody could see one coming: the sky
looked the same all the way to the horizon until it rained.

## Decision

- `WeatherModel::far_rain` gives the rain 9, 16 and 26 km toward where the weather comes from
  and as far toward where it goes. It is what the model says of those places, so rain that is
  seen comes, and does so when it should.
- Each player is told of it with their weather (play messages 96).
- Where it rains harder than nearer by, the client hangs a slanting grey curtain in shafts
  under the clouds, across the way the weather comes. All of them are one mesh, made anew when
  the rain, the light or the place has changed.

## Consequences

- Under `weather.place_scale` 0, or a weather that is held, there is nothing to see.
- Keepsakes of a moment do not hold it.
- Above the clouds, and for the globe seen from far off, none is drawn.
