# 1490: Who wears headphones hears through a head that is worked out, not measured

Date: 2027-01-01. Status: accepted.

## Context

Until now a sound had a side, left or right. Over headphones that puts the whole world on a line
between the ears: nothing is ahead, behind, above or below. What tells them apart in life is what
the head and the ears do to a sound on its way in.

The usual way is to filter each sound through recordings made in the ears of a dummy or a person.
Such recordings come with licences, are somebody else's ears, and cost a filter of a few hundred
samples for each ear of each of up to 48 voices, in a browser on the page's one thread.

## Decision

- `ow_sound::Head` works it out from a ball the size of a head: how much later a sound comes to
  the far ear (Woodworth), how much duller it is there (Brown and Duda), a shelf that makes what
  is behind a little duller than what is ahead, and a dip that moves with the height of what
  sounds, as the folds of an ear make. It is a few dozen sums a sample.
- `AudioPort::set_outlet` tells an adapter what the player listens with, `Outlet::Speakers` or
  `Outlet::Headphones`. Over loudspeakers nothing changes.
- Nothing can find out which it is, so the player says it, under Sound in the settings. It is off
  at first: a head worked out for headphones is wrong over loudspeakers.
- "Everything in the middle" wins over it, for it takes the place from every sound.
- The sound of a film that is written stays as for loudspeakers, since nobody knows who will hear
  it, and with what.

## Consequences

- An adapter with its own way of hearing round a head can use that in place of `Head`.
- The head is nobody's in particular. Left, right and behind are told apart; above and below are
  weaker, as they are with any ears that are not one's own.
- The echo of a place is not turned with the head.
