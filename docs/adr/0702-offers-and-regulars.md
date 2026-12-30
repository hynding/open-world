# 0702: A shop has an offer of the day and a price for regulars

Status: accepted. Builds on the moving prices of shops.
Date: 2026-12-30

## Context

Every shop of a kind asked the same of everyone, and there was no reason to come back to one.

## Decision

- Each shop puts up one line of its stock each day at 30 per cent off. Which one follows from
  the shop and the day, so nothing is saved or sent.
- A keeper who knows the player well takes 10 per cent off. An owner pays 60 per cent.
- The least of these holds; they are not added up. No price goes below what a shop gives
  for the same thing, so nothing can be sold back at a gain.

## Consequences

- `Shop::asks_cents` is the one place that says what somebody pays.
- A check that counts on a price sets `economy.offer_share` to 0.
