# 0161: People have bodies, looks and a walk

Date: 2026-12-25. Status: accepted.

## Context

A person was five boxes and slid along the pavement without moving a leg.
There is no model library yet, and the plan has animation as data: the core
says what someone does and the client works out how it looks.

## Decision

- A body is fourteen rounded parts that hang on its joints: hips, chest, head,
  hair, and for each side an upper arm, forearm with hand, thigh, shin and
  shoe. `ow-runtime` makes them from rings and ellipsoids. Everybody shares
  the meshes; the material gives each part its colour.
- Skin, hair and trousers come from the entity's number, so someone looks the
  same to everybody and for as long as they are there. The shirt is still the
  colour the server sends. A dark uniform has trousers of the same cloth.
- The client moves the joints. How far someone has come turns their stride,
  and a foot on the ground goes back as fast as the body goes on. Between 1.9
  and 3.2 m/s a walk becomes a run. Nothing of it is sent.
- Whoever strikes, guards, sits, steers, surfs, falls, hangs under a parachute
  or flies a jetpack has a pose. Changes of pose take a seventh of a second.
- The server says who is in the water with a figure of its own, `Swimming`.
  They tread water with their face out, and do the crawl under way.
- People within 45 m of the player, 48 at the most, are drawn part by part.
  Those further off are one mesh, standing, with the same looks.

## Consequences

- Nobody's clothes or face says who they are to the game: looks are only seen.
- A person near costs fourteen instances in place of one. They share meshes
  and materials, which the renderers draw together.
- Someone lying limp has the same arms, legs and clothes: the server names each
  part, and the client takes the looks of the nearest trunk.
- When models arrive they take the place of the parts, and the poses stay.
