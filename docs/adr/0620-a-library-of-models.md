# 0620: A library of models made in code

Date: 2026-12-30. Status: accepted.

## Context

People, animals, vehicles, trees and buildings had shapes of their own. Everything else did not:
a bat, a crate, a cup and a basketball were each one stretched box, cylinder or ball. The plan
for a model library asks for objects with parts, sizes in metres, a budget of triangles and a
licence that is known, usable by the world, by items and by mods alike.

## Decision

- A new core crate, `ow-props`, holds the models. It comes after `ow-geo` and before `ow-built`
  and `ow-inventory`, so that what stands in streets and what is carried share them.
- A model is code: a few dozen calls that put bevelled boxes, turned shapes, bent pipes, balls
  and cut plates together. No file is fetched, nothing has a licence of somebody else, and a
  model is the same bytes on every platform.
- `Prop` names them all by a word and a number. A test holds each to 3,000 triangles, to the size
  it says, to faces that look out and to a volume above zero. New ones go at the end.
- Each model takes one main colour from whoever shows it. What has a colour of its own, such as a
  rubber grip or a white cross, keeps it.
- `PrimitiveShape::Prop` shows one, stretched to the size sent with it, like any other shape. A
  client makes one mesh for each model and colour and draws all that are alike with it.
- Crates, balls, shop counters, the tables of market stalls and the cases of street musicians are
  shown with them, and nearly every item.
- An item is given a model by its `look` line: `look skateboard 0.21 0.1 0.8 0.5 0.1 0.1`. So a
  mod can use any of them, too.

## Consequences

- Play messages go to version 82.
- The server knows a model's word and size only. What things collide with is as it was.
- A client goes round what it is shown before the server answers. `PrimitiveShape::is_like_a_box`
  says which looks count: every model but balls, and every broken piece but leaves.
- A model from a file stays possible (ADRs 0580 to 0582) for mods; these need none.
