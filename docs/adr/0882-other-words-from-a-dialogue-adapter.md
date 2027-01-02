# 0882: A dialogue adapter may reword small talk, never facts

Status: accepted. Builds on 0880 and 0881, and completes the dialogue port's checks.

## Context

`DialoguePort` has been there since the first phase, with an adapter that is never available. No
adapter that is available had ever been tried, and no service is to be paid for.

## Decision

- **The scripted answer is shown at once**, and is all there is with the null adapter, which every
  build ships with. An adapter that is available is asked for better words, given who speaks, where,
  what goes on, what the player typed and the scripted answer to fall back on.
- **Facts are never handed over**: the way, the weather, news, times and hours are always ours.
- **What comes back is made fit to show**: one line, no control characters, no longer than asked
  for, and never one that could pass for a line to choose. It changes `said` alone (0881).
- **An answer to an earlier question is dropped.**
- **`ScriptedDialogue` in `ow-null`** answers from a list of lines a moment later. The conformance
  checks run on it, so an adapter for a language model has a model to follow.

## Consequences

- A language model, on the machine or elsewhere, is one adapter crate and one line where the ports
  are put together. What a player typed would go to it, so whoever adds one has to say so to players.
- Its words are in the language it answers in; the phrase books do not know them.
