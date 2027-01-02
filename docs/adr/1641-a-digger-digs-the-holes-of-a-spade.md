# 1641: A digger digs the holes of a spade, and does not reshape the ground

Date: 2027-01-01. Status: accepted.

## Context

The plan leaves free reshaping of the ground out of the first release. A digger that cannot dig
would be a toy.

## Decision

- **A digger digs the same holes and throws up the same heaps as a spade**, larger: a bucket is
  `machine.bucket_l` litres and a hole takes `machine.hole_most_l` at most.
- It digs only where a spade goes in: soft ground, not paving, rock or a floor.
- **Earth is not lost**: what is in the bucket makes a heap where it is emptied, and fills a hole it
  is emptied over.
- With a chain round its bucket it lifts as a small crane does.

## Consequences

- Nothing falls into a hole, and no trench, ramp or dam can be made.
- If the ground can be reshaped one day, `dig_out` and `heap_up` are where a digger asks for it.
