# 0562: Smoother steps, turns and jumps

Date: 2026-12-30. Status: accepted.

## Context

The feet of somebody on a kerb or a stair are on the next step at once, and the
camera jerked with them. Runners turned like posts. Over a slow link a jump was
drawn only when the server had answered, and the player slid back at take-off to
where the server had them.

## Decision

- The client draws its own player up and down a step over about a tenth of a
  second. What is steeper from one frame to the next than anyone can walk is a
  step; slopes are left as they are.
- People drawn limb by limb lean into a turn and into speeding up, and only from a
  run on.
- The lead of a client's own player (0029) covers jumps and falls: it works out
  the way up and down from the controls that the server has not answered, and
  keeps the speed over the ground that they took off with.

## Consequences

- Nothing in the messages changes for this, and nothing on the server.
- The lead knows the height of the ground only under the player, so someone who
  jumps onto something is put right when the server answers.
- Other players' steps are drawn as before.
