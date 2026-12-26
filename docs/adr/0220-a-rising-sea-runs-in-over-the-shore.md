# 0220: A rising sea runs in over the shore

Date: 2026-12-26. Status: accepted.

## Context

A storm surge and a tsunami change the level of the sea and nothing else. Whoever swam was
lifted straight up and set down where they had been, and a boat stayed where it lay.

## Decision

- While the sea rises the water runs uphill, and while it falls, downhill. How fast follows
  from the shore: its waterline moves as fast as the sea rises divided by how steep the
  ground is, and the water runs at a share of that, `current.strength`, for the ground holds
  it back. Over deep water it runs slower, and never faster than `current.most_m_s`.
  Where the water is thin the ground slows it by the square of its depth, so that a
  falling sea sets people down near where it took them up.
- Which way is uphill is taken from the ground 40 m each way, as every server has it.
- The character's motor asks its surroundings how the water runs and adds it to the way
  somebody swims, so walls stop them as ever. Boats with somebody in them are carried. Empty
  ones lie to their anchors.
- People on their feet are not swept off them, and nobody drowns.

## Consequences

- The tide of a day makes a current far too slow to feel.
- The client's own lead does not know of the current. A swimmer is corrected by the server
  while the sea rises, by a few centimetres.
- Nothing is added to messages or saves. `check_surge` measures how far a swimmer is carried
  inland, on every physics engine.
