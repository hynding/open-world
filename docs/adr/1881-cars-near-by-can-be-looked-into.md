# 1881: Cars near by can be looked into

Date: 2027-01-02. Status: accepted.

## Context

The windows of cars were dark panels, and traffic drove without anybody in it.

## Decision

- Within 45 m of the player a saloon, hatchback, estate, pickup, electric or sports car, and a police car,
  is drawn with clear panes, seats, a dashboard, a wheel to steer by and rounder wheels with spokes
  (`Fineness::Whole`). Farther off it is the mesh it was.
- The panes are cut out of the finished mesh by their colour (`take_panes`), after dents and cracks, and
  are drawn as an instance of their own. Nothing that makes or breaks a car needs to know.
- Somebody sits at the wheel of a car that went within the last minute and a half, and of the one the player
  drives, unless the scene is looked at from within it. They are one of twelve people, by the car's number.
- Under the windows lies a dark deck instead of a hollow body.
- Vans, trucks and everything larger keep dark glass.

## Consequences

Each car near by is two instances, three with a driver, and its mesh is larger by 1,600 triangles at most. A
browser holds them only for the kinds and paints that came near. At the lowest quality nothing of this is
drawn.
