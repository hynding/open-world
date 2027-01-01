# 0360. What is in view is sent again by turns

Date: 2027-01-01. Status: accepted.

## Context

Everything a client holds is sent to it again in full at least once a second,
in case an update was lost. What came into view together, as everything does
when somebody joins, was due again together, a second later and every second
after that. One update in twenty was then five times as large as the others:
1,800 bytes instead of 350 in a quiet street. A line of 16,000 bytes a second
needs over a tenth of a second for it, and everything behind it waits. In the
first seconds, while the client does not yet know how late its line is, other
players were seen to jump: 11% of their steps were uneven, where 6% is the
most the check allows.

## Decision

Something a client is shown for the first time is sent in full again after a
time of its own, between one tick and `net.refresh_seconds`, worked out from
its number. From then on it is every `net.refresh_seconds`, as before, so that
each thing keeps its turn.

## Consequences

Updates are of even size. Over the slow line 0.6% of a walking friend's steps
are uneven instead of 11%. Nothing is sent less often than before; what has just
come into view is sent once more a little sooner, which also helps where that
first update was lost. Nothing changes on the wire.
