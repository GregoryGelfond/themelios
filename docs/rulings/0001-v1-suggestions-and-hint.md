# 0001 Diagnostic suggestions and `Severity::Hint` ship in v1

**Status:** Confirmed. Machine-applicable fix suggestions on diagnostics, and a fourth severity, `Hint`, are v1
scope. They are not known gaps and not deferred. The implementation is one pull request after the standing-bar
pull request lands.

**Date:** 2026-12-04

## Decision

Card: "When should themelios diagnostics get fix suggestions?", 2026-12-04 10:49 AM America/Chicago
Asked: When should themelios diagnostics get fix suggestions?
Picked, typed (no option chosen; the options were "Build them in v1 (recommended)", "Release them after v1" and "Defer and soften the standard"): "We can build them in v1, and we can also note to the KRML agent the we can potentially use themelios instead of zetesis if we complete the clingcon integration into themelios-solve (and in reality if we do that, KRML can only be strengthed since it can be built to support both backends)"
Meaning: operationalization by Zetesis Architect: fix suggestions and `Severity::Hint` are built in v1, and the `known gap` records in the standing-bar change are replaced by this ruling. His remark about the KRML agent and a themelios backend is context only: it is not a ruling and decides nothing about KRML, `themelios-solve` or clingcon here.

Card: "Rename themelios-syntax's public Hint enum to KnownMistake?", 2026-12-04 11:14 AM America/Chicago
Asked: Rename themelios-syntax's public Hint enum to KnownMistake?
Picked: "Yes, rename it (recommended)"
Meaning: operationalization by Zetesis Architect: Ruling 3 is confirmed. The syntax tier's `Hint` enum becomes `KnownMistake`, its field `hint` becomes `mistake`, and `Hint` names only the severity.

Card: "How should AGENTS.md carry your standing bar?", 2026-12-04 11:14 AM America/Chicago
Asked: How should AGENTS.md carry your standing bar?
Picked: "Paraphrase it and point to the ruling (recommended)"
Meaning: operationalization by Zetesis Architect: AGENTS.md holds no quotation of Gregory. It states the bar in paraphrase and links to zetesis ruling 0010, which holds his exact words once. themelios does not copy them.

## Context

**Where the standing bar stands.** Gregory's standing bar sets rustc and rust-analyzer as the floor for
diagnostics ([AGENTS.md](../../AGENTS.md#standing-bar), item 2), and that floor includes machine-applicable
suggestions where possible. The design of record
([base §6](../design/base.md#6-the-diagnostics-model)) has none: a `Diagnostic` carries a headline, one primary
label, a set of secondary labels, and ordered `notes` and `helps` that are plain strings. A tool that wants to
offer "apply this fix" would have to parse prose. The editor view
([base §7.2](../design/base.md#72-the-editor-view)) folds `helps` into the message text and so cannot carry an
edit either.

**Severity.** `Severity` is closed at `Note`, `Warning` and `Error`, the specification's three words
([specification §2 item 9](../specification.md); [base §6.2](../design/base.md#62-severity)). An editor
protocol has a fourth, least severe class, a hint. base §6.2 priced the closedness tradeoff: a new variant is a
breaking change through every exhaustive match, which the pre-1.0 posture accepts, and `#[non_exhaustive]` was
rejected.

**The earlier record.** The standing-bar change recorded both items as known gaps pending this decision
([base §11](../design/base.md#11-reserved-seams-and-non-goals) as it stood, and
[syntax §17](../design/syntax.md#17-reserved-seams-and-non-goals)). This ruling closes them.

**A name already in use.** [syntax §7.1](../design/syntax.md#71-the-typed-value) defines an enum `Hint` of the characteristic
mistakes the parser recognizes at an unexpected token. It lowers to a help text
([syntax §7.2, §7.3](../design/syntax.md#72-identity-and-severity)) and is unrelated to a severity. A `Hint`
type in `themelios-syntax` and a `Severity::Hint` variant in `themelios-base` are one word for two things.

## Ruling

### 1. Suggestions

A diagnostic can carry machine-applicable fixes. The types below are the design; the implementation moves
them into [base §6](../design/base.md#6-the-diagnostics-model), and from then on that design of record owns
them and this ruling keeps the decision. `rustc` and `rust-analyzer` are the floor, so the vocabulary follows
`rustc_errors::Applicability` and the LSP `TextEdit` and `CodeAction`.

```rust
/// How far a tool may trust a suggestion. Closed; each variant has a producer.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Applicability {
    /// Applying it is correct and a tool may apply it without asking.
    MachineApplicable,
    /// A plausible fix a person must review; never applied unasked.
    MaybeIncorrect,
    /// The replacement holds placeholder text the person must fill in.
    HasPlaceholders,
}

/// Replace the bytes of `location` with `replacement`. An empty span inserts;
/// an empty replacement deletes. Plain data: any pair is a valid value.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Edit {
    pub location: Location,
    pub replacement: String,
}

/// One fix: a message, the edits that make it, and how far to trust it.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Suggestion { /* private: message, edits, applicability */ }

impl Suggestion {
    pub fn new(message: String, edits: Vec<Edit>, applicability: Applicability)
        -> Result<Suggestion, SuggestionRefusal>;
    pub fn message(&self) -> &str;
    pub fn edits(&self) -> &[Edit];
    pub fn applicability(&self) -> Applicability;
    /// Check every edit against the text it addresses (see Invariants).
    pub fn fits(&self, sources: &impl Sources) -> Result<(), FitRefusal>;
}
```

`Unspecified`, `rustc`'s fourth applicability, is not carried. It exists in `rustc` for legacy producers that
never stated a level. themelios has none, and a variant nothing constructs is a false claim about the design
([CONTRIBUTING](../../CONTRIBUTING.md#make-represented-knowledge-inspectable)). Adding it later, if a producer
needs it, is a deliberate pre-1.0 breaking change under the same closedness rule as `Severity`.

**Where it attaches.** The one `Diagnostic` of [base §6.4](../design/base.md#64-the-diagnostic) gains a private
field and two methods; no constructor changes.

```rust
impl Diagnostic {
    /// By-value chaining, like `with_help`.
    pub fn with_suggestion(self, suggestion: Suggestion) -> Diagnostic;
    pub fn suggestions(&self) -> &[Suggestion];   // in emission order
}
```

The suggestions are a sequence, not a set, because order is meaning: it is the producer's preference order,
and the first is the one an editor offers as preferred ([base §8.4](../design/base.md#84-the-modeled-shape-dictates-the-type)).
Equality and hash include them, so two diagnostics that differ only in their fixes are different diagnostics.
`canonical_order`'s final structural tiebreak
([base §7.4](../design/base.md#74-canonical-order)) compares them after `helps`. A producer gives one piece of
advice once: a kind that carries a suggestion does not also carry a `help` that says the same thing, so the
text lives in one place.

**The refusals.** Each is the condition itself, the per-operation discipline of
[base §3.2](../design/base.md#32-the-source-value).

```rust
pub enum SuggestionRefusal {
    /// The message is empty; every view prints it.
    EmptyMessage,
    /// A suggestion with no edit changes nothing.
    NoEdits,
    /// `edits[later]` sorts before `edits[earlier]` (order: `Location`, source then span).
    OutOfOrder { earlier: usize, later: usize },
    /// Two edits in one source cover a common byte, so their order would change the result.
    Overlap { earlier: usize, later: usize },
}

pub enum FitRefusal {
    /// The catalog cannot resolve the edit's source text.
    UnresolvedSource { edit: usize, source: SourceId },
    /// The edit's span ends past the text.
    OutOfBounds { edit: usize },
    /// The edit's span starts or ends inside a character.
    NotCharBoundary { edit: usize },
}
```

Both implement `Display` and `std::error::Error`, like every refusal in the crate
([base §8.5](../design/base.md#85-the-std-trait-posture)). Neither is a panic.

**Invariants.** An edit list is sorted, non-overlapping and inside the text it addresses.

- Sorted and non-overlapping are properties of the list alone, so `Suggestion::new` enforces them. It does not
  sort or merge: an out-of-order list is a refusal, since accepting a value as-is is not repair. Edits are
  sorted by `Location` (source, then span). Two edits in one source overlap when the earlier one ends after the
  later one starts. Edits that touch (`earlier.end == later.start`) are allowed, and so are several insertions
  at one offset, which apply in list order, as in the LSP.
- Inside the text is a property of the list and a text together, and a `Span` is text-independent by design
  ([base §4.2](../design/base.md#42-the-span-value)). It cannot be a construction error, because no text is in
  scope there. It is a typed refusal at the first door where text is: `Suggestion::fits`. Both views call it
  (below), so no path from a `Diagnostic` to a rendering or an editor payload skips it.

Edits may address more than one source, because a fix such as moving a definition does. `Location` order
already groups them.

**The human view.** After the notes and plain helps, each suggestion renders as a `help:` line carrying its
message, then the lines it changes, shown after the edits are applied, rustc-style with `-` for the removed
text and `+` for the replacement:

```text
error[syntax::unexpected-token]: expected a term, found `)`
 --> input.lp:1:8
  |
1 | p(a, b,).
  |        ^
  = help: remove the trailing comma: an argument list takes no trailing comma
  |
1 - p(a, b,).
1 + p(a, b).
```

The exact layout is held by goldens, as every layout is ([base §7.1](../design/base.md#71-the-human-view)).
Applicability is not printed, except that a `HasPlaceholders` replacement shows its placeholder text as it
stands. If `fits` refuses, the view stays total: it renders the suggestion's message and, in place of the
lines, an inline placeholder naming the defect, with a golden case for each `FitRefusal`.

**The structured form.** The machine view is the model itself, so `Diagnostic::suggestions()` is the
machine-consumable form. The editor view carries them as typed data, so a language server needs no prose
parsing:

```rust
pub struct EditorDiagnostic { /* existing fields, and: */ pub fixes: Vec<EditorFix> }
pub struct EditorFix {
    pub title: String,                 // the suggestion's message
    pub applicability: Applicability,
    pub edits: Vec<EditorEdit>,
}
pub struct EditorEdit {
    pub source: SourceId,
    pub range: EditorRange,            // under the payload's `encoding`
    pub new_text: String,
}
```

`editor` calls `fits`, converts each edit's span with the same position queries it uses for labels, and
refuses with the existing `EditorRefusal::Position { at, .. }` (locus: the edit's `Location`) or the
`UnresolvedSource` equivalent, so a payload never carries an invented range. The message text of the payload is
unchanged: a suggestion's message travels in `EditorFix::title`, not folded into `message` as a second copy.
A language server maps each `EditorFix` to a `quickfix` code action. `MachineApplicable` is the one it may mark
preferred or apply in bulk. `MaybeIncorrect` is offered and never applied unasked. `HasPlaceholders` is offered
as a snippet or not at all. That mapping is the consumer's documented step, as the severity-to-protocol mapping
is today ([base §7.2](../design/base.md#72-the-editor-view)). The server itself stays a non-goal
([specification §13](../specification.md)).

### 2. `Severity::Hint`

`Severity` gains `Hint`, declared first because the enum is least severe first:

```rust
pub enum Severity { Hint, Note, Warning, Error }   // Hint < Note < Warning < Error
```

- `Display` renders `hint`; the human headline is `hint[namespace::name]: message`; the editor view hands the
  typed severity on, and mapping it to the protocol's hint class is the consumer's step.
- Worst-first sorting is still descending order, and `canonical_order` is unchanged.
- **Producers.** The enum does not ship a variant nothing constructs. The change that adds `Hint` also adds the
  first shipped diagnostic identity with severity `Hint`, with its golden and its row in the owning tier's
  identity table (for the syntax tier, [syntax Appendix B](../design/syntax.md#appendix-b-the-diagnostic-identities)),
  and a test that every `Severity` variant occurs in the shipped identity tables. No shipped identity is
  hint-grade today: the syntax tier has twelve errors and one warning, and the program tier emits only errors.
  The first producer is therefore new work and is named in Open items. The consumer exists: the editor view and
  the human view, both of which render it.
- **The specification is amended.** [Specification §2 item 9](../specification.md) names exactly three
  severities, so the specification changes in the implementation pull request, as one of its listed actions
  below, and not before: until then the design and the code say three, and so does the specification.
- **Closedness stays.** `Severity` remains closed. Adding `Hint` is a deliberate breaking change, priced as
  [base §6.2](../design/base.md#62-severity) priced it: pre-1.0, stability is earned at consumer checkpoints
  ([specification §13](../specification.md)), and this surface has not frozen. `#[non_exhaustive]` stays
  rejected, so every consumer keeps exhaustive matching over a closed set. This ruling is the "made once and
  deliberately" change that paragraph named.

### 3. The name `Hint`

One word means one thing. The syntax tier's enum is a classification of the input's mistake, and the help it
carries is derived from it at lowering, so the right name says what it is: the type becomes `KnownMistake`
(the field `hint: Option<Hint>` becomes `mistake: Option<KnownMistake>`), and `Hint` is left to the severity.
`Remedy` and `RecoveryHint` were considered and rejected: the first names the output, the help or the
suggestion, which the type does not hold, and the second keeps the clashing word.
Renaming a public type is a breaking change in `themelios-syntax`; it was confirmed on 2026-12-04 (Decision).

### 4. First producers of suggestions

The rule: each `Applicability` variant has at least one shipped producer, and a `MachineApplicable` fix is
held to a stronger law than the others: applying it to the source never leaves the targeted diagnostic in
place and never adds an error (checked by a property test over the golden corpus and, where the differential
harness can, by clingo accepting the repaired text). The syntax tier is the first producer. The recognized
mistakes are the candidates, to be decided per kind in the implementation, with each kind's applicability
argued in [syntax §7](../design/syntax.md#7-diagnostics) and held by a golden:

| `KnownMistake` (today `Hint`) | Intended suggestion | Intended applicability |
| --- | --- | --- |
| `TrailingCommaInArguments` | delete the comma | `MachineApplicable` |
| `EmptyConditionBeforePipe`, `EmptyConditionBeforeComma` | write `;` | `MaybeIncorrect` |
| `HeuristicNeedsAnnotation` | insert the bracket with placeholder weight and priority | `HasPlaceholders` |
| `LeadingZeroNumeral`, `QueryMarkNeedsAspCore2` | none unless a golden shows a safe edit | none |

These are the intended starting points, not a promise for each kind: a kind earns a suggestion when its
golden shows the edit is right.

## Consequences

- `themelios-base` gains five public types (`Applicability`, `Edit`, `Suggestion`, `SuggestionRefusal`,
  `FitRefusal`), two editor-view types (`EditorFix`, `EditorEdit`) and a field on `EditorDiagnostic`, one
  `Severity` variant, and two `Diagnostic` methods. The failure table in
  [base §9](../design/base.md#9-failure-semantics-and-computational-costs-consolidated) gains
  `Suggestion::new`, `Suggestion::fits`, and the new causes of `view::editor`. Everything else stays total.
- Every exhaustive match on `Severity` in this repository breaks and is fixed in the same change. Consumers
  outside it break the same way when they take the change (Compatibility).
- `Diagnostic` equality, hash and `canonical_order` see suggestions. The goldens grow, since a suggestion renders a
  fix block, and the syntax tier's goldens change for every kind that earns a suggestion.
- The syntax design of record loses its note that `Hint` and tree editing are seams of base, and
  [base §11](../design/base.md#11-reserved-seams-and-non-goals) is a plain list of deferred seams again.
- Tree editing (rust-analyzer's assist idiom) stays deferred: a suggestion is a text edit, and text is the
  edit medium ([specification §6.8](../specification.md)).

## Compatibility

Not breaking for zetesis 0.9.0. zetesis pins themelios by git revision,
`4c163d0d07cf67180354d9b605e19df2d355529e`, in its workspace `Cargo.toml`, and the pin does not move with this
change: neither this ruling nor its implementation can alter what that revision builds. At the 0.9.0 tag
(`7da81a06`), zetesis names `Severity::Error` and `Severity::Warning` as constructor arguments and reads
`.severity()` for an equality assertion, never in an exhaustive `match`, and it does not use the syntax tier's
`Hint`. A later zetesis pin bump takes the breaking change deliberately: every `match` on `Severity` there
needs a `Hint` arm, any use of the syntax `Hint` follows the rename, and `Diagnostic::new` and its chaining
are unchanged. themelios itself is pre-1.0 and is consumed pinned by revision, so nothing is published that
this breaks ([CONTRIBUTING](../../CONTRIBUTING.md)).

## Implementation notes

For Forge, one pull request after the standing-bar pull request lands, so the code follows the ruling and
the design of record changes with the code ([CONTRIBUTING](../../CONTRIBUTING.md#make-represented-knowledge-inspectable)):

1. **Amend the specification.** [Specification §2 item 9](../specification.md): "Every error, warning, and
   note" becomes "Every error, warning, note, and hint", and the sentence on what a diagnostic carries gains
   "suggested fixes where a fix is known". Acceptance: the specification no longer says three severities
   anywhere (`git grep -n "three"` over `docs/` reviewed), and the design of record says the same.
2. **`themelios-base`.** Add the types and methods above; add `Hint` to `Severity` first, with its `Display`
   and doc; extend `canonical_order`, `view::human` and `view::editor`. Revise
   [base §6.2, §6.4, §7.1, §7.2, §8.5, §9](../design/base.md) and §10 to match, and take the types out of this
   ruling's sketch into §6 as the design of record. Acceptance: `scripts/check.sh portable` passes.
3. **Tests, behavior not implementation.**
   - Goldens: one rendered suggestion of each applicability; a multi-edit suggestion; a multi-source
     suggestion; a `fits` refusal of each `FitRefusal` in the human view; the editor payload carrying
     `fixes`; a `hint[...]` headline.
   - Property laws (proptest) for the edit invariants: `Suggestion::new` accepts exactly the lists a naive
     oracle calls sorted and non-overlapping, and each refusal names the right pair; `fits` agrees with
     `Source::slice` on every edit span of arbitrary text with multi-byte characters; applying a valid edit list
     by reverse-order splicing equals applying it one edit at a time; `view::human` is total and
     `view::editor` never panics over arbitrary diagnostics with arbitrary, including invalid, suggestions;
     `canonical_order` remains a total order with suggestions.
   - Producer and consumer: a test that every `Severity` variant and every `Applicability` variant occurs in a
     shipped diagnostic; the `MachineApplicable` law of Ruling 4 over the syntax goldens.
4. **`themelios-syntax`.** Attach the suggestions the golden corpus supports (Ruling 4), argue each in syntax
   §7, and add the first `Hint`-severity identity once Open item 2 names it. Perform the `Hint` to
   `KnownMistake` rename in its own commit. Revise the syntax design of record to match.
5. **Gate.** `scripts/check.sh full` green locally on macOS and on Linux, which is the floor that decides
   landing. A hosted run corroborates it when minutes are available and is not the gate. The pull request lists
   the checks it ran.
6. **Nothing for zetesis in this change.** A later pin bump is a separate zetesis pull request.

## Open items

1. *Resolved 2026-12-04:* the rename to `KnownMistake` is confirmed (Decision).
2. **Name the first `Hint`-severity producer.** No existing diagnostic is hint-grade, and re-grading a shipped
   identity changes a stable table, which base §6.1 calls a visible breaking change. The producer is a new
   diagnostic for accepted input where nothing is wrong and the tool can still say something useful. Zetesis
   Architect proposes it, with its golden, before the implementation pull request is opened; until it is named
   the `Hint` variant does not land, by the producer rule above.
3. **The exact human-view layout of a suggestion** is settled by its goldens in the implementation pull
   request and is reviewed there; this ruling fixes the content, not the columns.
4. *Resolved 2026-12-04:* AGENTS.md paraphrases the standing bar and points to zetesis ruling 0010 (Decision).
