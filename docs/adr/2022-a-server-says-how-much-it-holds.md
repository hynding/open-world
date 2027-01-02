# 2022: A server says how much it holds, and lets go of who has left

Status: accepted
Date: 2027-01-02

## Context

What is kept for each player, and never let go when they leave, does not show in a session of
minutes. On a server that runs for days with players who come and go it only grows.

## Decision

- **`play/server/weigh.rs` tells once a second how much there is of everything,** as gauges named
  `world.*`, with `server.ticks`, which says whether the server keeps up. A list that lives as long
  as the server gets a line there.
- **`play/server/forget.rs` lets go of a player who has left** wherever something is remembered by
  player. Whatever remembers players in a map of its own, and does not look who is still there,
  gets a line there.
- **No more than 64 cars that somebody drove and left stand about.** They were written down only
  once nobody was within 600 m, which on a busy server never happens: in two hours 61 became 138,
  and each keeps the trees round it solid. The town tows away those left the longest, out of
  sight, never one by its owner's home, and one with something in its boot last.
- What was taken from flower beds, trees and drawers is held for the day and two before it.

## Consequences

- Whirls, waterspouts, detectors and the things people do on occasions no longer keep everybody
  who ever came near them.
- The gauges cost some counting once a second and nothing in between.
