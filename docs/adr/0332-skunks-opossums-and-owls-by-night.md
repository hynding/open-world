# 0332: Skunks, opossums and owls are about by night

Date: 2026-12-29. Status: accepted.

## Context

At night the town had only raccoons and the hills no bird at all, and no small animal did anything
to a player who walked up to it.

## Decision

- Some of the places where a raccoon might be have a skunk or an opossum instead, and some where a
  hawk might be have an owl, as bobcats already take the place of coyotes. So all other animals
  stay where they were. `wildlife.skunk_share`, `opossum_share` and `owl_share` say how many.
- An owl hunts low over the hills at night. It is drawn as any bird is, and hoots.
- A skunk sprays a player on foot who comes within 2.4 m. They smell of it for four minutes, or
  until they have been a few seconds in the water: people turn round rather than pass them, and no
  shop serves them. The rules are under `skunk`.

## Consequences

- Two new figures, so play messages change with version 76.
- The smell is not saved: it is gone when a session is taken up again.
