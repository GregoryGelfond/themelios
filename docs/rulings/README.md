# Design rulings

A ruling records one standing design decision of the project owner, Gregory Gelfond: the decision, the
context that forced it, the precise rule that follows, what it costs, and how it is implemented and checked.
**Rulings are the single source of truth for standing design decisions.** A decision that is not here is not
standing. Where a contributor guide, a design of record or a review comment disagrees with an accepted ruling,
the ruling governs and the other text is corrected.

Rulings decide direction and constraints. The [designs of record](../design/) argue each tier's design and
carry its types; a ruling links them instead of restating them. When a ruling's implementation lands, the
design of record takes over the types and the ruling keeps the decision.

## Numbering and files

- One file per ruling, named `NNNN-short-title.md`, numbered in order of acceptance from `0001`. A number is
  never reused.
- A ruling is changed by a later ruling that supersedes it. The old file stays, its status becomes
  `Superseded by NNNN`, and the new ruling names what it replaces. Typographical and link repairs are the only
  edits to an accepted ruling.
- Each ruling has these sections in this order: Status, Date, Decision, Context, Ruling, Consequences,
  Compatibility, Implementation notes, Open items. Dates are America/Chicago.

## Decision provenance

The Decision section is the single place in the repository where Gregory is quoted. Every Decision carries
these lines, each starting at the beginning of a line:

- `Card:` the card title and time (America/Chicago), or `none (typed)` when he typed the decision.
- `Asked:` the question as it was put to him.
- `Picked:` the exact label he picked, or exactly what he typed, in quotation marks. When there is more than
  one answer, one `Picked:` line each, in order, with a withdrawn answer marked.
- `Meaning:` the operational content, credited to its author (for example, the recommendation he selected, or
  an operationalization by Zetesis Architect).

Words in `Picked:` are his, verbatim and unedited. `Meaning` is not. Everything below Decision is drafting:
the owner decided the cited pick or the typed words, not the drafting around them, and a ruling says so where
it fills gaps. Outside `docs/rulings/`, documents state rules in our own words and link to the ruling.

## Status values

| Status | Meaning |
| --- | --- |
| Proposed | Drafted for the owner's confirmation. It binds nobody and is not implemented. |
| Confirmed | The owner confirmed the ruling. It binds as Accepted does, and becomes Accepted when its pull request is accepted. |
| Accepted | The owner has decided it. It binds now, and its implementation is scheduled work. |
| Superseded | Replaced by a later ruling, which it names. Kept for the record. |

A ruling whose status is Accepted binds the code once its implementation merges; until then the repository
may disagree with it, and that disagreement is the implementation's backlog, not a defect in the ruling.

## Index

| # | Title | Status |
| --- | --- | --- |
| [0001](0001-v1-suggestions-and-hint.md) | Diagnostic suggestions and `Severity::Hint` ship in v1 | Confirmed |
| [0002](0002-cleanup-and-optimization.md) | Measure, simplify and optimize themelios | Accepted |
| [0003](0003-potassco-integration.md) | Complete the clingo and clingcon backends behind `themelios-solve` | Accepted |
