# 1491: A step is made of the ground and of the shoe

Date: 2027-01-01. Status: accepted.

## Context

A step sounded of what it fell on alone. Six kinds of footwear on seven grounds would be 42 sounds
to make and to keep.

## Decision

- A guise has one more feature, `Feature::Footwear`: trainers, leather shoes, boots, high heels,
  sandals or bare feet. It is added at the end, so a guise that was kept or sent before stays the
  same person, in trainers.
- The ground and the shoe each have a sound, played together. A table in `play/sound/steps.rs`
  says what each shoe does to the sound of hard ground, soft ground and water, and how loud its
  own part is there. Heels click on a floor and not on sand; a sandal slaps everywhere.
- Townspeople sound like the shoes they are drawn in. What they wear follows from who they are,
  what they do (boots with a uniform, nobody runs in heels) and where (sandals at the beach).
- The player chooses theirs under "Your look".

## Consequences

- Another shoe is one sound and three rows; another ground is one sound.
- Play messages carry one more number in a guise, so their version goes up.
- Footwear is heard and seen only: nobody is slower in heels or hurt by going barefoot.
