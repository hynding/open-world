# 0703: A shop can be bought, and earns while it is open

Status: accepted. Builds on 0670 and on owning houses.
Date: 2026-12-30

## Context

Money had little to go to after a house and a car.

## Decision

- A shop costs a base and eight hours of what it takes. The keeper stays and sells.
- Its till fills with the hours it was open since it was last emptied, for as long as its goods
  last: six hours. Then it takes nothing until goods are ordered, for 40 per cent of what
  they bring in.
- What is in the till is worked out from the clock when somebody asks. No shop is stepped
  while nobody is there.
- A player owns three at most, and sells one for 80 per cent of its price.
- Shops, and the orders on the way, are in the save and in what a server hands over (save
  format 14, server messages 16). Older saves are read as owning none.

## Consequences

- The clock of the world decides how long it takes to pay off: a rule that makes days
  shorter makes shops earn faster in real time.
- A shop is known by its place and name. If the tiles change and it is gone, the player keeps
  the entry and cannot reach its till; nothing pays it back yet.
- Of the players in one world, one owns a shop. Somebody who bought it in another session may
  bring it along, and then each has their own till.
