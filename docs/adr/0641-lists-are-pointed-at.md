# 0641: Lists are chosen from with a mouse, or with the arrows and Enter

Status: accepted. Builds on 0182.
Date: 2026-12-30

## Context

A finger could touch a line of a list and a gamepad had a mark to move. At a keyboard only the
numbers chose, though the plan asks for arrows, Enter, Escape and the mouse.

## Decision

- `Marker` keeps where a keyboard and a mouse are in the open list. It comes with the first
  arrow or when the pointer is over a line; whoever chooses by number never sees it.
- The first button chooses the line under the pointer and the second goes back. Both come out
  of `Devices` as the number of the line, so every list, the server's too, has it at once.
- The marked line has a colour as well as its sign. It is read aloud as a gamepad's is.
- While a list is open the arrows, Enter and clicks are the list's. Letters are not: whoever
  has a shop's list open can walk away from it.
- Where lines are is asked of the interface that draws them, and a test clicks each line where
  it is drawn. That showed that from outside the world a touch screen's lists were drawn lower
  than they were felt, which is mended.
