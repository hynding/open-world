# 0690: How a person looks is one number

Date: 2026-12-30. Status: accepted.

## Context

Clients made up how somebody looks from the number the server happened to give their figure. A
person who went round a corner and came back was somebody else, their looks had nothing to do with
their name or age, and everybody was as tall as everybody else.

## Decision

- `ow_session::Guise` holds nineteen choices, each out of a few: frame, weight, height, age, face,
  skin, eyes, hair and its colour, beard, glasses, hat, top, print and colours, what is worn below,
  shoes and bag. All of it is one number of 46 bits, sent with a figure once.
- The server makes one up for each townsperson from who they are (`town/guises.rs`), so they look
  the same whenever they are met, to everybody. It goes along when a server hands somebody over.
- A figure without one gets one from its number, as before.
- Townspeople are as tall as their guise says, from 87% to 105% of the usual height. Players are
  all of the usual height: the poses for edges, ladders and seats are measured for that.
- Given names go with a frame where most people who have them do. A third of the names go with
  either. Skin, face and clothes follow no name and no trade.

## Consequences

- Play messages go to version 83, snapshots and updates to 2.
- A new feature goes at the end of `Feature::ALL` and a new kind at the end of its list; either
  changes what a kept number means, so a look kept in a player's settings is read anew.
- A figure shorter than 1.5 m is drawn as a child, whatever its guise says.
