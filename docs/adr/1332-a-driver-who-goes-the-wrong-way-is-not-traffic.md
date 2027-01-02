# 1332: A driver who goes the wrong way is a surprise and not traffic

Date: 2027-01-01. Status: accepted.

## Context

Everything in traffic relies on cars that go along their lane: following, lights, lanes that
are free. One that goes against it would need an exception in each.

## Decision

- **They are one of the surprises, moved along a line of their own** that is a lane read backwards.
  Traffic knows them as something in the way, whoever is hit by them as any oncoming car.
- **They notice when somebody comes toward them or is close by**, brake, need a moment, turn round
  where they are, and stand at the side until nobody is near.
- **Everybody near is told once**, and drivers who meet them honk.

## Consequences

- One-way streets are taken first; where there are none, a long lane of any street will do.
- Nobody chases them, and they never come to harm by themselves. Rules `wrong_way.*`.

## Left out

The police who stop them, and a crash of two cars in traffic because of them.
