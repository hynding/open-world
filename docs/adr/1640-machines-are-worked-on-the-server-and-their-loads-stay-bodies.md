# 1640: Machines are worked on the server, and their loads stay bodies

Date: 2027-01-01. Status: accepted.

## Context

Forklifts, pallet trucks, small diggers and cranes were models that never moved. To lift, carry and
set down real things with them, something has to hold the load. A joint of the physics would be the
plain choice, but the physics port has none, and each library has its own.

## Decision

- **A machine is a craft like a boat or a horse** (`Craft::Machine`): its joints are numbers in
  `ow_vehicles::Machine`, moved by rules, and the physics knows only its solid.
- **A load is never fixed to a machine.** Forks carry it by giving it the speed of the forks; a line
  pulls on it by the formula of a helicopter's line. So a load knocks against
  walls, slips off when it is held and the machine is not, and behaves alike on every adapter.
  Nothing was added to the physics port.
- **What can be lifted is what lies about**: loose things, cars nobody is in, and things of the map
  that `OutdoorKind::is_lifted` names. Those are taken from where they stand as if broken, and stand
  there again once everybody has gone or the town has mended them.
- **A machine is not predicted by the client that works it.** Its joints are sent with its look, in
  eight bytes, and the machine and its load are drawn at the same moment. Predicted alone it would
  run ahead of what it carries.

## Consequences

- Controls answer after the time to the server and back. At the speed of forks and hooks that is
  hardly felt.
- A machine ignores its own load when it feels for walls; the load is swept by itself.
- The model of a machine in the map is centred on all of it and the one that is worked on what it
  turns about: `DIGGER_BACK_M` and `QUAY_CRANE_BACK_M` say how far these are apart.
- A machine of the map that somebody works is not saved; it is back in its place afterwards.
