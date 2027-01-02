# 1092: Whoever sits in the cab drives, and the rails still guide

Date: 2026-12-31. Status: accepted.

## Context

Trains should be driven as well as ridden, with the keys and buttons there are, by a new player.

## Decision

- Driving is a kind of riding: `BusSeat` says whether its player drives. Getting in and out, being
  carried, being left behind and handing over to another server are the same for both.
- W and S are the throttle and the brakes, A and D set the points ahead, Space sounds the horn, Q
  changes ends when the train stands, E gets out. The controls of a car on a gamepad or a phone do
  the same.
- The train is still held to the speed of the bends, stops short of another train and at the end
  of the track. It is not stopped for people or cars: the driver has to look.
- Freight trains can be driven too, and boarded while they go no faster than a walk.
- When the driver leaves, the train stands for half a minute and goes on by itself.
- `PlayerActivity::DrivingTrain` says it to the others and to the controls.

## Consequences

- A train cannot be derailed or driven into another.
- One player drives; others ride along as passengers.
