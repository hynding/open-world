# 1150: People are out in groups

Date: 2026-12-31. Status: accepted.

## Context

Everybody on the streets walked alone or with one other (0490). The plan asks for groups in crowds
(PPL-06) and for people with a home and a family (PPL-02). It also settles that children are not
simulated as individuals in the first release.

## Decision

- **A group follows from a number**, as everything about a person does: whoever would walk with
  somebody walks with a family, friends or one other. `ow_agents::groups` says who the others are, so
  two servers or a loaded game have the same families, and nothing is saved or sent.
- **Families are grown-up**: partners, parents, and sons and daughters who are of age. They share a
  family name, and their ages fit.
- **One leads and the others keep a place beside or behind**, on the trail the leader walked, so
  nobody cuts a corner through a wall. They wait for one another at crossings, stop for a picture,
  and go home, set out, and get into and out of a car together.
- **A guide shows visitors round** on wide paths by day in fair weather, with a flag, and stops to
  tell something. A player who stands near hears it. What guides tell is true of this coast.
- Asked about their day, people say whom they are out with.

## Consequences

- There are more people on a street where groups walk. `daily.together_share` sets how many groups.
- `GroupWatch` counts them, and `check_groups` watches them on every engine.
- Other parts of the game must leave a leader alone who has a party: ask `Person::leads_tour`.

## Left out

Children, groups at tables and on the big wheel, and a tour a player can book.
