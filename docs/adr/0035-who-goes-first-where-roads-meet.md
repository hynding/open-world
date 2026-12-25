# 0035: Who goes first where roads meet

Status: accepted, 2026-12-25.

## Context

Cars in traffic drove straight through every junction, past one another,
and stepped from the end of one lane to the start of the next, which at a
corner is a jump of several metres. The map says where roads meet and
what kind each is. It does not say which junctions have lights or signs,
nor when lights change.

## Decision

- **Junctions come from the roads.** Roads in the tiles are cut where they
  meet and share the very point, so three or more ends at one point are a
  junction. Nothing is added to the tiles.
- **How a junction is run follows from the size of its roads**
  (`ow_traffic::controls`). Three or more main or connecting roads: lights,
  with whatever lies along the main road green together. A street that
  meets a bigger road stops and gives way. Equals all stop and go in the
  order they came. This is a guess at each place, not a record of it.
- **Lights keep time by the clock alone.** What a light shows follows from
  the session's time and the junction's place, so nothing is stored or
  sent but the lamp that is lit. The cycle, yellow and all-red times are
  rules.
- **A driver stops by the rule they already follow.** A stop line is
  something standing in the lane, so the same car-following model brakes
  for it. A yellow light stops only those who can stop in comfort.
- **Turning left gives way** to whoever comes the other way, at lights and
  off a main road. Someone still waiting when the light goes yellow turns
  then. Cars at a new green wait for the junction to clear.
- **Cars drive round corners** on a curve from the stop line to the lane
  they take, at no more than `traffic.corner_m_s`, and slow for it.
- `traffic.junctions` set to 0 puts it all back as it was, without lights.

## Consequences

- `check_junctions`, on a made-up crossing kept busy for four minutes: 181
  crossings, 73 of them after stopping at a sign, the longest wait at a
  sign 24 s, no car moved more than 0.28 m in a tick, and no two were ever
  in the same place.
- On the real streets around Wilshire Boulevard and in the Palisades
  village, a simulated day with twice the usual cars: never nearer than
  2.6 m, middle to middle, where without junctions it was 1.5 m. It drives
  about a quarter less far, having stopped at the lights.
- That day also showed cars being put out on top of others wherever the
  ground is more than 9 m above sea level, which is mended.
- Lights stand at the kerb on their own posts, solid, lit by colour alone:
  they cast no light at night. They are not broken by a crash.
- The junctions with lights are not the real ones. The map source has some
  real signals, which the pipeline could carry later.
- Players may drive through a red light; nobody minds. People on foot
  cross without looking at the lights, and drivers stop for them.
- Two neighbouring servers started at different times show the lights at
  their shared edge at different points of the cycle.
- Roads cut by a tile's edge at a junction are seen as two roads each side
  of it, so a few junctions on edges have no rule.
