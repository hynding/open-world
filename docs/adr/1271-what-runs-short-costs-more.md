# 1271: What runs short costs more

Date: 2026-12-31. Status: accepted.

## Context

Prices already moved with what players bought and sold in one shop (decision 0137). Nothing that
happened in the world was felt at a counter.

## Decision

- **Six goods can run short in all the shops at once:** water, fresh food, coffee, lumber, fuel and
  car parts. Heavy rain, heat and earthquakes cause it, and so do things far away that nobody sees:
  ships that wait, a refinery under repair, frost in the orchards. Those follow from the day alone.
- **What is short costs up to 60% more**, there is less of it, it comes in more slowly, and some
  shops have none left. Filling up a car, a boat or an aircraft costs more by the same share.
- **People speak of it:** the keeper says why, the shelf marks it "scarce", the phone tells the
  news once, and townspeople mention it when they are asked what is new.
- **What is bought up in one shop** gets a little dearer in those within 600 m.
- **Sales** are held for two weeks in January and in July.
- All of it is in the rules `supply`, with `supply.always` to try each shortage.

## Left out

Shortages do not touch what orders, tips or missions pay, and players cannot bring goods in to end
one. An earthquake is forgotten when the server starts anew.
