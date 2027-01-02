# Architecture decision records

One short file per decision: context, options, decision, consequences. A record
is required for a new or changed port, a new dependency, a format change, a new
core crate, and any exception to the engineering standards.

The name of each file begins with its number, and its first line says what was
decided. `ci/records.sh` lists them all, and fails when two have one number or a
title has another number than its file. There is no list to keep here: a table of
them met in nine merges out of ten.
