# 1152: Lives go on over the years

Date: 2026-12-31. Status: accepted.

## Context

A person is made from a number, so the same people walked the same streets and lived in the same houses
for ever, at the same age and in the same job. A world that is kept for years, or begun in another year,
should have changed. Saving a life for each of a city's people is out of the question.

## Decision

- **What has changed follows from the number and the day** (`ow_agents::LifeRules`). Each home and each
  walk has spells of years, each spell with people of its own, and each person has spells of work.
  Nothing is saved or sent, and any day can be asked for in any order.
- People grow older, start new jobs, go back to college when young, and stop working at about 65. For
  some weeks they tell whoever asks about their day.
- **Homes change hands on Saturdays.** Near a player a truck stands at the kerb, furniture and boxes
  are on the grass, and two people carry them, out in the morning and in in the afternoon. It is put
  there and taken away unseen.
- Years are counted from 1 January 2024, when everybody is as they were before this decision.

## Consequences

- Whoever asks who lives somewhere asks `LifeRules::who_now` first, and `LifeRules::person` for who
  somebody is today; `identity` alone gives them as they were in 2024.
- With homes changing hands every seven years, about one house in 365 has it on a given Saturday.
  `life.moves_everywhere` shows it anywhere, on a Saturday.

## Left out

Looks that age, births and deaths, and a player's friends who tell that they will move away.
