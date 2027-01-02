# 1352: Pictures in KTX2 files may stay in the blocks a graphics card reads

Status: accepted
Date: 2027-01-01

## Context

A PNG of 1,024 by 1,024 dots takes 5.3 MiB where it is drawn. KTX2 files with Basis Universal
pictures can be turned into the blocks of any graphics card in a moment, which take an eighth of
that.

## Decision

- The codec port gets `decode_picture` with a `PictureAsk`: the largest size, and the kind of block
  the renderer draws, if any. A codec gives blocks where it can, and plain dots otherwise. What an
  adapter does not know, it refuses as before; the default passes the ask to `decode_image`.
- `ModelLimits.blocks` passes the same through the model port, for pictures in models.
- Mods may bring `.ktx2` pictures, and models that have them inside.

## Consequences

- One file serves every graphics card, desktop and browser.
- A picture is taken in blocks only with all its smaller copies, sides that are multiples of four
  and no holes; else it is plain dots, and looks the same.
