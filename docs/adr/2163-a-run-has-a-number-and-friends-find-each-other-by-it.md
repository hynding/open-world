# 2163: A run has a number, and friends find each other by it

Status: accepted
Date: 2027-01-02

## Context

What a player was on was kept for whoever led it. A friend who was on it with them had nothing when the
server came back or when they went over to the next one, and was on it again only if they met. Groups
were not kept with a server's world at all, so after a restart friends were strangers. With many runs of
one mission, two who come back could no longer tell whether they had been on the same.

## Decision

- **Each run has a number** that no other has, on any server. It is kept with the mission of everybody
  who is on it, leader or not, and goes along to the next server.
- **Two friends whose runs have the same number are on one run.** Whoever has gone on with it here the
  longest leads; the other's people and things are taken away.
- **The group somebody was in is kept with them** in a server's world, and holds for 30 minutes after it
  is back.
- Whoever comes back with a run that nobody here has goes on with it alone.

## Consequences

- After a restart friends are on their mission together again, whoever connects first, without meeting.
- Whoever goes over to the next server goes on by themselves there, and when they come back, or the friend
  follows, the two are on one run again. It then stands as it does with the one who was there.
- Two friends who go on apart for long can come to different ends, each with their own.
- The format of saves and that of messages between servers change. Older saves are read: their
  missions have no number and go on as before.
- Missions that players make are not kept, as before.
