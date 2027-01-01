# 1482: A bundle is a ZIP archive that packs nothing

Date: 2027-01-01. Status: accepted.

## Context

A mod with files is a folder, which nobody can attach to a message. The framework has no library to
pack with.

## Decision

- A bundle is a ZIP archive with the mod file and the files it names, all stored as they are. Models,
  pictures and sounds are packed already.
- It is read and written by `ow-mods`, in the standard library alone. The same mod comes to the same
  bytes, without a time in them.
- An archive of another program is read if its files are stored, and refused with words that say what
  to do if they are packed.
- Names in it are never used as paths. Only what the mod names is taken out, by name.

## Consequences

- Every computer opens one without the game.
- A text of 256 KiB is as large in it as it is.
