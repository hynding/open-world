# 1371: Each festival has its own food and games

Date: 2027-01-01. Status: accepted.

## Context

The four festivals of 1272 had the stalls of any market.

## Decision

- **Every third stall sells the festival's own food**, three things each, under a cloth of its
  colour. They are ordinary items whose `sold-by` word is that of the festival, so that a mod can add
  to them.
- **Up to four places in the row have booths:** milk bottles, ring toss and balloon darts, which are
  the games of the pier (`PierGame`) in the same stalls, and one where something is guessed.
- **What is guessed is each festival's own:** a riddle among the lanterns, the name of a flower,
  how many balls are in a heap, how heavy a pumpkin is. What it is about lies on the table, and the
  right answer can be worked out from it. It costs $2 and gives a small prize.
- **The games of a street are places among those of the piers**, added when the booths are put up
  and marked as gone when they are taken down. A place keeps its number while anybody may be at it.
- Booths come and go with the stalls of their market, unseen. Where there is no room for the back of
  a booth, the next place is tried.
- At a booth one looks at, E plays rather than talks to whoever stands beside.

## Left out

Food that is cooked while one waits, clothes of a festival, and prizes of its own.
