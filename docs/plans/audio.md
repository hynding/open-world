# Open World Earth: audio
_Mirrored from the plan document at https://claude.ai/artifact/6AuynoDAvTMv5LyW53Vmyr on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

Sound is produced from what the simulation does: the core emits sound events with a material, an energy and a place, and the audio adapter turns them into what the player hears in that space. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Features

| Feature | Sub-features | Phase |
| --- | --- | --- |
| Positioned sound | Direction, distance falloff, head-related filtering for headphones | 3 |
| Ambience | Layers by habitat, time of day, weather and crowd density: surf, wind, city hum, birds at dawn, crickets at night | 3 |
| Physical sounds | Impacts, scrapes, rolls and breaks chosen by the two materials and scaled by energy | 3 |
| Footsteps and movement | By ground material, wetness, speed and footwear; clothing and gear rustle | 3 |
| Vehicles | Engine sound built from speed and load, tyres by surface, wind noise, horns, sirens, pitch shift as they pass | 3 |
| Water | Waves by size and shore type, splashes, rain on each surface, underwater muffling | 4 |
| Weather | Wind through trees and buildings, rain, thunder delayed by distance | 4 |
| Occlusion and echo | Sound blocked by walls, carried through doors, reverberation by room size and by canyon or street | 4 |
| Voices | Conversation lines, short reactions, crowd murmur, announcements | 4 |
| Animals | Calls by species, time and behaviour | 4 |
| Music | In-world sources such as radios, shops and performers; optional score | 4 |
| Interface sounds | Menus, prompts, notifications | 3 |
| Destruction | Breaking, collapse, fire crackle, debris by material | 5 |
| Voice chat | Positioned player voices in multiplayer, through a port | 6 |

## Design

- **Events, not files.** The core says what happened, such as steel hitting concrete at a given energy. The adapter owns the recordings and the mix.
- **Sound sets per material pair.** A table maps material pairs and energy ranges to sounds, so every new object sounds right without extra work.
- **Speed of sound.** Distant thunder, explosions and aircraft arrive late by the real delay.
- **A voice budget.** Each tier limits simultaneous sounds. Quiet and distant ones are dropped or merged into ambience first.
- **Streaming.** Long sounds stream; short ones load with the cell that uses them.
- **First adapter.** Kira, with [Steam Audio](https://partner.steamgames.com/doc/features/steam_audio?language=english) as a candidate for occlusion and reverberation, since it is open source.
- **Reference.** Precomputed sound propagation as in [Raghuvanshi and Snyder](https://www.microsoft.com/en-us/research/publication/parametric-directional-coding-precomputed-sound-propagation/) is a later option for baked acoustics per cell.

## Content

The library is planned at about 3,000 sounds by phase 7, sourced from open libraries with clear licences and from new recordings. Music in the world must be original or openly licensed.

## Realism and customisation

Defaults follow real loudness relationships, with a comfortable overall range. Settings give separate volumes for voices, effects, ambience and music, a night mode with reduced range, and mono output.

## Edge cases

- Browsers block sound until the player clicks, so the first interaction starts audio.
- Hundreds of pieces breaking at once are merged into a few layered sounds.
- Fast vehicles passing need pitch shift without artefacts.
- Crossing the water surface or a doorway changes filtering smoothly.
- Important sounds also raise a caption for players who cannot hear them.

## Decisions

- **Radio.** Vehicles get radio stations in phase 4, filled only with original or openly licensed music and invented presenters.
- **Spoken lines.** Text with subtitles and short wordless reactions first. Generated speech is an optional adapter on the voice port, and recorded actors are a later content decision.
