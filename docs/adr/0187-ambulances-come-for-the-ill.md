# 0187: Ambulances come for the ill

Date: 2026-12-26. Status: accepted.

## Context

Nothing on the streets ever needed help, and no vehicle had the right of way
(EVT-04 and the city's services in the event catalogue).

## Decision

- Now and then someone near a player goes down and stays down. How often is a
  rule, `emergency.calls_an_hour`, as are all the times and distances. It is only
  ever someone an ambulance can reach. Nobody dies of any of it: whom nobody
  comes for gets up by themselves.
- An ambulance is a car of the traffic with an errand. It starts out of sight on a
  lane that leads there, follows the shortest way over the lanes, faster than the
  rest, and goes over red lights with care.
- A driver who hears a siren behind them pulls over to the kerb and waits. One who
  would enter a junction in front of it waits as well.
- The ambulance stops beside whoever is ill. If traffic holds it up near them, its
  crew goes the rest of the way on foot. The two of them kneel and look after the
  person, who then gets up, and drive off.
- A player beside them gives first aid with the use key. The crew then needs less
  time, and the person is better sooner if nobody comes.
- An ambulance is drawn in three ways: driving, on its way with siren and lights,
  and standing with its lights alone. The client makes the flashes and the siren
  from that, so nothing is sent for them.

## Consequences

- Play messages go to version 37: four figures more.
- Whoever is ill does not go to hospital. There is none to go to.
- An ambulance that cannot get through at all is let go, and they get up.
- Fire engines and police cars can run the same errands later.
