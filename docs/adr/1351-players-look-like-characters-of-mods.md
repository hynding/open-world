# 1351: Players can look like characters that mods bring

Status: accepted
Date: 2027-01-01

## Context

VRM is the open format of figures for games and video calls, and many people have one of
themselves. A mod could bring models for things, and nobody could be one.

## Decision

- A mod says `character NAME FILE`, with a `.vrm` among its files. Whoever plays in that world may
  choose it on the third page of "Your look", and everybody there sees them so.
- **How somebody looks is still one `Guise`.** It gains the number of a character among those of
  the world's mods, in the order they are laid over each other. What else the guise says stays as it
  was, and is how they look to whoever cannot show the character. Play messages are at version 113.
- **The server only counts.** It lets through the number of a character that is there and takes
  away any other. It never opens the file (0580).
- The choice is kept by the names of the mod and the character, not by the number, so it holds
  from world to world and is set aside where the mod is not.
- **A character changes nothing but looks.** Somebody three metres high in the file is drawn as tall
  as any person, is hit where any person is and passes through the same doors.
- A client makes a character ready only once somebody near looks like it. There is room for 80,000
  corners, 16 pictures and 24 MiB of pictures in one, and 64 MiB and 400,000 corners in all.

## Consequences

- Nobody has an edge over others by being small or hard to see.
- A character cannot be had without its file reaching every player there, so whoever may not pass
  one on should not play with it in company. The tool that makes such a mod says so (1354).
- Somebody who lies limp after a fall is drawn in stiff parts as an ordinary person.
