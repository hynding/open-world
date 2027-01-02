# 1970: What stands on the shelves of shops can be taken, paid for, stolen and broken

Date: 2027-01-02. Status: accepted. Builds on 1741 and 1831.

## Context

Shelves, tables and window sills of shops are full of models that are worked out from the building by
whoever holds the tile. Nothing of them is stored or sent. Players reached for them and nothing happened.
There are tens of thousands of them, so none of them may cost anything while nobody is near.

## Decision

- Every model that somebody could carry is an item of the catalogue with the same name, weight, price and
  look (`goods.items`, 247 of them). `Catalogue::good` finds the item of a model. An item may say what it
  is made of in the way it breaks: glass, pottery, plastic, wood or food, each at its own speed.
- Each stand of a shop has a number of its own among the objects of its tile, and each place on it is one
  bit of that object's record of damage. A good that is gone is a bit that is set. The record is sent, kept
  in saves and read by clients as that of a wall with sections knocked out. No message and no save changed
  its form.
- The server works out the goods of a shop only while a player is within 16 m of its door, one stand a tick.
- Use takes what a player looks at. What they took is theirs to pay for at the counter, at what
  `Shop::asks_off_the_shelf` says. Who leaves the shop without paying is called back, and a theft follows a
  few seconds later.
- What is struck, run into, shaken or thrown at falls. It breaks if it lands hard enough, and whoever did it
  owes for it. What lies about whole is put back after 45 seconds.
- Empty places fill when a delivery is shelved, and overnight.

## Consequences

- A debt is kept with the player and not in a save: who leaves the game owes nothing when they are back.
- A new model on a shelf that can be carried needs a line in the list that `goods.items` is made from, or it
  is for show. What it costs, weighs and how it breaks is said there and nowhere else.
- What somebody took has the colour of its item, which may differ from the one on the shelf.
- At most 62 places of a stand can be told apart.
