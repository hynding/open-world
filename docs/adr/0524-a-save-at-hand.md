# 0524: A save is kept at hand for a program that is ended without a turn

Date: 2026-12-29. Status: accepted.

## Context

A session saves itself every two minutes and as it ends. A browser gives a page that is closed no
time to end its session, and a phone may drop a page that is out of sight without a word, so up to
two minutes were lost every time.

## Decision

- **The keeper of saves can keep one at hand**: the game as it was five seconds ago at most,
  encoded, with the note that makes it the newest. The host stores it when the program is about to
  go, which takes no turn of the game.
- **It goes under the name the next save would have**, so a page that was only hidden goes on in
  the same round of names.
- **A program that stopped at a fault does not store it.** What went wrong may be in it, and
  carrying on would lead straight back.

## Consequences

- A game is encoded every five seconds where this is asked for, which only the browser does.
- What is lost on closing a page is five seconds at most.
