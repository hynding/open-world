# 2160: Each group has its own run of a mission

Status: accepted
Date: 2027-01-02

## Context

A mission that somebody in the town offers was one thing on a server: whoever took it on had it, with
their friends (0771), and until they were through nobody else could begin it. On a busy server most
people found the story taken. Missions that players make were already separate for each who began one.

## Decision

- **What is offered is never used up.** A mission stands where it is offered, for everybody. Whoever
  takes it on begins a **run** of it: its own people, things, objects and vehicles, its own steps,
  choices and ending. Whoever offered it goes along into the run as they stand, and is there again for
  the next to come by.
- **A group is whoever leads a run and the friends with them**, as before. Two friends who stand there
  together and both say yes are on one run. A friend who is only being asked about it while the other
  begins is on it with them.
- **`missions.groups_most`** says how many groups can be on the same mission at once. At 1 the next has
  to wait, as it was. Once it is full the phone says that somebody else is on it, and nobody offers it.
- **Every kind of mission is the same in this**: those of the story, those on the street or by phone,
  those of mods, and those made in the game, which had runs already and now have the same kind.
- **The first run of a mission is what a check or a tool reads** in `MissionWatch.missions`, as before.
  `MissionWatch.runs` has all that are on.

## Consequences

- Nobody waits for the story. What they see of the others on it is 2161, what of it changes the world
  everybody shares is 2162, and how a run goes on over a restart or to another server is 2163.
- What a mission costs a server grows with the groups on it. Its people are put out only near those who
  are on the run, so groups far apart cost little to one another.
- Measured on a real town with automatic players on one mission that all began at one place: eight in one
  group took 1.8 ms a step and 41 kB/s each, eight by themselves 1.9 ms and 40 kB/s, and sixteen by
  themselves 2.8 ms and 40 kB/s, and all of them came to its end. So 16 is what the rule begins with.
  `attempt_mission_by_groups` does this for any mission.
- When whoever offered a mission stands at their place at the end of a run, they offer it again at once.
  Otherwise they go about their day, and the group does not meet a second one of them meanwhile.
