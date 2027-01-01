# 1334: A phone has no signal under the ground or in a storm

Date: 2027-01-01. Status: accepted.

## Context

Phones lost their signal only after an earthquake or a long power cut.

## Decision

- **Whether a phone has a signal is asked of a player and not of the town**: there is none in a
  drain, a cave or a tunnel.
- **Gusts of 24 m/s take the masts down** until 75 seconds after the last of them.
- **Once in about four hours of play the network fails for two and a half minutes** for no reason.
  When follows from the number of the session, never in its first 55 minutes, so a replay
  has it too.

## Consequences

- Code that wants to know asks `PlayServer::has_signal(player)`, never the masts.
- Rules `signal.*`; `signal.can_fail = 0` has phones always work.

## Left out

Masts one sees, can climb or break, and places with a poor signal.
