# 1480: A mod changes another in its text

Date: 2027-01-01. Status: accepted.

## Context

Mods could need others and could set the same rule or item, and nothing else of one could be
changed by another: whoever wanted other words at a stand had to copy the whole mod.

## Decision

- A mod has `change OTHER` blocks with lines as the other has them. What has the name of something
  there takes its place, and the rest is added. `without KIND NAME` takes away.
- It is done as the mods are put in order, before anybody is told of them, and in the text of the
  other one. That is then read again. So every limit holds for what comes out, and players are sent
  ordinary lines.
- A mod changes only what it `needs` or says it comes `after`. What it only comes after may be
  missing, and the change is then passed over.
- `borrow OTHER MODEL` puts a model of another, with its files, among the lines of one's own.
- A change that no longer fits leaves out the mod that makes it, not the one that it changes.
- `not-with OTHER` leaves out the later of two.
- Mods are remembered as they were written. Arranging those that were arranged before begins from
  there, so a recording comes to the same world.

## Consequences

- No message, save or recording changes, and no number of a format.
- The script of another mod cannot be changed. It answers at a place whose words are changed.
- Two mods that change the same thing are told of, unless the later one knows the earlier.
