# 1963: Ambulance crews put tape round whoever lies in a street

Status: accepted
Date: 2027-01-02

## Context

Fire crews close off where they work (1822). Where an ambulance stood with somebody who lay in the
street, traffic went round the patient and the crew at arm's length.

## Decision

- A crew that gets out of its ambulance closes off 7 m round a patient who lies in a street
  (`cordon.ambulance_radius_m`, 0 for never), with the same tape and the same rules for traffic and
  people on foot as a fire crew. On a pavement or in a park it puts up none.
- It is taken down as the patient is on their feet, or when the call ends in any other way.
- Each cordon has a radius of its own. The patient and whoever gives first aid are not told to leave.

## Consequences

- The police put up none yet.
