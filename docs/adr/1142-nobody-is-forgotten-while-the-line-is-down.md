# 1142: Nobody is forgotten while the line is down

Date: 2026-12-31. Status: accepted.

## Context

A client forgets an entity it has not heard of for five seconds, so that a lost farewell does no
lasting harm. When a line was down for five seconds, the first update after it made the client
forget everybody at once. Each came back when its turn to be sent in full came, a second later, and
another second later if that was lost too. `check_poor_lines` drops the line for just that long. By
chance of timing it saw the other player again after 0.1, 1.2 or 2.1 s, and the last fails it.

## Decision

`ClientView` does not count the time in which no update came at all, once that is more than a second.
Only silence about one entity while others are spoken of makes it forgotten.

## Consequences

- At twelve different delays the other player is seen to move again after 0.2 to 0.33 s.
- What went away while the line was down stays in sight for up to five seconds more.
- No message changes.
