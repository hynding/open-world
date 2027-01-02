# 2000: Animals answer to the tide, the weather and the hour

Date: 2027-01-02. Status: accepted.

## Context

Groups of animals wandered about their home all day in any weather. A player who stood on the beach in a
gale saw the same as on a still morning.

## Decision

- What a group is out to do is an errand (`ow_wildlife::errand`): to feed where the tide or a shoal has laid
  something out, to rest on level sand, to sit out heavy rain and gales, to go home when its time is over,
  or nothing. It follows from the kind, the hour, the sky, the tide and the group's own number.
- The server asks for it seldom and sends the group there. Nothing new is sent to players: they see where
  the animals are and what these do, as before.
- Dolphins ride at the bow of a boat that goes fast enough, and sea lions come and go round somebody who
  swims, to look.
- Animals whose time is over walk or fly off out of sight and are taken away there. They no longer vanish.
- A group that sits has places with room between them, and faces the wind. A fright goes from one to the next.
- Gulls on the sand get up when somebody comes near, and settle again farther off.

## Consequences

Errands cost no more than the wandering they replace. Checks of play hold them: gulls sit out the rain, birds
come to a shoal, animals leave when their time is over (`play/check/habits.rs`).
