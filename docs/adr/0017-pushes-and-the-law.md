# 0017: Pushes and the law

Status: accepted, 2026-12-19.

## Context

Decision 0016 left a fine as the only consequence of harming someone,
and a car as the only way to do it. The plan's conflict table asks for
pushes among the unarmed actions and for a law response that escalates
from a warning, with real travel times. The default must stay
restrained: nobody is hurt, and consequences discourage harm to
bystanders.

## Decision

- **A push control** (`PlayerInput::push_presses`, the Q key; play
  messages version 7). A player on their feet pushes whoever stands
  nearest within `conflict.push_reach_m` in front of them. That person
  is sent back at `conflict.push_m_s` with a small hop
  (`Thrown::pushed`), sits for `conflict.push_down_seconds`, gets up and
  walks back. People within `conflict.push_seen_within_m` hurry away.
- **Harm draws attention** (`ow_agents::Attention`, one per player): a
  push adds `law.push_heat`, knocking someone down with a car adds
  `law.knock_heat`. Attention fades by one unit every
  `law.cool_seconds` while nobody is looking for the player.
- **A warning first.** Attention at `law.warn_at` or more tells the
  player that someone has called the police. Nothing else happens.
- **Then an officer.** At `law.sought_at` an officer sets out on foot
  from a road about `law.officer_from_m` away and runs to the player at
  `law.officer_m_s`, so the wait is the real time the distance takes.
  Attention does not fade while they are coming. Within `law.reach_m`
  they stop the player: a penalty of `law.penalty_dollars`, owed whether
  or not it can be paid, and the matter is closed. Nobody is arrested,
  held or hurt, and the officer leaves after a few seconds.
- **A player can be lost.** Farther than `law.lose_beyond_m` from the
  officer for `law.search_seconds` together, the search is given up; a
  little attention remains, so the next offence is warned at once.
- **`law.enabled 0`** has nobody take notice; `conflict.enabled 0`
  leaves nobody to push.
- A `LawWatch` resource in the server's world tells checks and tools
  what has been pushed, warned, sought, stopped and lost, and where the
  officers are.

## Consequences

- What the player is told uses the line already shown ahead of the
  prompt; the status message has no field for the law's standing, so
  the screen has no lasting sign that an officer is coming.
- The fine for a knock-down (0016) stays, and the attention is added to
  it: two knock-downs, or one and a push, send an officer.

## Not yet done

- The officer runs straight at the player over the ground, through
  walls and fences, and does not use the roads beyond setting out from
  one. There is no line of sight: being lost is distance and time only.
- One level of search. No patrol car, no second officer, no wider
  search, and an officer cannot stop a player in a moving vehicle except
  by coming within reach of it.
- No police station: the officer appears on a road at the set distance.
- Witnesses are not modelled. Attention is drawn whether or not anyone
  saw.
- Breaking a wall or felling a tree draws no attention.
- Grapples, ranged equipment and explosives from the plan's table do not
  exist. Strikes, blocks, injury and first aid came with 0074.
