# 0159: Players walk into the houses they own

Date: 2026-12-25. Status: accepted. Builds on 0152. Changed by [0420](0420-houses-have-an-upstairs.md) and
[0422](0422-houses-on-steep-ground-open.md).

## Decision

- **The front door of a house that somebody owns stands open**, and there is a
  room behind it with its walls, floor, ceiling and lamp, as shops have. How big
  it is, [0170](0170-rooms-are-a-box-behind-their-door.md) says.
- **It is furnished** with a bed, a wardrobe, a kitchen counter and a table.
  The map knows nothing of a house's inside, so these are ours, placed by the
  same arithmetic for everyone, against walls with room for them and clear of
  the door. They are solid.
- **The floor lies over the ground.** On a slope the open door is up to seven
  steps of 17 cm higher than the shut one, with the steps to it, as many as the
  server finds the ground needs.
- **An open door is part of the building's damage record**, with its steps, so
  everyone in a session sees the same and it crosses the network as damage does.
  The record grows from 32 bits to 36.
- **The solid shape of a map tile is made again beside the tick** when a door
  in it opens or shuts. The old one stands until the new one is ready.
- **A house that is sold shuts once nobody is within 35 m**, so that nobody is
  shut in.
- Whoever carries on from a save made at home finds no motorcycle, crate or
  ball put out there but their own.

Play messages go to version 29. Damage records keep their version: older ones
read as before.

## Consequences

- Only a house that is owned has an inside. Everyone may walk into it.
- A house on ground too steep for seven steps, or with walls too low for them,
  stays shut and is used from its step, as before.
- There is one room, whatever the size of the house, and no way upstairs. Its
  windows are not seen from inside.
- The rain and the sound of the street are not kept out.
