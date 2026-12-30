# 0871: Ground pictures in blocks

Date: 2026-12-30. Status: accepted.

## Context

Half of a tab's tiles was terrain, and most of that the pictures laid on the
ground. Graphics cards read pictures from blocks of four by four dots, in an
eighth of the memory. Which kind of block differs: BC1 on computers, ETC2 on
phones.

## Decision

- An adapter names the kind it takes in `RenderCapabilities::block_pictures`.
  `TextureFormat::Blocks` carries such a picture with all its smaller copies,
  since a card cannot make those itself. Any other kind is refused.
- `ow-runtime` makes the blocks (`blocks.rs`), with the standard library only.
  In a page the helpers do it, with the rest of the work on the ground.
- Only a browser tab packs its pictures. Elsewhere there is memory enough, and
  they stay exactly as they were.

## Consequences

- Terrain on busy streets takes 66 to 85 MB instead of 135 to 149.
- Blocks keep four colours for sixteen dots. Ground is soft enough for that.
  Pictures with writing or sharp edges should stay as they are.
- The tiles on disk and on the way are unchanged.
