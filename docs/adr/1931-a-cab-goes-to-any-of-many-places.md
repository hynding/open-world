# 1931: A cab goes to any of many places

Date: 2027-01-02. Status: accepted.

## Context

The phone offered the eight nearest places a cab goes to. In a world as large as a city that never
leads anywhere new: from home the eight nearest are all at home.

## Decision

- **With more than eight places the list has pages**: seven places on each, nearest first, and a line
  that leads to those farther away, and from the last page back to the nearest.
- **With eight or fewer nothing changes.**

## Consequences

- No message changes: a phone is lines of text, and the player answers with the number of one.
