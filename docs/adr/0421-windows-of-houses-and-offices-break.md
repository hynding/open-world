# 0421: Windows of houses and offices break

Status: accepted. Builds on 0171 and 0420.

## Decision

- **What a player throws or fires breaks any window**, not only those of shops. The panes of houses
  and offices are thinner than a shop's, so a little less does it. Blasts break them too.
- **A broken window is a hole.** In an open house it leads into the room. In a building nobody can
  enter there is a dark hollow behind it.
- **`ow_built::window_panes` numbers the windows of a building** as its front is drawn, so what is
  drawn, what is solid and what a shot meets agree.
- **A broken window is its own entry in the damage record**, of the new kind `ObjectKind::Window`.
  Its key holds the building and the number of the window. Nothing else is written, so it takes about
  five bytes.
- **At most 600 are kept broken in a session, and one blast breaks at most 60.** Everyone who joins
  is told of each of them.

Play messages go to a new version. Damage records and saves keep theirs: what was written before
reads as it did, which a test with such a save checks.

## Consequences

- An older build cannot read a save with a broken window in it. It says so.
- Past 600 the windows hold, and what is thrown bounces off.
- Earthquakes still break the windows of shops only.
- Nobody mends them, as with the windows of shops.
