# 1863: A place to practise in is a scenario

Status: accepted
Date: 2027-01-02

## Context

A new player had nowhere to fly into the ground or try a tool without paying for it.

## Decision

- **A scenario with a `practice METRES` line** is such a place. `lend` lines say what is lent there,
  `place` lines which vehicles stand there, and its steps may be tasks that are done in any order.
  New goals `ride VEHICLE METRES` and `try ITEM` serve it.
- **All that is the player's is put aside** and given back as they leave: things, money, health, what
  the police and people think of them, and where they were. A save meanwhile holds that.
- **Nobody who practises is harmed**, nor is anybody else within 300 metres of its middle, and the
  police do not mind what those who practise do.
- Its vehicles never run dry. Those that are wrecked or left far off are put out again.
- A world has one, in `PlayConfig::practice`. Players cannot make or share others: whoever could, could
  lend themselves anything.

## Consequences

- It is begun and left by the messages for challenges. No message changed.
- What is lent cannot be put down, put away or stowed. What somebody comes by there they keep.
- The menu offers it where the client knows one, which has to be the same as the server's.
