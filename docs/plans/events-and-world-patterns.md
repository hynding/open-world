# Open World Earth: events and world patterns
_Mirrored from the plan document at https://claude.ai/artifact/DzRk5S1DUUsJVfVzsuHZZJ on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

The world runs on patterns, which are the rhythms that repeat, and events, which are the things that interrupt them. Both are data, both have causes and consequences, and both carry on whether or not the player is watching. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md) and extends the physics and events plan.

## Patterns

| Rhythm | Patterns |
| --- | --- |
| Daily | Sunrise and sunset, morning and evening commutes, school runs, shop opening hours, lunch and dinner rushes, deliveries, nightlife, quiet hours, street lights, sprinklers |
| Tidal | High and low tide twice a day, tide pool exposure, beach width |
| Weekly | Weekday work and weekend leisure, farmers markets, rubbish collection, street sweeping, weekend beach crowds |
| Seasonal | Summer tourism, school holidays, holiday decorations, rainy season, fire season, whale migration, flowering, day length |
| Yearly | Public holidays, fireworks, races and parades, awards season traffic |
| Long term | Buildings built and replaced, trees growing, wear and repair of roads |

## Event catalogue

| Class | Events | Phase |
| --- | --- | --- |
| Traffic | Collision, breakdown, flat tyre, congestion, road closure, wrong-way driver, pursuit | 4 |
| Emergencies | Building fire, vehicle fire, medical call, ocean rescue, cliff rescue, missing person | 4 |
| Law and order | Offences, disputes, patrols, stops, searches; all configurable | 4 |
| Weather | Storm, heavy rain, flooding, dense fog, heat wave, strong wind, lightning strike | 4 |
| Wildfire | Ignition, spread, spotting, evacuation, containment, burn scar | 5 |
| Ground | Earthquake with aftershocks, landslide, mudflow, sinkhole, tsunami advisory | 7 |
| Infrastructure | Power cut, water main break, signal failure, gas leak, mobile outage, lift failure | 5 |
| Social | Concert, market, marathon, parade, protest, film shoot, street performance, sports match, wedding, festival | 4 |
| Nature | Whale sighting, dolphin pod, grunion run, glowing tide, bee swarm, coyote in a street, fallen tree | 4 |
| Economic | Sales, shortages, price changes, shop opening or closing | 5 |
| Personal | A stranger asking for help, a lost pet, a dropped wallet, an argument | 4 |
| Aviation and marine | Emergency landing, boat in trouble, air show | 5 |

## Anatomy of an event

Every event type is a data file with the same parts.

1. **Trigger.** A simulation condition, a schedule, a chance per hour, a script or a player action.
2. **Conditions.** Place, time, weather and state requirements.
3. **Cast.** The roles to fill, taken from people, vehicles and objects already present.
4. **Stages.** The steps the event moves through, each with its own behaviour.
5. **Effects.** Changes to objects, people, traffic, weather or cell state.
6. **Response.** Which services are called and how they respond.
7. **Aftermath.** Damage, clean-up, repairs, and what people remember.
8. **Follow-on events.** What this event can cause next.

## Chains

Events cause each other through the simulation, not through scripts. A dry, windy day raises fire risk. A fire makes smoke, which lowers visibility and air quality. Evacuation fills the roads. A burnt power line cuts electricity, which stops signals, which slows traffic further. Rain weeks later on the burnt slope raises the chance of a mudflow.

## Emergency response

- Calls are raised by witnesses or sensors and take time to arrive.
- A dispatcher sends the nearest suitable unit from real fire station, police station, lifeguard and hospital locations.
- Units travel by road through real traffic, and traffic yields.
- Each unit type has procedures: hoses and ladders, cordons, treatment and transport, rescue boats.
- Outcomes depend on response time, which the player can help or hinder.

## Pacing

- **A director balances density.** It watches how much is happening near each player and raises or lowers the chance of new events, within the limits of the rule set.
- **The world away from the player is abstract.** Distant events resolve as outcomes without full simulation, and leave their results behind.
- **Caps prevent runaway chains.** Each class has a limit on simultaneous events per area.

## Realism and customisation

Default frequencies aim to match real life, where most days are ordinary. The rule set has a frequency setting per class, can switch any class off, and can schedule specific events. Scenarios are saved sets of events and world states, such as the Palisades fire.

## Edge cases

- An event whose cast is unloaded mid-way continues abstractly and can be rejoined.
- Overlapping events compete for the same emergency units, and the dispatcher prioritises.
- Saving mid-event stores its stage and cast.
- Skipping time resolves scheduled events that would have happened.
- In multiplayer the director considers all players in an area together.
- Depictions of real disasters can be switched off in content settings.

## Decisions

- **Rare disasters.** Earthquakes, tsunami advisories and large wildfires start only from a scenario in the default rule set. A rule set can let them occur on their own at realistic odds.
- **Pace of an ordinary hour.** The director aims for a minor event near the player every two to three minutes and a notable one about every ten. Both are rule set values.
