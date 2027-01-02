# 0600: A mission is a scenario with people, choices and several endings

Date: 2026-12-30. Status: accepted. Builds on 0110 and 0450.

## Context

A scenario was a list of steps done in order, with one way to finish. The plan
asks for missions: stages, a cast, talks, and outcomes that depend on what the
player does.

## Decision

- **A mission is a scenario file with a plot in it**, and not a format of its
  own. It adds who is in it (`cast`), what lies about (`thing`), what the player
  is called with (`hail`), and named `stage`s. A scenario without these reads
  and plays as it did.
- **A step can be left in more than one way.** Besides doing what it asks there
  may be other ways (`way NEXT GOAL`), such as going near somebody, losing
  sight of them, harming them or running out of time, and a step can be a talk
  with up to eight lines, whose answers lead to different places.
- **Whatever is done can do something** (`do`): pay, give, take, have somebody
  follow, stay, go somewhere, dance, or think better or worse of the player, or
  note a word that later answers ask for (`need`).
- **It ends in one of its `end`s, or goes wrong in one of its `fail`s** and goes
  on from the last checkpoint, which is each step that begins a stage or comes
  after a talk.
- **A file is looked over as it is read.** Every step must be possible to come
  to, every ending and failure too, and no talk may leave a player without an
  answer. The mistake is told with its line.

## Consequences

- No script is needed. One can still be given for what the words above lack.
- The endings and the shortest way to each are known without playing, which is
  what 0602 rests on.
- Talk is written, not made up, so it is the same for everybody.
