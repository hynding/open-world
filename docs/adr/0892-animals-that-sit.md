# 0892: Animals that sit

Status: accepted
Date: 2026-12-30

## Context

A dog that sat was drawn standing with its whole body tipped back.

## Decision

Four-legged animals that are given nose-up by more than 0.3 rad are drawn on their haunches: the
hind legs fold, the back slopes and the head stays level. The transform already says it, so no message
changes, and no ground is that steep under an animal that stands.

## Consequences

- Every kind drawn as a four-legged animal can sit. Lying down has no pose yet.
