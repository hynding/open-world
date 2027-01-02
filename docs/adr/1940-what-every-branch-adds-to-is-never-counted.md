# 1940: What every branch adds to is never counted, packed or listed twice

Status: accepted
Date: 2027-01-02

## Context

Ten branches or more are worked on at once. Of about 120 merges before this one, 103 clashed in the
table of decision records, 40 in the books of Spanish and Arabic phrases, and many more where a
list is an array whose length stands in its type: both sides add a row and both write a new number.
None of those clashes was about anything. Each had to be settled by hand all the same, and a wrong
count was found only by the next build.

## Decision

- A list that grows is a slice (`&[T]`), never an array with its length in the type. What needs a
  count takes it from the list. Checks look at what a list must be (nothing twice, everything can
  be had) and not at how long it is.
- A list that grows has one entry on each line.
- Modules inside one crate that use nearly all of another take it whole (`use ow_built::*`).
- Decision records have no table. `ci/records.sh` lists them from the files, and fails when two
  have one number or a title has another number than its file.
- Git keeps both sides where two branches add to a book of phrases (`.gitattributes`). A phrase
  that came in from both is found by the check that no book has one twice.

## Consequences

- Tried again over the last 100 merges, the books of phrases clash in none. Six are left with a
  phrase that stands twice, which the check names.
- A list whose length means something in the format of a message or a save stays an array, so that
  the compiler still asks about it.
