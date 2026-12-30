# 0570: Streets are dressed for holidays by the client, from one byte

Date: 2026-12-30. Status: accepted. Builds on 0049 and the calendar of `ow_time`.

## Context

The year brought other weather and other plants, but every street looked the same on
4 July, on the last evening of October and in December. Thousands of houses can be in
sight, so what hangs on them cannot be sent piece by piece.

## Decision

- **The server says which holiday it is, and what share of the houses take part**, in one
  byte of the player's status (play messages 79). It changes by the simulated calendar.
- **The client works out the rest** from the built tiles it draws anyway. The number of a
  house decides whether it takes part and what stands before it, so everybody sees the same
  and the server knows which doors have sweets behind them.
- **What hangs there is one mesh for all houses near the viewer**, made anew when the viewer
  has gone some way, and a second one for what shines, which is drawn only in the dark and
  while there is power.
- **Lights are steady.** Nothing blinks, so calm lights changes nothing.
- The rule set `holiday` holds the days, hours and shares. `holiday.every_day` set to 1, 2
  or 3 has that holiday each day, for tests and for whoever likes it so.

## Consequences

- The three are those of the place the game is set in. Others need decorations of their own.
- Houses farther than the client looks at are bare. The distance is far enough that one sees
  no house being dressed from the street.
- Flats and shops are not dressed.
