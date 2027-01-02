# 0141: Rain feeds the plants and the plants feed the animals

Date: 2026-12-25. Status: accepted.

## Context

The plan asks for plants that answer to season, rain and drought and for
animals that depend on them. The weather is a function of the time and a
seed (0014), and a session may start on any date.

## Decision

- **A day at a time.** `WeatherModel::day` gives a day's rain and its highest
  and lowest temperature. `YearModel` fills two layers of soil with the rain
  and empties them with the warmth. Grass follows the upper layer within
  weeks, scrub follows the lower one over months.
- **Each kind has its year.** Grass is green from December to April and straw
  by June. Coastal scrub sheds leaf in drought. Sycamores and willows are bare
  in winter, poison oak turns red in autumn, and each kind flowers or fruits
  in its own weeks, less in a dry year.
- **A small food web.** Rabbits and deer live on grass and leaf, coyotes and
  hawks on rabbits and scraps. The numbers, against a usual year, set how
  many of each turn up. Limits keep any from dying out or swarming. Nothing
  dies in view.
- **It is worked out, not saved.** A session that starts on a date runs the
  two years before it, which takes a few milliseconds. Weather held by a
  player or a scenario counts from then on.
- **The server tells clients** how the land stands in four bytes, and how many
  plants there are, in the player's status: version 22 of the play messages.
- **Rabbits** are a new animal in patches of their own, up to a third of all
  that are out, so that they do not take the place of deer.

## Consequences

- The rules under `ecology` change any of it: `ecology.plants 0` leaves the
  land bare, and less rain makes a drought.
- Numbers are for the whole region. A dry canyon and a wet one have the same
  share of deer.
- Fire is left out. What burns and what grows back waits for a decision by
  the owner.
