# 1700: A launcher hangs balloons and thrusters on things

Date: 2027-01-01. Status: accepted.

## Context

The line launcher ties two things together and winds them in. Open-world games that are loved for
play with physics also let a player lift things and drive them along.

## Decision

- **The launcher shoots one of three**: lines, lift balloons or gas thrusters. R hangs the chosen one
  where the player looks, Q fills the balloons or fires the thrusters, and C with R lets them go. C
  with Q opens a list, chosen from by digits as every list is, so that it works by keyboard, mouse,
  gamepad and touch without a new control and without a new field in what a player sends.
- **From a seat** the same Q and the same list work on what the player has hung out, so a car can be
  driven off a pier and carried up. The launcher need not be in the hand.
- **What they hang on stays the body it was.** Each gives its push to the physics where it is made
  fast, and their arithmetic is in `ow_character::lifter`. A balloon lifts no more than it takes to
  rise at `lifters.rises_m_s`, thins out toward `lifters.ceiling_m`, and lifts by the air and the
  gravity there is: on a world without air it hangs limp. A thruster stops pushing near
  `lifters.thrust_m_s`, burns its gas and fills again by itself.
- **Thrusters fire** at once, after a while or when what they hang on is knocked. Each player sets
  that, the two strengths, and points the thrusters where they look.
- **Cars and loose things only.** Boats, aircraft, animals and people are moved by reckonings of their
  own and not by the physics, so a push does nothing there, and the launcher says so.
- **A car nobody drives is let off its brake** while something lifts or pushes it, as one in tow is.
- Something thrown that flies through a balloon bursts it. All are gone with their owner, and none
  are kept in a saved game.

## Consequences

- Play messages change their version: three figures are new.
- A balloon as strong as a real one would be as large as a house. Its strength is a value of play.
- With an adapter in which nothing collides there is nothing to hang them on.
