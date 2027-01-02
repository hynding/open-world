# 2006: The sea round a place is worked out once for many points

Date: 2027-01-02. Status: accepted.

## Context

Kelp on the water asks for the height of the sea at each corner of each blade in every frame. Under water
among kelp that was 4 ms of a browser's 18 ms a frame, nearly all of it sines.

## Decision

`Ocean::round` works out each train of waves once at a place, and `SeaRound::height_m` gives the height a few
metres from it by turning that on, with a short series in place of a sine and a cosine. It is within 0.3 mm
of `Ocean::height_m`. Kelp asks it once a plant.

## Consequences

The page's own work for a frame under kelp went from 18.3 to 13.8 ms. Whoever needs the sea at many points close together should ask the same way. The server's floating things
keep `Ocean::height_m`, so that what they do stays the same to the last digit.
