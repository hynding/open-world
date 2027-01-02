# 2191: Rescues, calming people and sides in games, with friends

Date: 2027-01-02. Status: accepted. Adds to 2050, 2051, 2053 and 2054.

## Context

Ladder rescues, ball games, the street race and calming were built and tried with one player. With two
friends on a server the following went wrong.

- Two on one roof who both called had two fire engines sent to one edge, or the second call
  ran out. Whoever was carried to the ladder still had a body that others bump into, and it pushed a friend who stood in
  the way off the roof.
- Somebody a helicopter let go of over their roof came to lie in the rooms under it, where nobody got to them.
- Whoever came at a player could be talked down by that player alone, and a friend who held them
  back was the one to be fined.
- Handcuffs were gone for good when their wearer went out of sight, and when the world was kept while
  somebody wore them. Whoever wore some could be taken hold of again, which set them free sooner.
- Two friends who joined soccer or football were put on opposite sides as often as not.
- A fallen ball in a game of catch could be picked up only by whoever it was thrown to. A friend beside it could not,
  and those after the first player who left it lying had no time of their own to fetch it.

## Decision

- **One ladder for one roof.** A second call from a roof where a crew is at work waits for it, and its ladder
  stays up and is climbed again. Whoever called first comes down first.
- **Whoever a crew carries has no body** that others can be pushed by.
- **Somebody let go of over the roof they were stuck on** is back where the ladder gets to them. Set
  down on another roof they are not safe yet.
- **What is done against a player is done against their friends.** A friend may talk somebody down who comes at the other,
  and may spray and hold them without a fine.
- **Handcuffs belong to whoever put them on.** They are back with them when the wearer is gone from the town, and
  are kept with them when the world is kept.
- **A friend is put on a friend's side** if a place is free there, and otherwise where they stand nearest.
- **Any player beside a fallen ball picks it up**, and each who is to fetch it has the same time.
- **Friends are told** how somebody did in the street race.

## Consequences

- The check `check_rescues_together` has two friends do all of this on every physics engine.
- The second of two on a roof waits about as long again as the first.
- Whoever is in the middle of a street race when the server is started again is out of it, as 2053 has it.
