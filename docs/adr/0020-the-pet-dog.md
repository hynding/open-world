# 0020: The pet dog

Status: accepted, 2026-12-19.

## Context

The decision log gives the player a pet from phase 5, starting with a
dog that follows, waits and reacts. The animals so far are flocks and
pods that take no notice of anyone.

## Decision

- **A dog is a mood and a few habits** (`ow_wildlife::Dog`, rules under
  `dog`): plain data and time, the same on every machine. The server
  keeps it on the ground and out of the water.
- **A stray sits near where a session starts** (`dog.present 0` leaves
  it out). A player who walks up and uses it has a dog. One dog, one
  owner, and an invented name.
- **It follows**: trotting at heel, running to catch up beyond
  `dog.run_beyond_m`, and sitting when its owner has stood about for
  `dog.sits_after_s`.
- **It listens**: used again, it stays where it is; used once more, it
  comes.
- **It waits** where it cannot follow: at the edge of water deeper than
  `dog.wades_m`, and wherever its owner swims, flies, sails or rides
  off. It comes running when they are back on foot within
  `dog.gives_up_m`.
- **It rides in its owner's car** if it is near when they get in, and
  gets out with them.
- **It reacts**: ground moving faster than `dog.cowers_m_s` puts it
  flat until a few seconds after the shaking stops.
- The use control goes to a shop, a person, a craft or a car in reach
  before it goes to the dog.
- There is a new stand-in figure, `Dog` (play messages version 7), and
  a `PetWatch` resource for checks and tools.

## Consequences

- The dog walks in straight lines towards its owner and is stopped only
  by water: it goes through walls, fences and people.
- It is not kept in a saved game: after a load there is a stray at the
  start again.

## Not yet done

- Feeding, petting, fetching, barking, a lead, a bed, tiredness, and
  any notice of other people, animals or the law.
- Riding in anything but the car.
- Other pets, other dogs, and dogs out with the people on the street.
- A jointed body: it is a stiff figure that leans back to sit, and falls
  limb by limb since 0073.
