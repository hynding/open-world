# 1740: An eighth library of models, for bars, roofs, tables and where goods come in

Date: 2027-01-01. Status: accepted. Adds to 1570.

## Context

The plan asks for some 3,460 models and the library had 1,624. Bars, trucks with goods and people who
quarrel had come to the town, and there was little to drink from, to unload or to stand round. From
the air every flat roof was nearly bare, and tables and desks in homes had nothing on them.

## Decision

- 240 models join the end of the library, in eight themes of the editor, in three languages: bars;
  goods on their way; flat roofs; the airport and the cemetery; schools, hospitals and what shops
  put out; halls; homes, with what lies on their tables; and what is lost in the street, by a pool
  and on shelves.
- 132 of them are kinds of `OutdoorKind`.
- A hall has six of its longer list of rare things, and hotels and offices may have a large one too.
- What lies on a top is found by `on_tops.rs`: for each table, desk or sideboard it holds which part
  of the top is free. A test measures the models, so that nothing lies in the air or in a bowl.
- Tables in bars have something to drink on them and those of restaurants something to eat. A bar
  with room for it has one more thing of its own: a slot machine, a stage to sing on, a mirror ball.
- None shows the mark of a real maker, airline or nation.

## Consequences

- Play messages and built tiles get new versions, as both sides must know the numbers.
- About 1,600 of the plan's models are still to be made.
