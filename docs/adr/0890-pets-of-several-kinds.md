# 0890: Pets of several kinds, and several at once

Status: accepted
Date: 2026-12-30

## Context

A player could own one dog, the stray near the start, and no other animal (LIF-09).

## Decision

- **One pet for all kinds.** `ow_wildlife::Pet` is the state machine the dog had. What differs from
  kind to kind is in `Habits`: how fast it goes, how near it keeps, whether it wades, flies,
  dawdles, strolls about or fetches. Dogs have six looks, cats six, rabbits four, parrots two.
- **Several at once.** A player has up to six (`pets.most`). Each makes for a spot of its own beside
  and a little ahead of an owner who walks, where the owner sees it. One who only turns round has
  them stay where they are.
- **Three ways to come by one.** The stray dog is made friends with, a cat that lives in town is won
  with a treat, and shops sell carriers with an adopted animal in them.
- **It gets to know its owner.** Treats and strokes add to its trust, and a cat that trusts nobody
  much is slow to come when called.
- **E on one's own pet opens a page**: stay or come, stroke, treat, name, call all, give away. Giving
  away is asked twice. Before, E went straight to stay and come, which left no key for the rest. It is the pet
  one looks at, not the nearest, and whatever else E could do there comes first, for one's own pets
  are always about.
- **A parrot flies after its owner and sits on their shoulder** when they stand.
- **Those lost come back.** A pet left behind finds its owner after a while, or at once when called;
  a whistle calls all of them from any distance.

## Consequences

- No message changed: a pet is a figure as animals are, and the page is lines of text.
- Only dogs fetch. Animals do not play with or chase each other, get ill, or have young.
