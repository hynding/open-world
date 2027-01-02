# Open World Earth: interaction, equipment, people and shops
_Mirrored from the plan document at https://claude.ai/artifact/4pinpTX6cWnNtmNqmEartf on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

Everything the player can touch, carry, buy or talk to is described as data on the object, and one interaction system in the core reads it. New objects, items and shops are added without new code. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## What the player can do

| Area | Capabilities | Core crate | Phase |
| --- | --- | --- | --- |
| Object interaction | Open, close, push, pull, pick up, carry, throw, sit, climb, switch on and off | `ow-interaction` | 3 |
| Equipment | Carry and switch items, wear gear, use tools such as the grappling hook, parachute, jetpack and scuba set | `ow-inventory` | 4 |
| Props | Use loose objects in the world: move them, stack them, attach them, tether them together | `ow-interaction` | 4 |
| People | Greet, talk, trade, hire, follow, provoke, help; people react to what they see and remember it | `ow-agents` | 4 |
| Shops and services | Enter, browse, buy, sell, customise vehicles and clothing, refuel | `ow-economy` | 4 |
| Interiors | Walk into selected buildings through real doors | `ow-world` | 4 |
| Activities | Sports, beach and pier activities, races, jobs | `ow-scenario` | 5 |
| Saved progress | Money, belongings, vehicles, reputation and world changes persist | `ow-session` | 5 |

## Design

- **Affordances.** Each object lists the actions it offers, the conditions for each and the result. The interaction system finds the nearest valid actions and shows a prompt. Characters controlled by AI use the same list.
- **Items as definitions.** An item is a data file: its model, how it is held, what it does when used, and its weight and value. Traversal gear is an item that unlocks a traversal mode.
- **Held objects are physical.** A carried prop is attached with a joint through the physics port, so it collides, has weight and can be knocked away.
- **People with needs and schedules.** Each person has a home, a routine and a small set of needs. They perceive events nearby, react in character, and pass on what they saw.
- **Dialogue behind a port.** Scripted dialogue trees come first. The port also allows a language model adapter later for open conversation.
- **Shops from real places.** [Overture Maps places](https://docs.overturemaps.org/guides/places) lists about 88 million points of interest with a category from roughly 2,300 types, under permissive licences. The pipeline uses the category and location to place a matching shop type in the right building.
- **A simple economy.** Money, prices, stock and wages are values in rule sets. Prices can follow supply and demand or stay fixed.
- **Interiors by building class.** Interiors are generated from templates per class, such as cafe, clothing store or garage, and stream in only when the player approaches a door.

## Conflict and combat

Conflict is a full system built from the same items, physics and behaviour rules as everything else, and its intensity is a rule set setting. It arrives in phase 5.

| Part | Design |
| --- | --- |
| Unarmed and melee | Pushes, grapples, strikes and blocks as actions with reach, timing and force; held props can be used |
| Ranged equipment | Items with original, generic designs; projectiles are simulated with gravity, drag and wind, and stop in or pass through materials by their strength |
| Explosives and fire | Feed the destruction and fire systems; pressure and heat fall off with distance |
| Non-lethal options | Restraint, deterrents, disabling vehicles, de-escalation in conversation |
| Injury | Health by body region, protective gear, first aid, incapacitation before death |
| How people respond | By personality and role: flee, hide, call for help, defend, record |
| Law response | Escalating levels from a warning to a wide search, with real travel times and line of sight |
| Vehicles | Ramming, disabling tyres and engines, pursuit behaviour |

The default rule set keeps depiction restrained: no gore, quick recovery, and consequences that discourage harm to bystanders. Conflict can be reduced or switched off entirely, and a server can raise it.

## Realism and customisation

Real-world behaviour is the default and every rule is editable: carrying capacity, prices, shop opening hours, how people react to the player, and what consequences follow an action. Rule sets and scripts are described in the physics and events plan.

## Decisions

- **Combat and rating.** The conflict system above is built in full so nothing needs rework later. The shipped default aims at a teen-level depiction, and rule sets can lower it to none or raise it.
- **Shop names.** Shops use invented names that fit their category. Real business names and logos are not shown.
- **Conversation.** Scripted dialogue ships first. The dialogue port is defined in phase 0, and a language model adapter is an optional phase 7 addition.
- **Activities for the first region.** Surfing, cycling the beach path, pier rides and arcade, beach volleyball, and fishing from the pier.
