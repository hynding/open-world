# 1861: The badly hurt choose how they go on

Status: accepted
Date: 2027-01-02

## Context

By the rules as shipped nobody dies: the badly hurt wake in a hospital. Going on as somebody else was
there only in worlds whose rule `emergency.death` says so, and then for everybody.

## Decision

- Where nobody dies, a list opens a moment after somebody is badly hurt: a hospital, for a bill;
  near by, sore, for nothing; or on as somebody else near by.
- **Going on as somebody else is asked twice**, as all that was theirs is left behind.
- Whoever chooses nothing is fetched as before, and the key that woke them in a hospital still does.
- `emergency.choice 0` takes the list away. Where one can die the list is not shown: what happens
  there is the rule.

## Consequences

- No save changes: who somebody is was kept already.
