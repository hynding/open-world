# 1461: Clients and servers compare what they hold

Date: 2027-01-01. Status: accepted. Changes ADR 0027.

## Context

Updates of the world come unreliably and say only what changed. A server could not know whether a
client had it all, so it told each client everything anew every second. That was more than half of
what a client in a busy place was sent, and a client that went wrong in a way this did not mend
would never have been noticed.

## Decision

- **What a client holds is divided into 16 parts by the numbers of the entities. Each update has
  the checksums of two** (`net.compared`), of place, turn, size, look and guise as the client has
  them after reading, so that rounding on the way makes no difference.
- **The client compares once all of that tick has come**, and its next reports say which were the
  same. The last eight checks go with each report, in case one is lost.
- **What was the same is not told anew; what was not is told in full at once.**
- **A part that differs 25 times in a row, some ten seconds, is written to the server's log.**
  Losses on the way mend within a second or two and are not.
- Update messages have format 3 and the messages of a session format 21.

## Consequences

- A player among 31 others spread over the map is sent about half as much as before with as many
  updates: 12 kB a second where it was 21, and 18 now that the server makes more of them.
- Checksums take ten bytes of an update and, summed up as entities change, hardly any time.
- Only what is replicated is compared. Broken things, laws and mods come reliably and in order.
- A client in the server's own process is sent everything on every tick as before, and not asked.
