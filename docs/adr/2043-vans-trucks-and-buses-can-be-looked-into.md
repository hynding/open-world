# 2043: Vans, trucks and buses can be looked into

Date: 2027-01-02. Status: accepted.

## Context

Decision record 1881 gave cars clear glass and a cabin from close by. Vans, trucks and buses kept dark boxes for
windows.

## Decision

- `car_mesh/windows.rs` has one way to make a pane (`push_pane`) and cuts the wall behind each one open, so that
  the meshes of bodies need no holes of their own.
- `car_mesh/cab.rs` has a cab for each kind: lining, seats, dashboard and wheel, and what is behind them, such as
  parcels or a bed. `driver_at` says where its driver sits.
- This is done within 45 m only (`Fineness::Whole`), with at most 1,200 triangles more, which a test holds.

## Consequences

Farther off everything is drawn as before. The panes are an instance of their own for each such vehicle near by.
