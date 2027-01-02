# 2171: The police take people in handcuffs away

- Status: accepted
- Date: 2027-01-02

## Context

Players can put handcuffs on a thief or on somebody who came at them. Such a person stood there
until the time was over, and then walked off.

## Options

1. Have the nearest officer on foot take them: there is seldom one.
2. Send a police car as the ambulance is sent, with an officer who walks them to it.

## Decision

The second, in `town/custody.rs`, with the responder of the traffic that other crews use. The
police come only for somebody held with good reason: a thief, or whoever came at the player
lately. Who is held without one stays an offence as before. The handcuffs hold while a car is on
its way, and the player can take them off until the officer has hold of the person. Whoever is
taken away is not seen again that day. The player is thanked with a little money. All numbers are
in the `calm` rules, and `calm.police_come` turns it off.

## Consequences

- Where no street is near, no car comes, and the handcuffs come off after their time as before.
- Who is in custody is not saved: after a reload the person goes about the town again.
