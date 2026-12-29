# 0307: Yard sales on weekend mornings

Date: 2026-12-29. Status: accepted.

## Context

Streets of houses had an ice cream truck and people who live there, but nothing to do on foot at
the weekend. Yard sales are a part of any Los Angeles neighbourhood.

## Decision

- On Saturday and Sunday, from 8:00 to 14:00 in weather that keeps few people in, there are
  sales on the grass before some houses. A place for one is beside the path from the front door
  to the street, level, and clear of roads, walls and trees. There are up to six such houses in a
  tile, 90 m apart, and a third of them have a sale on a day. The houses and what is sold come
  from the number of the house and the day, so everybody finds the same.
- It is a shop like a stall or a food truck (0295): `Premises::Lawn`, and a new
  `ShopKind::YardSale`. It has five to nine of the things of the catalogue marked `yard-sale`, one
  of each, for a fifth to a half of what they cost new, in whole dollars. What is sold does not
  come back. The next day of sales there are others.
- It is drawn as `StandIn::YardSale`: a table, a blanket, a rail of clothes and a sign. Its table
  and its rail are solid. Play messages go to version 63 for the stand-in.
- Nobody sees one put out or taken in: as with food trucks that happens out of sight.
- One tile that has arrived is looked over at a time, half a second apart.

## Consequences

- `check_yard_sale` buys something, sees it sold out, cannot walk through the table, and finds no
  sale in the evening.
- People who walk by stop at one as they do at a stall.
- Things bought cheaply can be sold to shops that deal in them for a little more. As there is one
  of each, that is a small sum.
