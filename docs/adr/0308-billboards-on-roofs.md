# 0308: Billboards stand on low roofs by main roads

Status: accepted

## Context

The main roads of Los Angeles are lined with billboards, and the made-up city had none. The map
data does not say where they are. Real advertisements belong to somebody, and naming a real
company would say something about it that is not so.

## Decision

`ow-built` works them out from a tile, as it does porches and machines on roofs. One may stand
on a flat roof 3.5 to 11 m high, on a building with a shop in it, whose end is within 26 m of
the middle of a main road. It is set square to the road so that drivers see it, stays within
the walls and clear of machines, and never stands where helicopters land. A tile has at most
four, at least 130 m apart and 50 m from the edges of the tile, so that two tiles need not
know of each other.

Each side shows one of ten advertisements for companies that do not exist. The words are the
strokes that shop names are made of, and the pictures are a few flat shapes, so nothing is
downloaded.

## Consequences

- Tiles and the messages between players stay as they are: everybody works out the same ones.
- The frame, the walkway and the posts are solid. The picture is drawn in the near look only.
- They are not lit at night.

After dark the pictures are lit: the client draws them once more, a hair before the boards and
without any shade, while the street lights are on. A power cut puts them out.
