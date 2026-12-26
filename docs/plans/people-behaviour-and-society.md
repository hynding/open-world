# Open World Earth: people, behaviour and society
_Mirrored from the plan document at https://claude.ai/artifact/BJNtnekwguhZ3y67fDxiYP on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

The population is generated from public statistics, and each person has a home, an occupation, a schedule, needs and a memory. Everyone is fictional: no real individual is depicted. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Features

| Feature | Sub-features | Phase |
| --- | --- | --- |
| Population | Ages, households and occupations matched to public census figures for each neighbourhood; visitors and tourists by season | 4 |
| Identity | Name, appearance from combined body, face, hair and clothing parts, voice, home, workplace, vehicle | 4 |
| Personality | A few traits such as boldness, friendliness and patience that bias every decision | 4 |
| Schedule | Sleep, commute, work or school, meals, errands, leisure; weekday and weekend patterns | 4 |
| Needs | Hunger, rest, comfort, safety, social contact, money | 4 |
| Senses and memory | Sight, hearing, attention; remembers people and events; tells others | 4 |
| Walking | Paths, sidewalks, crossings, queues, avoiding others, groups walking together | 3 |
| Using the world | Sit, eat, shop, carry, open doors, use phones, exercise, swim, sunbathe, surf, cycle | 4 |
| Driving | The same vehicles as the player; obeys or bends traffic rules by personality | 4 |
| Conversation | Greetings, small talk, trade, requests, arguments; scripted first | 4 |
| Reactions | Curiosity, fear, anger, helpfulness; flee, hide, film, call for help, intervene | 4 |
| Groups | Families, couples, friends, tour groups, teams, crowds | 4 |
| Occupations | Working roles that do their job: shop staff, drivers, lifeguards, police, firefighters, paramedics, builders, cleaners, street performers | 4 |
| Services | Emergency calls are dispatched from real station locations and respond by road | 4 |
| Rules and consequences | Laws, enforcement and penalties, all set in the rule set | 4 |
| Reputation and relationships | People remember how the player treated them; friends, rivals, employers | 5 |
| Life events | People move, change jobs, age over simulated years | 7 |

## How a person decides

Each layer narrows the choice for the next, which keeps thousands of people cheap to run.

1. **Population.** Statistics say how many people of each kind are in an area at this hour.
2. **Schedule.** The person’s routine says what they should be doing now.
3. **Goal.** Needs and events can override the routine, scored by urgency.
4. **Plan.** A planner picks the actions that reach the goal, using the affordances objects offer.
5. **Route.** Navigation finds the way on foot, by car or by transit.
6. **Movement.** Local avoidance keeps people from colliding.
7. **Animation.** The body moves to match.

## Levels of simulation

| Distance | What is simulated |
| --- | --- |
| Near the player | Full senses, needs, planning and animation, for roughly 100 to 200 people on a high tier |
| Middle distance | Schedule and route only, simple animation |
| Far | Counts per area and flows between areas |

Anyone the player has dealt with becomes a persistent individual and keeps their memory when out of range.

## References

| Topic | Source |
| --- | --- |
| Crowd movement | [Helbing and Molnár, Social force model for pedestrian dynamics](https://arxiv.org/abs/cond-mat/9805244); [van den Berg and others, reciprocal collision avoidance](https://gamma.cs.unc.edu/RVO2/) |
| Action planning | [Orkin, Three States and a Plan](https://pages.cs.wisc.edu/~dyer/cs540/handouts/gdc2006_orkin_jeff_fear.pdf) |
| Driving behaviour | [Treiber, Hennecke and Helbing, the intelligent driver model](https://arxiv.org/abs/cond-mat/0002177) |
| Traffic at city scale | [Eclipse SUMO](https://sumo.dlr.de/docs/SUMO_at_a_Glance.html), open source, used as a reference and for validation |
| Animation | [Holden and others, Learned Motion Matching](https://www.theorangeduck.com/page/learned-motion-matching) |

## Realism and customisation

Defaults aim for believable daily life. The rule set controls population density, how readily people react, what the laws are and how they are enforced, and which occupations exist. Dialogue sits behind a port, so scripted lines can later be joined by a language model.

## Edge cases

- A person stuck against an obstacle is detected and re-routed, then moved if still stuck.
- When a cell unloads, people in it continue on their schedule as numbers and reappear in the right place.
- Skipping time moves everyone to where their schedule puts them.
- If a person with an essential job is absent, a replacement fills the role so services keep working.
- Dense crowds slow down and stop before they overlap.
- In multiplayer, what a witness saw is tracked per player.
- Passengers and drivers are handled when their vehicle is destroyed, parked or unloaded.

## Decisions

- **Social conditions.** The population reflects the area’s broad mix of ages, households and occupations, shown respectfully. No group is caricatured or singled out. Hardship such as homelessness is left out of the first release and revisited with Steve before it is depicted.
- **Children.** Not simulated as individuals in the first release, which is common practice and removes any risk of harm to child characters. Schools and school-run traffic still appear as buildings and patterns.
- **Law enforcement.** Proportionate by default: a warning for minor offences, escalating with severity and persistence. Strictness is a rule set value.
- **Open conversation.** Scripted first; a language model adapter is optional in phase 7 through the dialogue port.
