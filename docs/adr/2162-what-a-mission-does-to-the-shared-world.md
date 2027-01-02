# 2162: What a mission does to the shared world

Status: accepted
Date: 2027-01-02

## Context

A mission can change the weather, the hour, or have something happen such as a power cut. There is one
sky and one town for everybody. With one group at a time, the last to ask had it. Now several groups can
ask at once, each for something else or for the same again.

## Decision

- **The town is shared.** What breaks stays broken for all, traffic is the same for all, and whoever
  drives into somebody hits them. What a raid breaks is an object of the run, and broken for that group
  alone.
- **Weather**: the first run to ask has the weather it wants until it is over or wants it no more. Then
  it is as the next wants it, and after the last as it was before. A mission that goes wrong only takes
  back its own wish.
- **The hour** is turned by one run at a time. While one that turned it is on, the others go on by the
  hour it is.
- **Happenings**: what one group's mission had happen in the last ten minutes does not happen again for
  another's. The same group can have it again.
- **Directed traffic**: two groups at one junction have it go as the first says, and every car counts for
  both.

## Consequences

- No second earthquake comes because a second group got as far. They are told the same and go on.
- A mission cannot rely on its weather or its hour where others play. None shipped asks for it as a goal.
- On a server the missions that players make still do none of this unless the rules let them.
