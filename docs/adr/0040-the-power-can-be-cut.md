# 0040: The power can be cut

Status: accepted, 2026-12-25.

## Context

The scenarios plan lists a power cut among the what-if events of phase 5.
Traffic lights and the big wheel are the first things that need power.

## Decision

- **One mains for the whole session** (`ow_assembly::Mains`), on or off until a
  moment. A script asks with `cut_power(seconds)` and reads `power()`; a tool
  or check puts a `Blackout` in the server's world. Rules can forbid cuts and
  bound their length.
- **Junctions with dark lights become all-way stops**, which is what
  California's Vehicle Code (section 21800) tells drivers to do.
- **The big wheel's brake holds it.** A standby engine turns it at 0.3 of its
  rate, only to bring down someone who asks to get off.

## Consequences

- Shops stay open and nothing else goes dark, because there are no street
  lamps or lit windows yet. They will ask the same mains.
- There are no districts: the power is out everywhere or nowhere.
