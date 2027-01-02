# 1462: Players tell of other players

Date: 2027-01-01. Status: accepted.

## Context

Players could mute and block each other, and moderators could put somebody out, but a moderator
who was not there never learned what had happened.

## Decision

- **`/report NAME REASON`, or a choice in the list of friends, makes a report**: who told of whom
  and why, when, where they were, and the last five things they said that whoever told could hear.
  What was said in a group goes along only if both are in it.
- **Whoever left within a quarter of an hour can still be told of.**
- **Moderators who are there are told at once.** `/reports` lists what is open and `/settle NUMBER`
  puts one away. Whoever runs the server types `reports` and `settle NUMBER`.
- **The one who is told of is not told.** One player makes five reports in ten minutes at most, and
  one of the same player.
- The list is a text file that the host keeps, as it does the banned. It holds 500 reports.
- **The host gives the time of day** (`WallClock`), since nothing in the core reads a clock.

## Consequences

- Nothing happens by itself to somebody who is told of. A person decides.
- What is said aloud is not kept, and so never part of a report.
- The file holds private numbers of devices, and is to be treated as the list of the banned is.
