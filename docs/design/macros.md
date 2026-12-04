# themelios-macros — tier design

2026-09-10, revised through 2026-10-04 (§13). The design of record, which the build
follows; §13 records each revision. This document is the API design of
`themelios-macros` — the surface-macro tier, its vocabulary, expansion
architecture, semantics, and assurance — derived from the v1 specification
(`docs/specification.md`, cited as *spec §n*), the syntax tier design
(`docs/design/syntax.md`, *syntax §n*), the program tier design
(`docs/design/program.md`, *program §n*), and the grammar of record
(`docs/grammar.md`, *grammar §n*); a bare *§n* cites this document's own
sections. It is written to stand alone in the sense the specification is: a
reader holding this repository and public sources can check every claim. Where
this document and the specification disagree, the specification governs and the
disagreement is a defect here.

This design covers the **construction-macros tranche** — the sugar that fronts
the syntax tier's parser (through the token-source door the syntax tier built
for this consumer) and the program tier's constructors, which spec §11 places
"after stages 2–3." The extraction and registration attributes, and the
solve-adjacent macros, are named here as deliberate absences (§4) and land with
the tiers they front.

---

## 1. What themelios-macros is

`themelios-macros` is the third *surface* over construction, above the two the
program tier already provides (program §7): the spelled-out constructors, and
the raise. It is **sugar over those constructors — a spelling, not a
representation.** Everything a macro builds is buildable by hand; the macro adds
a register that reads as the logic it declares, and reaches nothing a
hand-written constructor call could not.

It is a **procedural-macro crate**, and thus a *client* of two lower tiers
(program §7.4):

- of **`themelios-syntax`** — the real parser under the macro dialect (grammar
  §9), reached through the **token-source door the syntax tier built and named
  for this consumer** (syntax §4.3, §15): the macro is a `TokenSource`, one of
  the two sources "one parser reads," so law 1 is "discharged by construction."
- of **`themelios-program`** — the smart constructors (program §7.1) a macro
  expands to, and the raise (program §8), which the macro runs *at compile time*,
  over a splice-free view of the fragment, to borrow the tier's lowering
  diagnostics (§5.3). The raise is not in the runtime path — the expansion is
  constructor calls — so it is neither a runtime step nor a runtime safety net.

The crate adds **no representation of its own**: no ASP grammar, no `Program`
variant, no fragment reader. Its two owned artifacts are both spellings, not
representations: (a) the **`TokenSource`** that maps Rust's token model onto the
roster (grammar §9), emitting the syntax tier's `SPLICE` token where a `$` marks
one; and (b) the **codegen** that walks the parser's *typed AST* and emits the
program tier's constructor calls — the "expands to the public constructors, a
spelling" of program §7.4. The equality witness (§11) holds that spelling exact.

**This tranche delivers nine construction macros** (§4, §8): `atom!`, `fact!`,
`rule!`, `constraint!`, `minimize!`, `maximize!`, `show!`, `external!`, and the
program-level block `program!`. What it is *not*, this tranche: the
`#[derive(Extract)]` / `#[derive(Facts)]` and `#[external]` attributes, and the
solve-adjacent `scenario!` / `query!` — each a named, reasoned absence (§4).

## 2. What this design is for

The specification fixes the macro tier's law and floor (spec §8), the grammar
document fixes the interpolation dialect (grammar §9), the syntax tier builds the
token-source door and the `SPLICE` roster the macro drives (syntax §4.3, §6.1,
§15), and the program tier states what this tier expands to (program §7.1, §7.4).
This document turns those into an implementable design: the expansion
architecture (§5), the dialect realization (§6), the splice surface (§7), the
vocabulary with its signatures (§8), the diagnostics (§9), the dependency and
trust posture (§10), and the assurance that holds it (§11).

Its acceptance is program §16's construction half of the *first-solve* witness:
a program built through the spelled-out constructors and through the macros is
**structurally equal**. That equality is the proof a construction macro is only
sugar, and it is this tier's load-bearing test (§11).

**This design has failed when any of the following holds** (the negations of its
claims, gathered here as program §2 and grammar §2 gather theirs, so a reader
checks drift at a glance):

- The equality witness fails for any macro — a value it builds is not
  structurally equal (up to provenance, program §5.2) to the value built through
  the spelled-out constructors.
- A macro reaches a `Program`, `Statement`, or `Term` other than through the
  public constructors (program §7.1) — a second representation appears (spec §8
  law 2).
- A second reader of ASP syntax appears — anything other than the syntax tier's
  parser, reached through its token-source door, lexes or parses ASP (spec §2
  item 3, §5.2; spec §8 law 1).
- A splice becomes a second door into construction — a spliced value reaches a
  `Program` other than by crossing the conversion pillar (program §3.4) into a
  public constructor argument (grammar §9; spec §8 law 2).
- A macro-site syntax error is not the file parser's diagnostic mapped onto the
  macro's spans (spec §8 law 1; spec §2 item 9).
- A deferral (§4) ships without its reason, or without the clean compile-time
  refusal that marks its boundary.
- A panic escapes a macro on any input, or a documented failure is undocumented
  (spec §2 item 8, §4).
- An expansion names more than one runtime root, or a root other than the one the
  invocation selects or the default (§9).
- A facade's consumer needs a dependency on `themelios-program`, or a path at the
  invocation, to use the facade's macros (§9).
- The tier resolves a runtime by any means other than the selection or the default —
  a manifest read, a list of crates (§9).

The tier's placement is spec §11, stage 4: the crate "exists from the first
stage it can client; its vocabulary accretes with its enablers — construction
macros after stages 2–3." Stages 2 (syntax) and 3 (program + analysis) are
built; the construction surface and the token-source door are complete; so this
tranche is due.

## 3. The three laws — the correctness spine

Spec §8 binds every macro by three laws. They are this design's backbone, and
every later section realizes one.

1. **One grammar.** A macro that ingests ASP syntax hands its token stream to
   the real parser at compile time; a macro-site syntax error is the same
   rust-analyzer-grade diagnostic the file parser gives, mapped onto the macro's
   spans. *Realized in §5–§6: the macro is a `TokenSource` (syntax §4.3), so "one
   parser reads both" and the law is discharged by construction, not by a bespoke
   reader.*

2. **No second representation.** A macro expands to public smart-constructor
   calls only; everything a macro does is expressible spelled-out. *Realized in
   §5, §7: the expansion is §7.1 constructor calls generated from the parser's
   typed AST — "a spelling" (program §7.4) — and program §16's equality witness
   holds the spelling exact.*

3. **Specified interpolation.** Splicing Rust values into program syntax is the
   grammar document's macro dialect (grammar §9), carried structurally by the
   syntax tier's `SPLICE` token and `SPLICE_TERM` node (syntax roster), not an
   ad-hoc behavior. *Realized in §6 (the `TokenSource` emits `SPLICE`) and §7
   (the splice's conversion crossing).*

The laws also draw this tier's razor, which program §7.4 states and §4 applies:
**a macro that cannot reduce to a trivial expansion over an already-complete
surface is out of scope** — either its target has a gap (a missing constructor,
accessor, or conversion — *stop and report it*, never paper over it in the macro)
or its target does not exist yet (*defer it*, and say so). Cleverness in a macro
is the smell that the surface beneath is incomplete; the syntax tier's
token-source door and `SPLICE` roster (syntax §4.3, §15) are the complete surface
this tier is built to consume, not to reinvent.

## 4. The tranche boundary

program §7.4 lists the macro tier's *eventual* vocabulary. The razor of §3
decides what belongs in *this* tranche: a macro belongs when it reduces to a
trivial expansion over the now-complete syntax (token-source door + `SPLICE`
roster) and construction surfaces. Each absence below is deliberate, so a reader
meets it as a decision, not an omission (program §7.4's own discipline).

**In this tranche.** The construction macros that front the program §7.1
constructors and parse through the syntax tier's fragment entries: `atom!`,
`fact!`, `rule!`, `constraint!`, `minimize!`, `maximize!`, `show!`, `external!`
— the last the `#external` **directive** macro (a statement in the program,
program §4.8), distinct from the `#[external]` attribute below — and the
program-level block `program!` (which builds the statement families the statement
macros build and refuses `#script`, §8). Their targets all
exist at this tier's base (§8 names each), so each reduces to a trivial expansion.
Each builds the complete head and body-element vocabulary its category admits — the
disjunction, choice, and head-aggregate heads and the set and function body
aggregates included (the fan-out map is §8) — so no head or body shape is deferred
within them.

**Theory atoms and theory-term splices are both in.** A theory atom — with or
without splices, `&sum { 1, 2 } <= n` or `&sum { $x } <= $bound` — is ordinary
syntax to the parser and codegens through the theory-term constructors like any
other node (its argument-list pool remains the raise's stated §17 exception,
unchanged by this tier). A splice in a theory-term position, which grammar §9
places in the v1 floor, is carried structurally by the syntax tier
(`ast::TheoryTerm::Splice`, syntax roster) and lands through the theory-term
algebra's ground-symbol leaf: the spliced value crosses the conversion pillar to
a `Symbol` (§7) and the codegen emits `TheoryTerm::Symbolic(…)` — the
ground-symbol leaf-lift constructor program §4.9 names between the ordinary and
theory term algebras. Both positions of grammar §9's splice floor — the term
and the theory term — are therefore delivered here.

**Deferred to the solve stage** (they front a surface that does not exist until
solve, and sit behind the pre-solve discussion):

- `scenario!` — a reusable, named assumption configuration (spec §8's coined
  name). Assumptions are a solve-session concept (spec §9.4), and spec §3.2 maps
  `scenario!` to *blame*, a solve witness. **This design departs from program
  §7.4, which groups `scenario!` among the construction macros** — recorded here
  and in §13, not left for a reader to reconcile: its surface is a solve-session
  concept, so it lands with the solve tier, not this tranche.
- `query!` — the query surface (spec §9.7) is the solve/query tier's.
- The **`#[external]` attribute** — the `@`-function *registration* of spec §9.6
  (distinct from the `external!` directive macro above), which expands to the
  extension-surface registration the solve tier defines.

**Deferred pending the extraction seam.** Two attributes that cross the
conversion pillar (program §3.4) rather than parse text, inverses of each other:
`#[derive(Extract)]` — read-time, an answer set (or a projection) → a Rust
value, over the point accessors (program §7.4, §3.7) — and `#[derive(Facts)]` —
its construction-time inverse, a Rust value → a set of ground atoms, the bulk
analog of `ToSymbol` (solve §7.3). Both rest on the **structured-decode seam**
the program tier left provisional (program §3.4, §17) pending the by-value
`FromSymbol` door the extraction consumer needs, and both land with the solve
tier that defines their surfaces (solve §7.3, §9) — a reasoned deferral against
a named-provisional surface, not a gap.

## 5. The expansion architecture

Every construction macro is a procedural macro. `macro_rules!` has no role in the
expansion: law 1 requires the real parser at compile time, and a declarative macro
cannot run it (a facade's declarative wrapper, §9, forwards its tokens to the
procedural macro and parses nothing). The nine macros are **one engine behind N
entry points** — each entry
fixes a grammatical category (a term, a statement, a program) and a target
constructor family; the engine is shared.

For an invocation, the engine runs one pipeline, entirely at **compile time**
except the constructor calls it emits:

1. **Become a `TokenSource`** (syntax §4.3). The engine walks the Rust token
   stream per the dialect mapping (§6) and assembles a themelios text from the
   tokens' spellings, of which it is the authoritative tiler: it answers
   `token_at(at, mode)` from its own structured knowledge of where each token
   begins and ends — including forming theory-operator runs and `#`-keywords
   under the mode the parser requests — so **there is no re-lex whose fusion must
   be self-checked** (syntax §4.2). Where a `$` marks a splice it emits the
   syntax tier's `SPLICE` token; the source declares its own `id()` (§9,
   provenance).
2. **Parse through the fragment entry** for the category (`parse_statement` /
   `parse_term` / `parse_program`, syntax §6.1), driven over that `TokenSource`
   at `NestingLimit::DEFAULT` (128, syntax §6.6, referenced from §6.1; a macro
   body is human-bounded). The `EntryPoint` set is closed —
   `{Program, Statement, Term, TermValue}` (syntax §6.1) — so a *sub-statement*
   category, the atom of `atom!`, is reached not by a bespoke entry but by
   assembling a statement and extracting from its tree (§8); the statement macros
   likewise assemble the terminating `.` their fragment needs, and the four
   directive macros (`show!`, `minimize!`, `maximize!`, `external!`) assemble
   their leading `#`-keyword from the macro's own identity (`show!(p/1)` tiles
   `#show p/1.`), a caller writing the payload alone. The result is the
   syntax tier's **typed AST**, carrying splices structurally as
   `ast::Term::Splice` / `ast::TheoryTerm::Splice` nodes (syntax roster).
   `check_token_source_laws` (syntax §4.3) validates the source — the honest,
   tier-provided replacement for any bespoke reconstruction check.
3. **Diagnose at the rust-analyzer bar** (law 1). Syntax diagnostics come from
   the parse of step 2. Lowering diagnostics come from raising a **splice-free
   view** of the same fragment — each splice replaced by an inert **ground
   placeholder** (a constant, valid wherever a term may stand), so the raise runs
   its ordinary, documented behavior (program §8) with **no reliance on how it
   treats a splice**, and trips no positional lowering check the way an anonymous
   variable would (a splice in a `#const` value, say). That view yields exactly
   the fragment's *structural* lowering diagnostics — a splice's runtime value
   cannot bear on a compile-time diagnostic, so the placeholder loses nothing.
   Every error-severity syntax diagnostic — `Parse::errors()`, and no
   second filter — and every lowering diagnostic is re-emitted as a
   compile error at the **Rust span** the
   offending token came from (§9), the placeholder's span mapping back to its
   splice. A source text past base's coordinate limit (base §3) is itself a
   compile error. An input that would diagnose fails *at compile time*.
4. **Codegen from the typed AST.** The engine walks the splice-bearing AST of
   step 2 and emits the §7.1 constructor calls that build the value:
   `Term::function` / `Atom::new` / `Rule::new` / the directive constructors, one
   arm per AST node family, and `TheoryTerm::Symbolic(…)` at a theory-term splice
   (§7). At each `Splice` node it emits the spliced Rust expression crossed to a
   ground term (§7). The expansion is these public constructor calls and nothing
   else — law 2 — each named by an absolute path from the runtime root the
   invocation selects, the program tier's crate by default (§9).

**Totality — no panic on any input.** The codegen emits the §7.1 constructors,
some fallible on raw data: `Name::new` refuses a non-identifier, `Term::pool` an
empty pool (program §7.2). For the macro's *literal* content the failing case
cannot arise — a name reaching the codegen was classified `IDENTIFIER` /
`VARIABLE` by the §6 mapping (an identifier no class matches whole is a §6
dialect error, refused at compile time), the very invariant the raise §8 itself
rests on ("a bad name never reaches here — the lexer guaranteed the token's
class"), and a parsed pool is non-empty by the grammar. So the codegen discharges
each such `Result` with a documented `.expect()` naming the invariant, in the
base §9 / spec §10.4 discipline the parser and the coordinate seam (syntax §5.3)
already follow: a total operation whose body discharges a compile-time-established
invariant. The expect is unreachable on any input that compiles — an
ill-classified token or an empty pool is a compile error (§9), never a runtime
panic — so §2's "no panic on any input" holds. (A splice's *own* fallibility is
the caller's, handled inside `$( … )`, §7.)

**No lowering at runtime, and no runtime parse.** The expansion is a tree of
constructor calls; at runtime it builds the value directly, splices resolved. The
raise runs only at compile time (for lowering diagnostics, step 3); it is not in
the runtime path, and so not a runtime safety net. That a splice never reaches a
built `Program` is guaranteed by construction instead — the codegen emits a
constructor argument for every `Splice` node it walks (step 4) — and the equality
witness (§11), which compares each macro's value to the spelled-out constructors,
is what would catch a `Splice` the codegen ever failed to expand.

**Two spellings of one lowering, held equal.** The codegen (AST → constructor
calls) and the raise (AST → `Program`) are two spellings of the same lowering.
What holds them equal is **not** the §16 witness comparing them to each other —
the witness compares a value *built through the macros* against a value *built
through the spelled-out constructors* (codegen ≡ hand-construction), which is the
property the tier needs and proves (§11). What keeps the *diagnosed* fragment
(step 3's splice-free-view raise) and the *built* value (step 4's codegen) in
step is **not** a shared parse — they do not share one. The raise takes a
`Parse`, a `Parse` is obtainable only from a parse door (syntax §6.1), and the
raise must be handed a *splice-free* tree (a raised splice becomes an
anonymous-variable placeholder that trips spurious lowering checks — step 3); so
the diagnostic path **re-parses** the splice-free view — a *second* parse,
distinct from the splice-bearing parse of step 2 that the codegen walks. What
holds the two in step is instead an **isomorphism invariant**: the splice-free
view's token stream is the fragment's, with each `SPLICE` tile replaced by
exactly one ground-placeholder tile (step 3), so the two parses are isomorphic
modulo splice leaves — node for node identical away from the splices. The
fragment that raises clean is therefore the fragment the codegen builds, and a
diagnostic located on the view locates the real fragment. This is the lemma the
two-parse scheme rests on; §11's isomorphism check pins it, so it is a tested
property, not an implicit hope.

**Provenance.** Because the expansion calls the constructors, every node a macro
builds carries `Origin::Constructed` (program §6) — identical to a value built by
hand, which is why the §11 witness holds up to *and including* provenance class.
The macro projects no `proc_macro` span into a themelios `Location` (they are
different coordinate systems); a consumer that needs a value located in real
source parses a real file through the raise.

**The honest cost.** The compile-time work — parsing the fragment, and raising a
splice-free view of it for lowering diagnostics (step 3) — is `O(fragment)`, at
compile time; the runtime cost is the constructor calls alone, the same a
hand-written program pays. There is no runtime parse and no runtime lowering —
the codegen replaces both.

## 6. The macro-dialect realization

Grammar §9 defines the dialect over Rust's token model and assigns its
realization to this crate; the syntax tier provides the door (a `TokenSource`)
and the target token (`SPLICE`). The engine implements the mapping and answers
`token_at`; it invents no syntax. The mapping reads the ASP alone: an
invocation's runtime selection (§9), which is Rust rather than ASP, is read and
removed before it.

**The token mapping** (grammar §9, as the `TokenSource` answers it):

- A Rust identifier lexes by the name classes — lowercase-initial an
  `IDENTIFIER`, uppercase-initial a `VARIABLE`, `_` alone `ANONYMOUS`, `not` the
  keyword; an identifier no class matches whole (`__`, `_1`) is a dialect error.
- A Rust integer literal is a `NUMBER` **by value**. Rust's lexer reads an integer
  and the period after it as one float literal, `1.`, as at the end of `X > 1.` or
  `#show p/1.`; ASP has no float, and a file reads the same text as the number and
  the statement's period, so such a literal maps to both. A simple non-raw Rust string
  — one whose value grammar §4.4 spells verbatim (printable ASCII, no escape) — is
  a `STRING` **by its spelling**. A raw string or an escape-needing string, whose
  value §4.4 cannot carry verbatim, is a dialect error — refused, never guessed.
  Mapping such a string by its **value** instead — a raw string's contents
  (`r"raw"` → `raw`) or an escape unescaped, tiled as a `STRING` where §4.4 can
  spell the value and carried as a splice of that value (§7) where it cannot — is a
  **reserved seam** a later increment opens (§7, §12).
- `#` forms a keyword exactly when *span-adjacent* to the keyword's word (and,
  for `#sum+`, the `+` beyond it), read from the `proc_macro` spans; a `#`
  separated from its word is a dialect error. The `#`-word it forms — the `#`
  and the word it abuts, its leading `#` included — is classified through
  `themelios_syntax::fusion::keyword` (syntax §10.4), the single home of
  grammar §4.5's `#`-keyword roster the file lexer classifies through as well,
  so no keyword table lives in this crate; `#sum+` is formed beside the roster,
  as the file lexer forms it. This detached-`#` refusal is a
  **fallback-only guarantee**: the byte ranges the adjacency reads are exact
  only under proc-macro2's fallback backend (this crate's tests), and under real
  macro expansion a detached `# kw` is read benignly as `#kw` — the value the
  author meant, the imprecision erring only toward recognising the keyword,
  never toward a panic. The one dangerous keyword, `#script`, is refused
  *adjacency-independently* (`engine::script_keyword_span`), so `program!`
  catches it whether or not its `#` abuts the word.
- Rust punctuation maps one-to-one onto the operator roster; a multi-character
  operator exists where its characters are adjacent and joined, and the source
  forms an operator run by reassembling its `Spacing::Joint`-glued punctuation
  into text — up to a `#` or a `$`, which no operator contains, so each opens its
  own token however closely it follows (`S=#sum`, `X<$n`) — and munching that
  through `themelios_syntax::fusion::punctuation` (syntax §10.5), the single home
  of grammar §4.6's punctuation-and-operator formation the file lexer forms
  through as well: it reaches only the operator part of that roster, a bracket
  arriving as a Rust group it has already tiled, and a character the formation
  does not take (a bare `!`) is its own dialect refusal. Theory-operator runs
  form the same way inside theory expressions — the source forms them under the
  parser's `Theory` mode by calling `themelios_syntax::fusion::theory_operator`
  (syntax §10.3), the single home of grammar §4.7's operator formation the file
  lexer forms through as well.
- Comments do not exist in the dialect (Rust has removed them).
- `$` emits a `SPLICE` token over its marker and operand (§7).
- Every Rust token the mapping does not name is a dialect error at its span —
  any other float, char, and byte literals, suffixed numerals, lifetimes, raw
  identifiers (`r#not` is an error, never a way to spell the reserved name).

**The source owns its boundaries.** Because the engine answers `token_at` from
its own knowledge, two Rust identifiers that abut do not fuse and an intended
adjacency is never lost — the boundary questions a re-lex would raise do not
arise (syntax §4.2). Theory mode coalesces adjacent operator characters into one
operator (grammar §4.7), so the source separates two tiles from tokens the author
wrote apart wherever theory-mode lexing would merge them: `x + -y` keeps its two
operators, and a theory guard's closing `.` stays apart from the next statement's
`:-`. A run written joined, `<==>`, still coalesces into one theory operator, as in
a file. One spelling stays beyond the source's knowledge: Rust gives a literal no
spacing, so a numeral's period written directly against an operator inside a theory
atom (`10.:-`) reads as the period ending the statement, as the spaced `10. :-` does,
though a file reads that abutted run as one theory operator. The four token-source
laws (tiling, slice, determinism,
refusal — syntax §4.3) are what the source owes, and `check_token_source_laws`
is the standing check it passes; the `Theory` and `ScriptBody` modes the checker
does not exercise are held under the engine's own tests, over the inputs its
parser reaches (syntax §4.3).

**The span map.** Alongside the assembled text the engine records, for each
token, the `proc_macro` span it came from, so a diagnostic located in the text
(§5.3) maps back to the offending Rust token (§9).

## 7. Splices and the conversion pillar

A splice is grammar §9's interpolation: `$name` splices the value of a Rust
binding, `$( … )` splices any Rust expression. It stands where a **term or a
theory term** may stand — both positions of grammar §9's v1 floor (§4). The
`TokenSource` emits a `SPLICE` token for it (§6), and the parser carries it as an
`ast::Term::Splice` or `ast::TheoryTerm::Splice` node — no placeholder variable,
no re-lexing.

**The conversion crossing.** A spliced value is a Rust value that *denotes a
ground symbol*: it crosses the conversion pillar's `ToSymbol` (program §3.4),
the one surface the ground-time `@`-functions, read-time extraction, and these
splices all share, so the three never diverge. At each `Splice` node the codegen
(§5.4) emits the value crossed to a ground symbol — `ToSymbol::to_symbol` — then
landed in that position: `From<Symbol> for Term` in a term position (program
§3.4, the lossless-inward door), `TheoryTerm::Symbolic` in a theory-term position
(the ground-symbol leaf-lift, program §4.9). The splice is thus never a second
door into construction: it is a value handed to the same conversion pillar every
other extension point uses, landing in the same public constructor a spelled-out
term would.

**The splice-able types.** `ToSymbol` admits the lossless-inward Rust scalars —
`i8`, `i16`, `i32`, `u8`, `u16`, `str`, `String` (program §3.4) — so those are
what a bare `$x` may splice; a non-`ToSymbol` type is a *compile error*, the
trait bound the emitted conversion carries being exactly "refuses at the
constructor doors the expansion calls" (grammar §9; spec §8 law 2). A fallible
landing — an `f64` through a rounding adapter (program §3.4) — is written *by the
caller inside the splice* (`$( round(x)? )`), where its `Result` is the caller's,
not the macro's to hide. An already-built themelios value (a `Symbol`, a `Name`,
a `Term`) is **not** splice-able through this floor — the conversion pillar has no
`ToSymbol` for them — and is expressed through the spelled-out constructors
instead, the direction spec §8 law 2 guarantees (grammar §9's "the converse is
not promised"). Splicing a *constant* by `Name` would want a `ToSymbol for Name`
(a `Name` denotes a constant symbol); that impl is a candidate program-tier
addition for a later increment, noted so its absence here is deliberate, not
overlooked.

**The asymmetries, stated.** A by-value integer literal means a macro body admits
a spelling a file does not — a Rust numeral may be `0o17` (the value crosses, the
spelling does not). Its string counterpart — a Rust string's escapes producing a
value grammar §4.4 cannot spell, carried as a splice of that value — is the
by-value string mapping's **reserved seam** (§6, §12); until it opens a macro
string is the §4.4-spellable subset by its spelling, and a raw or escape-needing
string is refused, not respelled. **Primed
names** (`a'`) are inexpressible in macros — Rust identifiers carry no primes —
and remain expressible through the spelled-out constructors. **A `#script`
body** is inexpressible in a macro and refused, not mangled: its `ScriptBody` is
verbatim, whitespace-significant text (grammar §4.8), and a macro body arrives
already lexed by Rust with its spacing normalized and comments gone (grammar §9),
so a faithful body cannot be recovered from the tokens' spellings — most sharply
a Python `#script`, where indentation is semantics; `program!` therefore refuses
`#script` at the macro site (§8).

## 8. The vocabulary

Each macro fixes a grammatical category and a target family, parses ASP under
the dialect (§6) with splices (§7) through the syntax tier's fragment entry
(syntax §6.1), and codegens (§5.4) the value. All parse under `Dialect::Clingo`
— the richer, membership-authority dialect (grammar §3); a consumer wanting
ASP-Core-2 semantics reaches for the raise doors directly. Signatures name the
*value each builds*; the by-hand equivalent it equals is the program §7.1
constructor named. A directive macro supplies its leading `#`-keyword from its
own name (§5) — the caller writes the payload alone. Any of the nine may open its
input with a runtime selection, `#![crate = path]`, before the payload (§9).

- **`atom!(-? name(args…))` → `Atom`.** There is no atom entry in the parser's
  closed `EntryPoint` set (§5.2), and the `Term` entry would read `-p` as
  *arithmetic* negation (`UnaryOp`), not the strong negation an atom wants. So
  `atom!` reaches atom (head) position by **assembling a fact**: it appends the
  terminating `.`, parses through `parse_statement` — where the tree resolves
  `-p` as strong negation positionally (program §3.3, §8) — requires a
  single-atom head, and codegens that `Atom` (a head that is a disjunction,
  choice, or aggregate is a macro-site error). Equals `Atom::new` /
  `Atom::constant`.
- **`fact!(head)` → `Rule`.** A fact — a head with the empty body. Equals
  `Rule::fact`.
- **`rule!(head :- body)` → `Rule`.** A rule read as the rule. Equals
  `Head::when`.
- **`constraint!(:- body)` → `Rule`.** An integrity constraint. Equals
  `Rule::constraint`.
- **`minimize!(…)` / `maximize!(…)` → `Optimize`.** An optimization statement,
  each element a weighted term at a priority. Equals `minimize` / `maximize`
  (program §4.7).
- **`show!(…)` → `Show`.** A `#show` directive. Equals the `Show` constructor
  (program §4.8).
- **`external!(…)` → `External`.** A `#external` **directive** (the atom, its
  body, and the carried-not-meaningful value, program §4.8). Equals
  `External::new`. Distinct from the `#[external]` attribute (§4).
- **`program!{ s₁. s₂. … }` → `Program`.** A block of statements-with-splices,
  parsed through `parse_program` and codegen'd as one program (assembled through
  `Program::of`, program §7.1) — the natural inline-ASP surface for the ASP
  author (program §7.3), the program-level of spec §8's levels. It **refuses
  `#script`** at the macro site (§7): a verbatim script body cannot be recovered
  from Rust tokens, so refusal beats a mangled body; a script belongs in a file
  raised through program §8. Its statements are the families the statement
  macros build (below).

**Statement coverage.** A construction builds the statement families the statement
macros name — a rule (a fact, a rule, or a constraint), an optimization statement, a
`#show`, and an `#external` — through its own macro or as a statement of a `program!`
block. Any other well-formed statement — a weak constraint, a `#const`, `#include`,
`#project`, `#defined`, `#edge`, or `#heuristic` directive, a theory definition, or a
query — is a located compile error at the construction site, never a fabricated value,
as is the `#program` delimiter, which the value lifts into its part structure rather
than holds as a statement (program §4.1); `#script` is refused before the parse (§7).
The program tier constructs each of those families; the codegen that would build them,
and the parted assembly the delimiter needs, are reserved seams (§12).

**Head and body-element coverage.** The statement macros that carry a head or a body
— `fact!`, `rule!`, `constraint!`, and every statement of a `program!` block — build
the complete head and body-element vocabulary, each family fanning out to its program
§7.1 constructor as the raise does (program §8): a disjunction head to
`Disjunction::new`, a choice head to `Choice::new` (its two optional guards over
`ChoiceElement::new`), a head aggregate to `HeadAggregate::new` (elements that
*derive* a literal), and a body aggregate to `FunctionAggregate::new` or
`SetAggregate::new` (elements that *test*), wrapped by its own default negation
through `From<Aggregate>` / `not` / `not not`. The one AST arm carrying both choice
and head aggregate — `ast::Head::Aggregate`, whose payload is the enum `ast::Aggregate
= Set | Function` — fans out by that discriminator (a **set** to `Choice`, a
**function** to `HeadAggregate`), and the same `ast::BodyElement::Aggregate` fans a
**set** to `SetAggregate` and a **function** to `FunctionAggregate`: head-versus-body
is positional, so the one `#count { … }` node is a `HeadAggregate` in a head and a
`FunctionAggregate` in a body. A guard is the `Guard` struct — an optional relation
(absent is the grammar's default for its side) over a bound term. A choice or
disjunction element *splits* a conditional literal into its literal and condition; a
body set element keeps it whole — the raise's two readings (program §8), mirrored.

**Composition and return types.** A statement macro returns its *specific* family
type (`Rule`, `Show`, `External`, `Optimize`), not an erased `Statement`, because
the specific type is the more useful value and composes into a program through
the program tier's statement coercions (`Into<Statement>`, program §7.1) at no
ceremony. `atom!` returns `Atom`; `program!` returns `Program`. All roads reach a
structurally-equal `Program` (§11).

## 9. Diagnostics

Law 1 requires a macro-site syntax error to read as the file parser's does. The
engine delivers this through the **span map** (§6): the compile-time parse and
the splice-free-view raise (§5.3) produce diagnostics located in the assembled
text; each is translated through the span map to the `proc_macro` span of the
Rust token that produced it, and emitted as a compile error there. Because the
`TokenSource` owns its boundaries (§6), each token answers from a Rust token's
tile, and the separators the source places between tiles are whitespace, so a
diagnostic never lands on separator text.

The diagnostics carried are the syntax tier's `SyntaxError` and the program
tier's `LowerError`, both lowering to base's normal form (base §6.5; program §8)
— one model, so a macro-site diagnostic reads exactly as the file parser's, at
the rust-analyzer bar (spec §2 item 9). Dialect errors of the mapping itself
(§6 — a float literal other than an integer and its period, a detached `#`
(refused only under the fallback backend; real expansion reads it benignly),
`r#not`), a non-`ToSymbol` splice (§7), a non-single-atom `atom!` head (§8), a
`#script` in `program!` (§7), and a malformed runtime selection (below) are the
engine's own diagnostics, located at the offending Rust token's span and worded
in the same register.

**Hygiene and the runtime root.** The expansion names every program-tier item by
an absolute path from one **runtime root** — the program tier's crate,
`::themelios_program`, unless the invocation selects another — and the only other
items it names are the caller's own `::std` vectors and options, so it compiles
regardless of the caller's imports, and no name in scope at the macro site can
capture it. A `$( … )` splice's expression is emitted in the caller's context — it
*should* see the caller's bindings, which is the point of a splice.

A proc-macro crate can export only macros, so the runtime the expansion names must
be reachable from the calling crate. A caller that depends on `themelios-program`
under its own name needs nothing more. Any other caller selects the root by opening
the invocation with a **runtime selection**, `#![crate = path]`, where `path` is a
Rust path to the program tier's crate root: `::tp` from a caller that renamed the
dependency `tp`, or a path through `$crate` from a facade's wrapper (below).

- **One inner attribute, at most once, first.** An inner attribute applies to the
  item it is written in, here the whole invocation, and ASP never opens with `#!`, so
  the selection and the payload cannot be mistaken for each other.
- **The key is `crate`**, the name the Rust ecosystem gives this option
  (`#[serde(crate = …)]`, `#[tokio::main(crate = …)]`). The path is unquoted, so a
  `$crate` in it keeps the hygiene a string would lose.
- **Read before the mapping, emitted unchanged.** The engine reads the selection
  before the dialect mapping (§6) and emits its tokens, spans and all, as the root of
  every constructor path. The expansion uses either the selected root or the
  default, never both, so it names exactly one runtime.
- **Malformed is a compile error at its tokens**: no `crate` key, a value that is
  not a path, a second selection, or a selection that is not first. A relative path
  resolves at the call site like any path the caller writes. An absolute one
  (`::name`, or a path from `$crate`) cannot be captured.

**A facade** is a crate that re-exports the program tier and these macros under its
own name, so that a consumer depends on it alone; the `themelios` facade (spec §11,
stage 8) is one. It forwards each macro through a declarative wrapper that selects
the facade's own re-export through `$crate`. `$crate` resolves to the facade however
a consumer names it, so the wrapper keeps working under a Cargo rename:

```rust
#[doc(hidden)]
pub mod __private {
    pub use themelios_macros;
    pub use themelios_program;
}

/// `program!{ … }`, through this crate's runtime: a whole-program block.
#[macro_export]
macro_rules! program {
    ($($body:tt)*) => {
        $crate::__private::themelios_macros::program! {
            #![crate = $crate::__private::themelios_program]
            $($body)*
        }
    };
}
```

Each of the nine macros gets one such wrapper.

- **What the consumer writes.** `facade::program! { … }`, or `z::program! { … }`
  under a Cargo rename, or the imported macro (`use facade::program;`). It needs no
  dependency on `themelios-program` and writes no path at the site.
- **Tokens pass through unchanged, under rustc.** The wrapper forwards the
  consumer's tokens as they are, so splices resolve in the consumer's scope and
  diagnostics land on the consumer's tokens, as at a direct call.
- **rust-analyzer reads a wrapped invocation by its own rule.** Its declarative
  expansion never joins a forwarded token's last punctuation to what follows it — a
  deliberate departure from rustc that its macro-by-example transcriber states
  (`crates/mbe/src/expander/transcriber.rs`, observed at rust-analyzer 1.97.1) — and
  the token positions it hands a macro are placeholders. So in the editor a wrapped `:-`
  arrives as `:` and `-` apart and reads as `: -`, and so does any operator that is
  not also a Rust operator (`:~`, `**`, a longer theory operator); the macro cannot
  tell the two apart. The editor may then show an error, or a different reading,
  that the build does not have. The build is exact. A facade author tells their
  consumers so; the facade-owned door of §12 is the remedy, should a client need
  the editor exact through a facade.
- **Inside the facade.** The same wrappers work in the facade crate itself, where
  `$crate` names that crate.

The hidden module is the established Rust idiom for paths a macro needs and a user
should not name, as in serde's and futures' `__private`. Its re-exports promise
nothing beyond the wrappers that use them.

The tier knows no facade by name. It consults no list of crates and reads no
manifest, so any crate can be a facade. The values a facade's macros build are the
program tier's own types, under whatever name the facade re-exports them.

## 10. Dependencies and trust

Spec §12.5 rules the posture: **`-macros` carries the proc-macro toolchain
only.** Concretely:

- **Compile-time dependencies of the macro crate:** `themelios-syntax` (to parse
  through the token-source door) and `themelios-program` (to raise for
  diagnostics), plus **`proc-macro2` and `quote`**. `proc-macro2` is argued: its
  token types can be constructed and manipulated *outside* a compile invocation,
  so the dialect mapping and the `TokenSource` (§6) — the crate's owned artifacts
  — are unit-tested directly against the coverage and property discipline (§11)
  rather than only through a compile harness; `quote` is the ergonomic emission
  of the constructor calls. Both are pinned, ubiquitous, and run only at compile
  time.
- **`syn` is declined.** This crate walks a *bespoke* token grammar (the dialect,
  §6), not Rust's grammar; Rust-AST parsing is the wrong tool, and hand-walking
  the token stream is the dependency policy's default ("hand-writing is the
  default where hand-writing is reasonable", spec §12.5). The one place a Rust
  expression is handled — a `$( … )` splice — is *captured and re-emitted*, a
  token-group operation `proc-macro2` serves without parsing.
- **Runtime dependency of the expansion:** `themelios-program` alone (the
  constructor calls), reached through the runtime root (§9) — the caller's own
  dependency, or a facade's re-export of it. The expansion names no syntax-tier
  type, so a consumer's runtime graph gains only the program tier it already has.

The proc-macro toolchain runs **at compile time**; it is in no shipped closure.
`forbid(unsafe_code)` holds; no build script; the structural trust checks
(FFI-free, no build script) apply as in the tiers beneath (program §16). The
compile-fail instrument (§11) is a **dev-dependency** (`trybuild`), outside the
shipped closure exactly as `proptest`, `criterion`, and `serde_json` are beneath.

## 11. Assurance instruments

Per spec §11 the stage is not done until these are green; each is documented with
what it proves and what it cannot (spec §10.2).

- **The equality witness — the load-bearing acceptance** (program §16, the
  construction half of *first-solve*, spec §3): for every macro, the value it
  builds is **structurally equal** (up to, and here including, provenance —
  program §5.2, §6) to the value built through the spelled-out constructors it
  names in §8. This is the proof the codegen is a faithful spelling of the
  constructors, and the check that would catch a `Splice` node the codegen ever
  failed to expand (§5). A macro that *cannot* be made to satisfy it is the §3
  razor firing — a signal the surface beneath has a gap — reported (stop), never
  papered over.
- **The token-source laws** (`check_token_source_laws`, syntax §4.3): a standing
  check that the macro `TokenSource` tiles and slices lawfully, over generated
  and corpus inputs; the `Theory` and `ScriptBody` modes the checker does not
  reach are held under the engine's own mode tests (§6).
- **The floor mapping** (spec §3.2): each in-tranche macro carries the witness
  that exercises it — `atom!` / `fact!` / `rule!` / `constraint!` and `program!`
  under *first-solve*, `minimize!` / `maximize!` under *optimization*, `show!`
  under *enumeration*, `external!` under *multi-shot*. Where a witness's
  *behavior* needs the solve tier (multi-shot for `external!`), the
  structural-equality half is proved here and the behavioral half is seeded for
  the stage that runs it; a macro absent from this mapping would be a visible gap
  (spec §3.2). The deferred macros (§4) carry their witnesses when they land.
- **Property laws (proptest)** over the crate's owned logic: the dialect mapping
  (§6) — every named Rust token maps to its roster token, every unnamed token is
  a dialect error; and a **splice round-trip** — a program written with splices
  of generated ground values (in term *and* theory-term positions) equals the
  same program written with those values spelled in place (the equality witness,
  generated).
- **The diagnostics isomorphism** (§5): over a corpus of splice-bearing
  fragments, the splice-bearing parse tree and the splice-free view's parse tree
  are identical after mapping each `SPLICE` / `SPLICE_TERM` node to its
  ground-placeholder node — the lemma that makes a diagnostic computed on the
  re-parsed view (§5, step 3) a faithful diagnostic of the fragment the codegen
  builds, so a later change to the tiling cannot silently desynchronize the two
  parses and point a macro-site error at the wrong span.
- **Golden snapshots**, reviewed: representative expansions, and the macro-site
  diagnostics rendered through base's human view at the rust-analyzer bar (the
  diagnostics-quality discipline, spec §2 item 9).
- **Compile-fail tests** (`trybuild`, §10): a macro-site syntax error, a dialect
  error (§6), a non-`ToSymbol` splice (§7), a non-single-atom `atom!` head (§8),
  a `#script` in `program!` (§7), a statement family no construction builds (§8),
  and each malformed runtime selection (§9) produce the expected compile error at
  the expected span — the direct test of law 1 and of the refusals' clean
  boundary.
- **The facade witness** (§9). Consumer crates outside this one, in the workspace,
  build every macro's value and compare it with the value the spelled-out
  constructors build, up to and including provenance and counted repeats. The
  splices, strong negation, choice, head, and body aggregates, and `#show` are among
  the values compared, for empty and nonempty programs. Between them the consumers
  cover:
  - a neutral test facade, using its own wrappers within itself;
  - a consumer that depends on that facade alone, under a Cargo rename, through both
    the qualified and the imported macros;
  - a consumer that uses the macros directly with the program tier renamed and
    selected by path, beside an unrelated crate named `themelios_program` that
    neither its own expansion nor the facade's may resolve.

  An error inside a facade invocation lands on the consumer's token. The witness
  proves the mechanism in this workspace; a facade elsewhere carries its own
  consumer test.
- **Standing checks:** the workspace coverage floor as a tripwire, at the
  estate's per-file bar; documentation examples that run; `forbid(unsafe_code)`
  and the structural trust checks; unused-code and unused-result denied (spec
  §5.2).

## 12. Reserved seams and non-goals

Named reserved seams — deferred with their reasons and arriving consumers, never
gaps (the deferrals of §4 and §6, gathered):

- **The remaining statement families** — a weak constraint, the `#const`,
  `#include`, `#project`, `#defined`, `#edge`, and `#heuristic` directives, a theory
  definition, and a query (§8). The program tier constructs each, so each is a trivial
  expansion once the codegen gains its arm. They wait because this tranche stated the
  boundary rather than widened it, and no consumer has yet needed one in a
  construction; the first that does — a weak constraint is the likeliest, the inline
  optimization an ASP author writes — is the arriving consumer. Until then each is a
  located compile error, never a fabricated value. `#script` stays refused (§7).
- **Parts in `program!`** — the `#program` delimiter (§8). It is no statement of the
  value: program §4.1 lifts it into the program's part structure, so supporting it
  changes the block's assembly from `Program::of` to `Program::of_keyed_nodes`
  (program §7.1) rather than adding an arm. It arrives with the first construction that
  needs a parted program, and is a located compile error until then.
- **Further splice sites** — names, tuples, statements (grammar §9): future
  vocabulary, each admitted on argument as the tiers accrete; the v1 floor is the
  term and the theory term (both delivered here, §4, §7). A `ToSymbol for Name`
  (splicing a constant, §7) is the near candidate.
- **The by-value string mapping** — a raw string or an escape-needing string,
  whose value grammar §4.4 cannot carry verbatim, is refused today (§6); a later
  increment maps such a string by its **value** — tiled as a `STRING` where §4.4
  can spell the value, carried as a splice of that value (§7) where it cannot — so
  a macro body may spell a string value a file reaches only by an escape or a raw
  literal. Refused until then, never guessed.
- **The extraction and registration attributes** — `#[derive(Extract)]`,
  `#[derive(Facts)]`, `#[external]` (§4): land with the structured-decode seam
  (program §3.4, §17) and the extraction / `@`-function surfaces the solve tier
  defines (solve §7.3, §9; spec §9.6).
- **The solve-adjacent macros** — `scenario!`, `query!` (§4): land with the
  solve session and query surfaces they front.
- **A facade-owned procedural door** (§9). The source mapping and the codegen as a
  library a facade's own procedural macro calls with its root, so the facade's
  macros reach a consumer with no declarative wrapper between, and rust-analyzer
  reads them as rustc does. It changes what a facade must build, a procedural macro
  crate of its own, so it arrives with the first client that needs the editor's
  reading exact through a facade; until then the wrapper is the mechanism.

Non-goals, absolutely: a second parser or grammar of ASP (spec §2 item 3, §5.2)
— the one grammar is the syntax tier's, reached at compile time through its
token-source door; assembling ASP as a runtime string to re-parse (never
render-then-parse — the macro tiles tokens through a `TokenSource`, at the token
level, and codegens the value); a verbatim `#script` body through a macro (§7,
refused not mangled); styled formatting (the formatter satellite); and any
representation of a program (the program is the program tier's, always). The
codegen (§5.4) is emphatically **not** a non-goal: it is spec §8 law 2's "expands
to the public constructors, a spelling," and program §16's witness is what keeps
it a spelling and not a second representation.

## 13. Revisions

Refinements this design makes to the specification and to the sibling designs,
recorded here rather than left silent so their successors carry them; each a
deliberate evolution with its argument, not a drift.

- **`program!` is in this tranche.** Spec §8's floor set enumerates the
  statement- and element-level construction macros and names "program-level" as
  a level, but lists no `program!` by name. This design admits the program-level
  block now: it is enabled by stages 2–3 (the fragment entries and the
  constructors), it is the natural inline surface for the ASP author (program
  §7.3), and it builds the `Program` the §11 witness compares.
- **`scenario!` is classed solve-adjacent, departing program §7.4** (§4). program
  §7.4 groups `scenario!` among the construction macros; this design defers it to
  the solve stage, because its surface (a named assumption configuration) is a
  solve-session concept (spec §9.4) and spec §3.2 maps it to a solve witness
  (*blame*). Recorded so the two tier documents do not silently disagree.
- **The proc-macro toolchain, read as `proc-macro2` + `quote`, `syn` declined**
  (§10). Spec §12.5 says "the proc-macro toolchain only"; this design reads that
  as the minimal set the job needs and argues `syn` out, the bespoke token
  grammar making Rust-AST parsing the wrong tool.
- **The runtime root, for a facade** (2026-10-03; §5, §9, §10, §11). The expansion
  named the caller's own dependency on `themelios-program`, and the facade was a
  stated forward dependency. An invocation may now select the runtime root with
  `#![crate = path]`. A facade forwards each macro through a declarative wrapper
  that selects its own re-export through `$crate`, so a consumer that depends on the
  facade alone, under any name, builds the program tier's own values. The facade
  witness holds the mechanism.
- **The statement boundary, stated** (2026-10-03; §8, §12). The constructions
  build rules, optimization statements, `#show`, and `#external`, and the design
  now says so. It had described `program!` as a block of any statements. The other
  statement families, and the `#program` delimiter, are located compile errors,
  recorded as reserved seams with their reasons and arriving consumers.
- **rust-analyzer's reading of a wrapper** (2026-10-04; §9, §12). rustc forwards
  the consumer's tokens unchanged; rust-analyzer re-spaces a forwarded token's
  punctuation, so the editor's reading of a wrapped invocation can differ from the
  build's. The design says so, and records a facade-owned procedural door as the
  seam that would avoid it.
- **An operator run ends before `#` and `$`** (2026-10-04; §6). The mapping glued
  a joint `#` or `$` into the operator run before it, refusing `S=#sum`,
  `#true;#true`, `:-#count`, and `X<$n`, which grammar §9 admits. The design now
  states that the run takes operator characters only, so a keyword and a splice
  each open their own token.
- **An integer before a period** (2026-10-04; §6). Rust's lexer reads `1.` as one
  float literal, so `program!` refused any statement whose last token before its
  period is an integer (`X > 1.`, `#show p/1.`). Such a literal now maps to the
  number and the period, as a file reads the text.
- **Tokens written apart stay apart under theory mode** (2026-10-04; §6). The
  source chose its separators under normal mode alone, so inside a theory atom
  two operators the author wrote apart coalesced into one: `&a { x + -y }` built
  the term `x +- y`, and `&sum { x } <= 10 . :- p.` one statement where a file
  holds two. The source now separates such tiles wherever theory-mode lexing would
  merge them; a run written joined still forms one theory operator. A numeral's
  period written against an operator (`10.:-`) is the one spelling it cannot tell
  apart, and the design says so.
