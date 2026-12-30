# 0741: The game opens with the ways to begin, and the menu says what there is to do

Status: accepted. Builds on 0470, 0640 and 0673.
Date: 2026-12-30

## Context

The game opened on a view of the bay whose one line named three controls and left out the one
that steps into the world. Whoever found it landed wherever the view pointed, often on an empty
hillside. Missions call out only to those who pass within 18 m, so most were never found, and a
returning player had to dig for the game they left.

## Decision

- If the host says so (`Newcomers::welcome`), the first thing shown is a short list: go on with
  the saved game if there is one, step in and be shown how to play, step in alone, the settings,
  or look at the world from above.
- Stepping in from this list leads to the host's start for new players. Enter still steps in
  where one looks.
- Whoever joins a world of others is asked once, after two seconds of standing in it, if they
  want to be shown round. Their answer is kept with their settings.
- "Things to do" takes the place of "Challenges" on the first page of the menu and holds it:
  first steps, challenges, the four nearest things to do and two farther off, each with how far
  it is. Choosing one draws the way.

## Consequences

- The list costs a returning player one press, and the challenges are one press further away.
  U still opens them at once.
- The host names the things to do in a few words; they are translated like all others.
- A world without a list of them has first steps and challenges there.
