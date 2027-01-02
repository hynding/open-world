# 2092: What guides tell belongs to a place

Date: 2027-01-02. Status: accepted.

## Context

Guides of tour groups and people who are asked about their town told the same lines everywhere.
Lines about a pier are wrong 30 km from it.

## Decision

`Lore` has lines for places (`LocalLore`: a middle, how far it reaches, its lines) beside the
general ones. A guide tells by turns what is known of the place they stand in and what is true
everywhere. Where no place has lines, only the general ones are told.

## Consequences

- General lines must be true all over the world they ship with.
- The same halt is told of in the same words by the same guide, as before.
