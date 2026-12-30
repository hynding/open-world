# 0822: The core can ask for a copy of a frame, and for a focus

Date: 2026-12-30. Status: accepted.

## Context

The render port could have a frame saved as a file. An album and a film need the picture
itself, on the desktop and in a browser, and a camera that has something in focus.

## Decision

- **`copy_picture(most_px)`** has the next frame copied as a JPEG no wider or higher than
  that. **`copied_pictures()`** gives those that have come back, each with its request. An
  adapter that cannot do it answers `Unsupported`, and the conformance checks hold it to one
  or the other.
- **`CameraDesc::focus`** says how far off things are sharp, and how wide the circle is that
  a point very far away becomes, as a part of the picture's height. With none everything is
  sharp. An adapter may leave the blur out.

## Consequences

- Pictures come back some frames later. Whoever asks has to wait for them, as with every
  other port.
- The core never decodes a picture; it keeps the bytes and gives them back.
