# 1840: Cars whose ways do not cross go through a junction together

Status: accepted
Date: 2027-01-02

## Context

Experiments counted how many vehicles get through a junction with lights while a lane that has
waited there has green: 860 to 1,010 an hour and lane. Real lanes pass about 1,900 with a long line
and nothing in the way, and by the usual reductions some 1,000 to 1,400 where the lines are short and
drivers who turn left share the lane. Looking at the
first in line showed why: for a quarter of the green they stood at the line to turn left, with
everybody behind them, and at stop signs only one car at a time was in the junction.

## Decision

- How a car goes through a junction is a `Movement` (`ow_traffic`), from one direction to another.
  Two that do not cross do not wait for each other, at signs and when turning right on red. A car
  whose way is not known is in everybody's.
- The first who turns left on green drives out into the junction and waits there, short of the
  middle of the road. When the light changes, those who still stand on the other side stay, and
  the one who waits gets round. The next one waits at the line.
- Where a lane is wide enough for two cars, whoever turns left keeps to the left of it before the
  line, and those behind go by on the right.
- Turning left across others takes a gap of 0.85 of what falling in with them takes.
- A car past most of its way, and one with no room beyond the junction, holds nobody up.

## Consequences

- In the same hour and place a lane passes 1,160 vehicles an hour of green and not 1,010, and with
  twice the traffic 1,060 and not 860. While nothing holds the line up it is about 1,450, with the
  two or three seconds that the first takes to set off.
- The gap between two cars that set off is that of `traffic.headway_s`, as before. Nothing was made
  quicker than drivers are, and no rule was added.
- A junction where the lights are out is still one where everybody stops.
- There are no lanes or arrows for turning left. Where many do, real roads have them and still pass
  more.
