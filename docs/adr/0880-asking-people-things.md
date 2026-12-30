# 0880: Anybody can be asked the same things, and says what is so

Status: accepted. Builds on 0159, 0490 and 0750.

## Context

A person stopped in the street had seven lines: how they are, the nearest shop and work. Whoever
stood at the desk of a hall knew only what that hall does, and those who sat there were scenery.

## Decision

- **One list for everybody.** What they do, the weather to come, what goes on, the way somewhere,
  what there is to do, one line that fits where they are, and what they think of the player. It is
  a page of its own, `Panel::Ask`, reached from the street, a shop's counter and a hall's desk.
- **What people say is worked out from the world**, never invented: the forecast of the weather
  model, the nearest place of a kind, the stages, markets, fires and parades that are on, the
  tide and the sunset. The words are in `ow_agents::answers`, by who the person is: the same person
  answers the same thing the same way.
- **Who somebody is decides whether they answer.** Somebody the player harmed refuses, and a
  player who is hurt, sought by the police or smells of skunk is told so first.
- **Those who sit in halls and restaurants are people.** They are asked with the use control from
  1.9 m, and by a player who sits next to them. A seat's sitter is known by the number they are
  made from, so nothing new is kept or sent.
- **Every line is a sentence of its own in the phrase books.** A test puts all answers of 400
  people through both.

## Consequences

- No message, save or recording changes: a page is lines and a choice, as before.
- The lists of the street, the counter and the desk are a line longer.
- People know only what is loaded near them; far off they know the places a cab goes to.
