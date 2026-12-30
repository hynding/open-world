# 0891: Saves hold all pets

Status: accepted
Date: 2026-12-30

## Context

A save held one optional dog.

## Decision

`SaveGame.pets` is a list of at most `MAX_KEPT_PETS`, each with its owner, kind, look, name, trust,
place and whether it stays. Saves are version 16. The dog of versions 13 to 15 becomes a pet that
trusts its owner in full.

## Consequences

- An older game does not read the new saves, as with every version.
- A pet is written with the number of its look and name, so a kind's lists may only grow at the end.
