# 1650: A mission has things to do side by side

Status: accepted
Date: 2027-01-01

## Context

A mission went from one step to the next, so friends who shared one followed each other about. An
emergency for eight needs eight things to do at once.

## Decision

- **`step tasks`** is over when all `task` lines after it are done, or as many as it asks for.
- **Each player has a task of their own**: the nearest that nobody else is at. One they stand beside
  becomes theirs, and the phone's Jobs page gives them another.
- **What a task does** is done for whoever did it, so points and things handed over go to them.
- `way` lines lead out of such a step as out of any other.

## Consequences

- One player alone can do every task, one after another.
- A limit on time is what makes a mission need several. The checks play one with eight.
