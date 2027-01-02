# 0580: Mods bring models, pictures and sounds, and the server never opens them

Status: accepted
Date: 2026-12-30

## Context

A mod was one text file (0480), and what it put up was made of plain solids. People who make things
have models, pictures and sounds already. These are files for a decoder, and whoever wrote them is a
stranger to all who play.

## Decision

- A mod names the files beside it, with names that cannot be paths: `.glb`, `.png`, `.jpg`, `.wav`
  and `.ogg`. A model shows them with `mesh` and `picture` lines, a place sounds with a `sound` line,
  and a script plays one with `play_sound` and `play_sound_at`.
- **The server never decodes a file.** It looks at how large one is and how it begins, and hands out
  the bytes. What is solid, and how it breaks, comes from `piece` and `solid` lines alone. So a file
  made to harm a decoder cannot reach the server through one, two engines that read a file in
  different ways cannot make a recording play back differently, and a server needs no decoders.
- `solid` is a piece that is not seen. Whoever has not had the files yet, or cannot show one, sees the
  solids instead, so nobody walks into what is not there to be seen.
- When a piece breaks, each triangle of what is shown goes with the piece nearest its middle.
- There are limits to all of it: 32 files, 4 MiB each, 8 MiB a mod and 16 MiB a world; 100,000
  corners, 8 pictures of 1,024 dots and 32 materials a file; 96 MiB of pictures and 2,000,000 corners
  for all that stands; 30 seconds a sound, 8 of them decoded at once and 16 played once at a time.
  What goes past one is not shown or heard, with a line in the log, and the world goes on.
- A recording (format 7) holds the files too. Older ones read as before.

## Consequences

- Whoever makes a mod has to write the solids. `--check-mod` offers a line for a model with none.
- A piece breaks off as a grey solid, for the server knows of nothing else.
- Normal maps, animation, skeletons and moving parts are not shown.
- A mod with large files makes large recordings.
