# 1451: What goes on beside the scenes stands in lines of its own

Date: 2027-01-01. Status: accepted. Builds on 0600.

## Context

A mission could only do something as a scene was left. A storm that comes up
while the player looks for somebody, or a person who must not be harmed from
beginning to end, needed a way out in every scene or a script.

## Decision

- **`when GOAL` stands beside the scenes.** It comes about once, whatever scene
  the player is at, as soon as its goal is reached and what it needs is noted.
  The goals are those a scene can have, without talks.
- **`when wait SECONDS` counts from the moment the mission was taken on**, so a
  row of them is a timeline. There is no second clock and no list of times.
- **A mission can change the sky and the ground**: `do weather`, `do hour`,
  `do event` and `do tell`. An event is one that the world has of its own
  accord, asked for near the player and with its strength where it has one.
  Buildings on fire are not among them.
- **The weather is given back.** What the sky was before the first change is
  remembered, and let go of when nobody is on a mission that holds it.
- **One with a `then` leads somewhere**, so it is a way out of every scene.
  When a mission is looked over, such a way counts from each of them.

## Consequences

- A mission taken up again from a later scene has the weather, the hour and the
  whereabouts of people that it would have had, and is not told again or paid
  again for what is past.
- Play messages are at version 120, as the news of a mission that is over goes
  to whoever made it.
