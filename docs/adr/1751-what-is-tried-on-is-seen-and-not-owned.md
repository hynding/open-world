# 1751: What is tried on is seen by all and not owned

Date: 2027-01-01. Status: accepted.

## Context

Looks could only be changed for nothing in the menu. A hairdresser only said that hair was cut, and
clothes shops sold things that nobody saw on anybody.

## Decision

- At the desk of a hairdresser and at the counter of a clothes shop a list offers the features that
  are changed there. What is chosen is put on at once, for everybody to see.
- It is paid for when it is kept: each piece that differs from before once, hair colour apart from
  the cut. Whoever walks off gets their own look back.
- The look goes on being a setting of the player, not of the world. The server tells the client what
  was bought in `PlayerStatus`, and the client writes it into its settings.

## Consequences

- Play messages have a field more, so their version goes up.
- Changing the look in the menu still costs nothing.
