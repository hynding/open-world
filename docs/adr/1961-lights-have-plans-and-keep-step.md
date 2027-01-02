# 1961: Lights have plans by the hour, arrows, and keep step along main streets

Status: accepted
Date: 2027-01-02

## Context

All lights ran the same 50 s in two halves, each junction at a time of its own. Whoever drove along a
main street met red by chance, and those who turn left had nothing but gaps.

## Decision

- `Signals` (`ow_traffic`) is the one place that knows how lights come round. It is a function of the
  clock, of what the junction is like (`SignalSite`) and of the plan: servers, replays and
  neighbouring servers agree on the rounds without a message.
- A round has four stages: the main street, left turns from the street across, that street, left turns
  from the main one. The stages for left turns are there only where somebody has a lane for it and
  others come the other way. After the arrow they may still turn in a gap.
- An arrow comes only where at least two cars or one player wait for it as its stage begins
  (`Traffic::call_arrows`, `arrow_from_cars`). Otherwise that time goes to the rest of the same
  street, which has green earlier. Arrows in every round cost 3 to 10 % of the cars that got over the
  junctions in all nine timings that were tried downtown. Who waits is known to the server that runs
  the traffic there, so near a border between two servers an arrow may differ.
- There are three plans by how many cars are out at that hour: 50 s without arrows, 55 s with
  them and 65 s with longer ones. Longer rounds did not carry more: at twice the usual traffic 65 s
  let 3 % fewer over than 50 s, and at three times 65 and 85 s were no better than 50 s within the
  error. Shorter ones would leave people too little time to walk where both streets have an arrow.
  A junction goes over to another plan by holding the main street's green until that street has it
  under the new one, so no light jumps.
- In step: half a round later for every stretch that is driven in half a round at 8 m/s, by how far along the
  main street the junction is. That is the same for both ways. Of two streets as large, which is the
  main one follows from the way it runs, so that it is the same one all along it.
- People may cross only while the other street goes straight on, never while an arrow is green.
- What a light shows is still told by its colour (`lamps.rs`), with more colours for the arrow, so no
  message changes.

## Consequences

- Without power, when they fail and when somebody directs, a junction is run as before and the arrow
  is dark.
- People wait longer for lights, and so their patience there is as long as a round.
- Rules: `traffic.lights_day_times`, `lights_rush_times`, `arrow_day_s`, `arrow_rush_s`,
  `lights_main_share`, `lights_in_step`, `lights_in_step_m_s`.
