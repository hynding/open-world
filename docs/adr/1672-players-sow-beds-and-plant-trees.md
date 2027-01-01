# 1672: Players sow beds and plant trees of their own

Date: 2027-01-01. Status: accepted.

## Context

Players own homes and shops, but there was nothing that got better for being looked after.

## Decision

- Hardware shops sell seedlings, seeds, young trees and a watering can. **R with any of them in the
  hand** uses it on the earth in front: digs a bed of 1.9 by 1.1 m and sows it, plants the tree, or
  waters. An acorn is planted the same way.
- **A bed grows while its soil is moist.** Rain wets it, a can does at once, and it dries in two and a
  half days. Twelve days without water and it is dead. What likes warmth is slow in winter. Six
  crops take from four to nine days of the world's clock.
- **What is ripe its owner picks with E**: the vegetables are food to eat or sell. Tomatoes and beans
  bear four times.
- A tree that is watered is a month further on, once a day.
- A spade levels an empty bed, and pots a young tree again while it is small.
- Anybody may water anything. Only its owner picks from a bed or digs something up. Fruit on a tree is
  for everybody, as it is in the streets.
- A player has at most 24 beds and trees (`growth.most_each`).
- Beds are followed as time goes by whether somebody is there or not, and are shown to those within
  140 m. What is in them is in the save with the private number of its owner's device, which no other
  player is ever sent.

## Consequences

- `ow-ecology` and `ow-session` now use `ow-inventory`, which is lower, for the names of crops.
- Players without a number of their own share what they plant.
- Nobody treads beds down, and animals do not eat from them.
