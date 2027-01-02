# 1880: A material says what it is of

Date: 2027-01-02. Status: accepted.

## Context

People, clothes and cars had one plain colour each. From close by a shirt, an arm and the paint of a car
looked like the same plastic. Pictures on them would take memory, of which a busy street in a browser
has none to spare.

## Decision

- `MaterialDesc::finish` names what a surface is of: skin, cloth, denim, hair, lacquer or clear glass
  (`Finish`). A renderer works out what that looks like from close by from the place on the mesh, without
  a picture. One that cannot draws the plain colour, which is never wrong.
- The parts of a body say their own finish (`Part::finish`, `Looks::finish`). Trousers of the first three
  colours are denim.
- Under `Finish::Lacquer` a vertex whose alpha is 0 has no coat: tyres, seals and what is within a car.
  The presenter tells rubber by its colour (`is_rubber`).
  Dust on a car dulls the coat by lowering that alpha (`soil`). How dirty the whole car is stays in the
  strength of its paint, as decision record 1752 has it, and is taken out before the mesh is made.
- Glass has to blend. The port refuses it otherwise.
- At the lowest quality, and for people drawn as from afar, no finish is asked for.

## Consequences

A street needs up to five more materials for all its people, where there was one for each colour. No mesh,
tile, save or message changed. The wgpu adapter draws plain colours, as before.
