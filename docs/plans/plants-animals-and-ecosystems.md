# Open World Earth: plants, animals and ecosystems
_Mirrored from the plan document at https://claude.ai/artifact/HB1Dz66KxDTncfWrRopMGP on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

Plants and animals are simulated as populations tied to habitat, season and each other, and shown as individuals only near the player. The species are the ones that live on this coast. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Habitats

The pipeline maps each patch of ground to a habitat from land cover data, slope, distance to water and land use. The habitat decides which species appear.

| Habitat | Where | Typical plants |
| --- | --- | --- |
| Urban streets and gardens | Santa Monica, Palisades neighbourhoods | Palms, jacaranda, ficus, eucalyptus, coral trees, lawns, hedges, bougainvillea |
| Coastal sage scrub | Bluffs and lower slopes | Sagebrush, buckwheat, sage, lemonade berry |
| Chaparral | Santa Monica Mountains slopes | Chamise, ceanothus, manzanita, toyon, scrub oak |
| Oak and sycamore woodland | Canyon floors | Coast live oak, sycamore, bay laurel, poison oak |
| Creekside | Canyon creeks | Willow, mule fat, reeds |
| Beach and dune | Sand above the tide line | Dune grasses, sand verbena, ice plant |
| Rocky shore and tide pools | Rock outcrops | Seaweeds, anemones, mussels |
| Kelp forest and reef | Offshore rock | Giant kelp, sea grasses |
| Sandy sea floor | Most of the bay | Sparse; eelgrass beds |

## Plant features

| Feature | Sub-features | Phase |
| --- | --- | --- |
| Placement | Street trees from city tree records where available; natural plants scattered by habitat rules | 2 |
| Detail levels | Full model, simplified model, flat stand-in, then colour in the terrain | 2 |
| Wind response | Sway of trunk, branch and leaf from the wind field | 4 |
| Seasons | Leaf drop, flowering such as jacaranda in late spring, dry and green hillsides | 4 |
| Growth | Seedling to mature size over simulated years; regrowth after cutting or fire | 5 |
| Interaction | Push through grass and brush, climb trees, pick fruit and flowers, cut and fell | 4 |
| Fuel | Each plant type has a fuel load and moisture that fire reads | 5 |
| Damage | Broken branches, fallen trunks, burnt remains, trampled grass | 5 |

## Animals

| Group | Species planned | Behaviour notes |
| --- | --- | --- |
| Wild mammals | Coyote, mule deer, bobcat, mountain lion, raccoon, opossum, skunk, squirrel, rabbit, bats | Mostly active at dawn, dusk and night; avoid people; cross roads |
| Pets and working animals | Dogs, cats, horses | Tied to an owner or a stable; dogs on walks and at the beach where allowed |
| Land birds | Pigeons, crows, sparrows, hummingbirds, hawks, owls, wild parrots | Flock, perch, scatter when approached; hawks soar on rising air |
| Shore and sea birds | Gulls, pelicans, cormorants, sandpipers, herons, terns | Follow the tide line, dive for fish, gather on the pier |
| Marine mammals | Dolphins, sea lions, harbour seals, grey whales in season | Dolphins travel along the surf line; whales pass offshore in winter and spring |
| Fish and rays | Garibaldi, leopard shark, bat ray, schooling fish, halibut | Schools as a single flock; larger fish as individuals |
| Shore life | Crabs, lobsters, sea stars, anemones, jellyfish, grunion | Tide pools; grunion come ashore to spawn on certain spring and summer nights |
| Reptiles and amphibians | Fence lizards, rattlesnakes, gopher snakes, tree frogs | Bask in sun, hide in heat; rattlesnakes warn before striking |
| Insects | Butterflies including monarchs, bees, dragonflies, flies, moths, crickets | Shown as small flocks and heard at night |

## Animal features

| Feature | Sub-features | Phase |
| --- | --- | --- |
| Needs | Hunger, thirst, rest and safety drive what each animal does | 4 |
| Daily rhythm | Active hours by species; roosting and denning | 4 |
| Movement | Walk, run, climb, swim, fly, soar, dive; flocking and schooling | 4 |
| Senses | Sight, hearing and smell with ranges; reaction to noise, vehicles and fire | 4 |
| Relations | Predators hunt prey; herds and packs; parents and young; territory | 4 |
| Player interaction | Watch, photograph, feed, pet, ride a horse, fish, be warned off or bitten | 4 |
| Populations | Numbers per habitat rise and fall with food, season, weather and events | 4 |
| Migration | Seasonal arrivals such as whales and monarchs | 4 |
| Harm and recovery | Animals flee fire and flood; habitat and numbers recover over time | 5 |

## Design

- **Three levels of simulation.** Near the player each animal is an individual with needs and senses. At middle distance a flock or herd is one unit. Far away only population numbers per habitat are tracked.
- **Populations first.** The core stores how many of each species a habitat holds. Individuals are drawn from that number when the player approaches and returned to it when they leave.
- **Food web as data.** Who eats what, and how fast each species breeds, is a table in the rule set. Limits stop any species dying out or exploding by accident.
- **Shared behaviour code.** Animals use the same needs, senses and movement systems as people, with different data.
- **Flocking.** Flocks and schools follow the separation, alignment and cohesion rules that Craig Reynolds introduced for simulated flocks, and share crowd avoidance with the people plan.

## Realism and customisation

Defaults are real species in real habitats at believable densities. The rule set can change densities, turn dangerous animals off, set whether animals can be harmed, and add or remove species.

## Edge cases

- Animals on roads must be seen by drivers, and collisions have consequences for both.
- An individual the player has interacted with is remembered instead of being returned to the population count.
- Animals must not appear or vanish in view; they enter and leave from cover or beyond sight.
- Land animals that fall into water swim or drown by species; birds do not get trapped indoors.
- Flocks in multiplayer are generated from a shared seed so everyone sees the same birds.
- Fire, flood and destruction remove habitat, and the population count must follow.

## Decisions

- **Harm to animals.** Animals can be hurt by accidents, fire and predators, as in life, shown without gore. Hunting is not an activity. Fishing is, with catch and release as the default.
- **Pets.** The player can own a pet from phase 5, starting with a dog that follows, waits and reacts.
