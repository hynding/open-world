# 1452: What a player's mission may do to a server's world

Date: 2027-01-01. Status: accepted. Builds on 0451, 0602 and 1451.

## Context

A challenge that a player shares changes nothing for others. A mission could
bring down a storm on everybody, or pay whoever wrote it.

## Decision

- **A server reads a player's mission with limits**: 12 people, 12 things, 6
  vehicles, 40 scenes, 24 lines beside them, 6 endings, all of them within
  reach of its start, and no script. What is over is refused with the reason.
- **Weather, hour and events are left out of it unless the rules say
  otherwise.** `missions.made_events` is 1 to begin with: moderators and whoever
  hosts have them, others play without and are told. 0 is nobody, 2 everybody.
- **It pays nothing** unless `missions.made_pays` is 1. In a world of their own
  players have all of both.
- **What it hands a player is lent.** It cannot be sold or given away, and
  is taken back when the mission is over, so a mission is no mint. What belongs to the player before stays theirs.
- **Its people and things are there only while somebody is on it.** Friends who
  are near are on it too, as with any mission.
- **Whoever gives one up is back where they came from** if they have not got to
  its start yet.

## Consequences

- A mission about a storm is a lesser one on a server that leaves the storm
  out. Scenes that wait for weather do not exist, so none gets stuck.
- Two players can be on two missions at the same place and see the people of
  both.
