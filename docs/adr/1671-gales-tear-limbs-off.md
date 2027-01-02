# 1671: Gales tear limbs off trees

Date: 2027-01-01. Status: accepted.

## Decision

- A tree has five limbs, which are clumps of its crown, or groups of fronds on a palm. A limb that is
  lost is a bit in the tree's record of damage, where a building has its walls. So it is saved and told
  to everybody as all damage is, and no format changed for it.
- While gusts are over `growth.storms_from_m_s` (14 m/s), a tree near a player loses one now and then,
  more often the harder it blows, and three at most. The limb comes down on the side away from the
  wind, as wood and leaves that lie about.
- From near the crown has a gap with a pale stub in it. The tree closes up again after
  `growth.limbs_days` (90).

## Consequences

- Only trees within about 65 m of somebody lose limbs, so a storm that nobody is in does nothing.
- Wild trees in the hills lose none: what is drawn of them has no limbs.
