# 0440: Vehicles come apart

Date: 2026-12-29. Status: accepted.

## Context

A vehicle in a crash lost strength and was dented (ADR 0214), and stayed in one piece until
it was a wreck. The plan for assemblies has vehicles made of parts that dent, hang loose and
come off, lie where they fell, and are missed.

## Decision

- Cars, motorcycles, boats, aeroplanes on wheels and on floats, and helicopters are each made
  of up to twelve parts: a car of its hood, trunk lid, bumpers, doors, mirrors and wheels, a
  helicopter of its two rotors, tail fins and skids. `ow_vehicles::parts` has the list, with the
  blow each part's fixings stand, its weight and what a new one costs.
- A blow on a side strains the parts on that side. Past what they stand, a part first
  hangs loose and then comes off. How strong each fixing is differs by up to a fifth from one
  vehicle to the next, worked out from the vehicle's number, so that the same crash gives
  the same result everywhere. A part that hangs loose is dragged off after a while.
- Each part is fast, loose or off, in two bits. That is what is sent, saved and handed between
  servers. How strained a fixing is stays on the server that has the vehicle, and starts again
  just past the limit when a vehicle is loaded.
- A part that comes off becomes a loose body with the speed the vehicle had there. It is
  debris like any other and is cleared away with it.
- What is missing is felt. A car without a wheel drags that corner. A motorcycle without a wheel does not
  ride. A boat without its motor is paddled. A wing without its tip lifts less and rolls the
  aeroplane. A helicopter without its tail rotor turns round and round, and one without its
  main rotor falls.
- Mending a vehicle puts its parts back, for what they cost: at a car with the panel for it,
  and in anything else by pressing 2 while it stands. A repair kit fastens what is loose.
- All of it is in the `parts` rules. `parts.enabled` 0 keeps every vehicle in one piece.
- A burning vehicle is not part of this. Fire is a decision of its own.

## Consequences

- Play messages go to version 69, saves to version 10 and messages between servers to
  version 13. Saves of version 9 load with their vehicles whole.
- `Dents` holds the parts beside the four sides, and a stand-in for each kind of part is a
  figure like any other.
- A car in traffic that loses a wheel is a wreck.
- Trucks, buses, trams, bicycles and boards stay in one piece.
- `check_parts` holds an engine to all of this.
- This takes the place of the last consequence of ADR 0214.
