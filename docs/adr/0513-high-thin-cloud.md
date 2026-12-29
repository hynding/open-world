# 0513: High thin cloud takes the colours of the sun

Date: 2026-12-29. Status: accepted.

## Context

A clear sky was empty, and at sunset nothing in it turned red but the air round the sun.

## Decision

- `high_cloud` says how much ice cloud there is far above the weather at a moment: none about a
  third of the time. It is the same for everyone and dims nothing.
- The client draws it as streaks at 8.5 km (`earth/wisps.rs`). Up there the sun sets some
  minutes later, so they turn orange and then red after it is gone from the ground, and go dark
  last.

## Consequences

- It is a picture on a sheet: it is not drawn for whoever flies higher than 8 km.
- Without weather, as in the globe and the still views, there is none.
