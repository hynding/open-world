# 1483: Tables in the code say what there is, and pages are made from them

Date: 2027-01-01. Status: accepted.

## Context

What a mod may have in it stood in the parser and, by hand, in a guide. What a rule means stood
only in the source.

## Decision

- `ow_mods::LINES` lists every line with what it says, and tests read each through the parser.
- The functions of scripts, what is called and what happens are tables with words already.
- `rule_struct!` keeps the documentation of each rule and its range as a `RuleNote`, and a rule set
  hands it on. A browser build leaves the words out.
- Pages are made from these when somebody asks, and are not kept with the code: kept ones are out of
  date after every change, and in the way of each other when several are made at once.

## Consequences

- A rule has nothing but documentation before it in `rule_struct!`; another attribute does not
  compile.
- Programs for the desktop are some 200 KB larger.
