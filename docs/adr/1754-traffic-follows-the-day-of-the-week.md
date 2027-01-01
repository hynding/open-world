# 1754: Traffic follows the day of the week, and mended lanes stay dark

Date: 2027-01-01. Status: accepted.

## Context

Traffic was the same on a Sunday as on a Monday, and nothing was left to see of road works once they
were gone.

## Decision

- `share_on_road` takes the kind of day. Workdays have a morning and an evening rush; weekends and
  holidays have one broad top in the afternoon and more cars late at night. The rule
  `traffic.weekends` turns it off.
- A lane that has been worked on shows a stretch of new asphalt, dark at first and paler each week
  until `works.new_weeks` are over. Where a pothole is, none is laid. Which lanes those are follows
  from the number of the week, as the works do, so nothing is kept in saves.

## Consequences

- Checks that count cars have to say which day it is.
