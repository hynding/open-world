# 1024: Whom a player does not hear goes with them to the next server

Date: 2026-12-31. Status: accepted.

## Context

Mutes and blocks were kept by the server they were made on. Whoever walked over to a neighbouring
server heard everyone again.

## Decision

A `Handover` carries the private numbers of the devices its player has muted and blocked, up to 256
of each. They replace what the new server knew of that player from an earlier visit. Only the
servers of one map ever see them.

## Consequences

Someone whose device has no number is known by their connection alone, and cannot be told again on
another server. Servers that share no map share no lists.
