# 1301: What is at hand comes before an aircraft some metres away

Date: 2027-01-01. Status: accepted.

## Context

An aircraft is got into from up to 7 m away, because its middle is that far from the tip of a wing,
and it is asked for before nearly everything else. A player with their hands on a tree, a swing or
a rose bush was offered the helicopter behind them, and flew off instead of climbing.

## Decision

- **An aircraft farther off than a car would have to be (3.5 m) waits** while a player holds on to
  something, or stands right at a tree to climb, a plant to pick a flower of, a swing, slide or
  seesaw with room for them, an iron cover, or a tent. `is_at_something` in `craft.rs` says so.
- **From closer by nothing changes**: whoever stands at the cabin gets in, tree or not.

## Consequences

- Both the words on the screen and the use control go by `craft_in_reach`, so they agree.
- Something new that a player uses from right beside it can be added to `is_at_something`.
