# 1871: Under the larger streets lie sewers, and under the others storm drains

Status: accepted
Date: 2027-01-02

## Context

The plan names sewers with mains, access points and rare events. Players climb down under the iron
covers into storm drains already, and covers, chambers and drains follow from the tile.

## Decision

- What is under a cover follows from the kind of its road (`Pipe::under`): a sewer main under the
  larger streets, a storm drain under the others. No tile changes. A drain never leads into a sewer,
  which lies deeper, so the two pass over each other.
- Sewers go by the rules under `sewers`: some chambers have rats, which run, or foul air, which harms
  whoever stays. Rain hardly keeps anybody out.
- Now and then one is blocked. Its water comes up through a cover in the street, and a player who
  climbs down under the next one and breaks up what blocks it is paid. In the end the city clears it.

## Consequences

- There is one more activity, `InSewer`. Whoever asks whether a player is under the street uses
  `PlayerActivity::is_under_street`.
- A blocked sewer is not kept in a save.
