# 1524: A boat's trim and the school holidays are worked out on both sides

Status: accepted
Date: 2027-01-01

## Context

A motor boat had no trim, and a summer without school looked like any other time of the year but for
the missing school run.

## Decision

- `Boat` keeps how its engine is tilted. Space and C, which did nothing at the helm, tilt it. With
  none a boat goes as it did. A little over halfway up it is fastest and turns wide; further up the
  bow bounces; with the bow down it turns hard and goes slower. Both the server and the client's own
  lead step the same boat from the same keys, as they do with an aeroplane's throttle, so no message
  carries the trim. It is level again for whoever takes the helm next.
- The bow also rears up by itself on the way onto the plane.
- `ow_traffic::is_school_holiday` has the calendar. Roads have less of a morning rush then and more
  traffic at midday, and beaches are nearly as full on working days as at the weekend. The rule
  `school.holidays` has holidays all year or none, on the roads; who lies on the beach is drawn by
  clients, which go by the calendar alone.

## Consequences

- No format changed.
- No child is shown, as before.
- Hot air over grills and food trucks goes by the heat haze that fires have; burning things come
  first where there are more than can be drawn.
