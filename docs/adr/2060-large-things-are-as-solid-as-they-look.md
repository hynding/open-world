# 2060: Large things outdoors are as solid as they look

Date: 2027-01-02. Status: accepted. Builds on 1971 and 1980.

## Context

Everything that stands along a street, in a yard or on a dock was a round post of at most 0.45 m radius that
gave way at 70 kg. That suited a sign. A player could walk into a container, and a car drove through a tank.
There are 890 kinds of such things and more with every library, so shapes drawn by hand would fall behind.

## Decision

- **The shape comes from the model.** `Prop::bulks` lays a model in a grid of small cells, closes gaps too
  narrow for a leg, fills what is shut in, and covers the rest with at most 14 upright boxes. Room that
  somebody could stand in, such as that between the legs of a hoist, stays open. Leaves and wires are not
  solid. A new model needs nothing more.
- **What is large** is at least 0.7 m long or wide and weighs at least 16 kg. Anything else stays a post.
  What is lower than 9 cm lies flat: feet and wheels go over it.
- **Everybody meets the same boxes**: people, loose bodies, animals, shots and thrown things through the
  engine of physics, cars by the sides of the boxes, which also say which way a blow pushes. People can stand
  on a thing, climb it and take cover behind it. Officers, witnesses and cameras do not see through it.
- **Weight counts.** What must give way is two fifths of the weight up to 70 kg, and a fifth of all that is
  over 500 kg. So a car still goes through a bus shelter, and not through a tank.
- **By hand**: as in 1971 up to 90 kg, and with a sledgehammer anything, in more blows the heavier it is. What
  is thrown hard enough counts as a blow.
- What was large and has fallen keeps its shape and its body where it lies, so it can be pushed.
- **One shape a tick.** Working a shape out takes one to six milliseconds the first time. The server does it
  for one kind a tick, and a thing is put up once its shape is known. Nothing is put up round a player or a car.

## Consequences

- People on foot who are not players have no bodies. They go round large things; see 2061.
- A model with more than 14 parts that stand apart is solid at the larger of them.
- A round or slanting thing is solid in steps.
