# Open World Earth: edge cases and resilience
_Mirrored from the plan document at https://claude.ai/artifact/4dFyCfXpcsuDWp8oZ9KYQY on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

This register collects the cases that cut across feature areas, with the planned handling for each. Every case becomes a QA test in the phase that builds the feature. Cases specific to one area are listed in that area’s plan. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## World and coordinates

| Case | Handling |
| --- | --- |
| The player reaches the edge of a built region | Detail fades to the global data. Flying continues over coarse terrain with a notice that the area is not built; a player on the ground or in a ground vehicle is turned back with the same notice |
| The globe camera crosses the date line or a pole | Tile addressing and camera maths are tested at both |
| Land below sea level or very high altitude | Height is stored relative to the ellipsoid, not to sea level |
| Coordinates far from the origin | Positions are stored as cell plus offset, and the origin moves with the player |
| Two data sources disagree | The pipeline has a priority order per layer and records every override |
| Source data is missing for an attribute | A rule infers it from class and neighbours, and marks it as inferred |

## Time

| Case | Handling |
| --- | --- |
| Time is skipped or sped up | Every system advances by rule, not by frames |
| Daylight saving and leap days | The calendar uses the standard time zone database |
| A very long session | Counters use 64-bit time; nothing depends on frame count |
| Players in different real time zones | The world has one clock per place, independent of the player’s device |

## Streaming

| Case | Handling |
| --- | --- |
| Teleporting or fast travel | A short transition while the nearest cells load; coarse cells are always present |
| Flying faster than cells load | Requests are predicted from speed and heading; the coarse level provides collision |
| The network drops | The disk or browser cache serves what it has; missing cells stay coarse |
| A cell file is corrupt | Checksums detect it; it is fetched again, then replaced by its parent |
| Tiles and client are different versions | Each tile set names its format version, and the client refuses or migrates |
| Memory budget is reached | Least recently used cells are dropped; the pixel threshold loosens |

## Physics and movement

| Case | Handling |
| --- | --- |
| Fast objects pass through thin walls | Continuous collision checks for fast bodies |
| An object or player falls through the world | A safety volume returns it to the last valid ground |
| The player is stuck | Automatic detection, then a manual unstick action |
| Invalid numbers appear in the simulation | Checked each step; the offending body is reset and logged |
| Large stacks or piles | Bodies at rest sleep; piles merge into static shapes |
| A moving platform, such as a train, boat or lift | Characters and loose objects inherit its movement |
| Two traversal modes triggered at once | A fixed priority order and explicit transitions |
| The player dies or is incapacitated | Rule set decides: respawn, hospital, restart, or continue as another character |

## Living things

| Case | Handling |
| --- | --- |
| A person or animal cannot reach its goal | Re-plan, then choose another goal, then return to the population |
| Crowds exceed the tier’s limit | Excess people are shown as simplified figures or held as numbers |
| An individual the player knows leaves range | They persist with their memory |
| A species or occupation drops to zero | Minimums in the rule set restore it over time |

## Destruction and persistence

| Case | Handling |
| --- | --- |
| Too many pieces | Caps per tier; oldest and smallest settle and merge |
| A damaged cell unloads | Its changes are saved and restored |
| The save grows without limit | Reset rules return minor changes to normal over time |
| A save is interrupted | Written to a new file first; previous save kept |
| Content named in a save no longer exists | Placeholder plus a warning |

## Multiplayer

| Case | Handling |
| --- | --- |
| A client disagrees with the server | Checksums detect it, and the client resynchronises |
| A player disconnects mid-action | The character and vehicle are made safe and held briefly for reconnection |
| High delay or packet loss | Smoothness degrades first; outcomes stay correct |
| Players interfere with each other | Server settings for collisions, damage and protected areas |
| Native and browser players together | The server’s result is final for shared objects |

## Platform

| Case | Handling |
| --- | --- |
| A browser without WebGPU | A clear message naming the supported browsers; no reduced fallback is built |
| The graphics device is lost | Resources are rebuilt and play continues |
| A browser tab goes to the background | The client pauses or catches up on return |
| A device overheats or runs on battery | The governor lowers detail |
| Very small, very large or very wide screens | Layout rules and independent render resolution |
| Storage is full | Caches shrink; saves warn before failing |

## Content, legal and safety

| Case | Handling |
| --- | --- |
| Real business names and logos | Category-based invented names by default |
| Real people | None are depicted; all residents are generated |
| Private homes | Generated from footprints and general style, not from photographs of individual interiors |
| Depiction of a real disaster | Off by default in content settings; scenarios are opt-in |
| Data licences | A licence manifest per tile set and model; builds fail without one |
| Untrusted packages and scripts | Sandbox, permissions and limits |
| Tampered saves in multiplayer | The server holds the authoritative copy |

## Decisions

- **Browsers without WebGPU.** They get a message naming the supported browsers. A fallback for older graphics interfaces would need a second, weaker renderer for a shrinking audience.
- **Death of the character.** In the Realistic preset the character is incapacitated, time advances, and they wake at the nearest hospital with a bill. The Arcade preset respawns nearby at once. A rule set can make death permanent.
- **Unbuilt areas.** Flying over them at coarse detail is allowed; ground play is limited to built regions.
