# 0072: People fall limb by limb

Date: 2026-12-25. Status: accepted.

## Context

Someone knocked down was one stiff figure laid on its back and slid along a
worked-out arc, through walls. The plan asks for a jointed fall.

## Decision

- Where the physics joins bodies, whoever goes down becomes eleven bodies
  with the joints of their plan, given the speed of the blow. A blow to the
  legs throws the legs furthest; a push throws the head.
- Each part is an entity clients are shown. The trunk is the entity of the
  person themselves, so a camera or a name that follows them still does.
- Nobody gets up before they have come to rest, or before a rule says that
  is long enough. Then the bodies are taken out of the physics and the parts
  move to standing, joined all the way.
- The sea lifts and slows the parts that are under it.
- At most six lie limp at once, a rule. Beyond that, with the rule off, or
  on physics without joints, people go down stiff as before.
- Players are knocked down too: by a hard landing, an earthquake, and now by
  cars, motorcycles and traffic that reach them on foot.

## Consequences

- `check_ragdoll` holds heads to their trunks, has people lie on the ground
  and leaves nothing behind, on every adapter.
- A person lying limp is eleven entities on the network instead of one.
- They are limp from the first moment: nobody puts out a hand.
