# 0003 Complete the clingo and clingcon backends behind `themelios-solve`

**Status:** Accepted. Gregory decided the goal (11:15 AM), the pins (clingo 5.8.3 and clingcon 5.2.2) and the
build (vendored source, static) on 2026-12-04, and that the October design of record governs (11:32 AM). At
11:38 AM he decided three scope questions: projection follows as its own ruling, every diagnostic carries a
caller key, and zetesis joins the shared test as a zetesis 0.10.0 acceptance test. Forge implements it in the
pull request order of Ruling 2.

**Date:** 2026-12-04

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 11:00 AM America/Chicago: "when it comes to our zetesis work, as we move towards version 0.10.0, we should also do a systematic cleanup, dedup effort etc. and use ub-mode crap tools etc. to kind of "Marie Kondo" and streamline the codebase to make it an exemplary and lean system. This can also in principle apply to the themelios work and I would like to complete the themelios-solve clingo and clingcon integration."
Meaning: operationalization by Zetesis Architect: the clingo and clingcon integration is its own ruling, this one, separate from the themelios cleanup pass, ruling 0002.

Card: none (typed)
Asked: none (typed)
Picked, 11:15 AM America/Chicago: "one note on themelios - since we are adding the hints etc. I also want to complete the clingo and clingcon integration for themelios solve since that will enable quite a few items to be built on top of themelios and will "make themelios essentially feature complete""
Meaning: operationalization by Zetesis Architect: the integration runs in the same push as ruling [0001](0001-v1-suggestions-and-hint.md) (suggestions and `Severity::Hint`), at equal priority, and does not wait for 0002. Its goal is a themelios that is feature complete as a base layer: the clingo and clingcon backends are complete behind `themelios-solve`, so downstream work builds on the public API without workarounds. "Feature complete" means the capability table of Ruling 1 is closed, each row by its acceptance test.

Card: "Which clingo and clingcon should themelios pin?", 2026-12-04 11:31 AM America/Chicago
Asked: Which clingo and clingcon should themelios pin? Options: "clingo 5.8.3 and clingcon 5.2.2 (recommended)" /
"Keep 5.8.2 and 5.2.1" / "5.8.3 for the adapter, 5.8.2 for the differentials"
Picked: "clingo 5.8.3 and clingcon 5.2.2 (recommended)"
Meaning: operationalization by Zetesis Architect: themelios pins clingo 5.8.3 and clingcon 5.2.2 everywhere: the vendored sources of the `-sys` crate, the design of record, and `pixi.toml`, which supplies the differential oracles. zetesis 0009 has the same primary clingo, so the two projects compare against one clingo. The existing differentials are re-run against 5.8.3 in their own pull request (Ruling 2, step 2).

Card: "Where should the themelios adapter build clingo from?", 2026-12-04 11:31 AM America/Chicago
Asked: Where should the themelios adapter build clingo from? Options: "Vendored source, static, as designed
(recommended)" / "System or pixi libraries" / "Both, chosen by feature"
Picked: "Vendored source, static, as designed (recommended)"
Meaning: operationalization by Zetesis Architect: `themelios-potassco-sys` builds libclingo and libclingcon from their unmodified upstream sources, as submodules at the release commits of 5.8.3 and 5.2.2, linked statically, on macOS and Linux, as the October design says. No system or pixi library is linked. Under Gregory's disk-hygiene bar, the `-sys` pull request measures and reports the cost (Ruling 2, step 3).

Card: none (typed)
Asked: none (typed)
Picked, 11:32 AM America/Chicago: "the themelios clingo and clingcon integratoin should be straightforward since I believe it was cleanly designed"
Meaning: operationalization by Zetesis Architect: the October design of record governs the implementation (Ruling 0). Pull requests implement it as written. Where one finds the design does not hold, it stops and brings a specific question to Zetesis Architect, which goes to Gregory through Chief; it does not redesign.

Card: none (typed)
Asked: none (typed)
Picked, 11:37 AM America/Chicago: "note that KRML should be treated as a mission critical production compiler now and be kept to the same zetesis/themelios quality floor"
Meaning: operationalization by Zetesis Architect: KRML is a consumer held to the same quality floor as themelios, so what it needs of `themelios-solve` is specified and tested like any other capability, not left to workarounds. This decides nothing about KRML's own code. It is the reason for Ruling 7 and for the test rows C16 to C20.

Card: "Should themelios-solve add projected enumeration?", 2026-12-04 11:38 AM America/Chicago
Asked: Should themelios-solve add projected enumeration? Options: "After 0003, as its own small ruling
(recommended)" / "Add it to 0003 now" / "Keep it reserved; KRML works without it"
Picked: "After 0003, as its own small ruling (recommended)"
Meaning: operationalization by Zetesis Architect: projection stays out of this ruling's scope and gets no row in the capability table. A follow-up ruling, written after this ruling's pull requests land, decides it (Ruling 8). Until then `solve` yields every stable model whatever the program projects, as the design says.

Card: "Should solver diagnostics carry a statement identity that KRML chooses?", 2026-12-04 11:38 AM America/Chicago
Asked: Should solver diagnostics carry a statement identity that KRML chooses? Options: "Yes, a caller key on every
diagnostic (recommended)" / "No, map back through source locations"
Picked: "Yes, a caller key on every diagnostic (recommended)"
Meaning: operationalization by Zetesis Architect: a caller supplies an opaque key per statement; it travels in the statement's provenance, and every refusal, diagnostic and attributable engine error returns it. Ruling 7 specifies it, and row C16 closes it.

Card: "Should the shared clingo/clingcon test include zetesis?", 2026-12-04 11:38 AM America/Chicago
Asked: Should the shared clingo/clingcon test include zetesis? Options: "Yes, as a 0.10.0 acceptance test
(recommended)" / "Yes, and 0003 isn't complete without it" / "No; the engine-free stub is enough"
Picked: "Yes, as a 0.10.0 acceptance test (recommended)"
Meaning: operationalization by Zetesis Architect: row C15 stays clingo, clingcon and the engine-free stub. The same program through zetesis is an acceptance test of zetesis 0.10.0 under zetesis ruling 0012, once zetesis adopts the new themelios with an adapter. Nothing in this ruling waits for it, and it does not touch zetesis 0.9.x.

## Context

**What `themelios-solve` is.** The solve tier is engine-free: the backend contract, the outcome vocabulary,
the agent and reasoning loop, the bridge, the `@`-function and propagator surfaces, and a conformance suite
(`conformance::run`, `crates/themelios-solve/src/conformance.rs:128`) that any backend can be run through. It is
10,260 lines of `src/` and 24 integration test files. It has no engine of its own; its tests run against
in-crate stubs.

**What is stubbed.** The adapter crates exist as reserved shells: `themelios-potassco` has 7 lines and
`themelios-potassco-sys` 6 lines of `src/`, and its build script does nothing yet. `cargo machete` reports
both of `themelios-potassco`'s dependencies as unused for that reason. Inside `themelios-solve`, the contract
names surfaces whose realization waits on a real engine:

- the optimum's construction is reserved (`crates/themelios-solve/src/outcome.rs:997-1001`), and two tests
  assert that no optimum or trajectory is reported while it is (`outcome.rs:2796`, `:2802`);
- blame over `solve_assuming` is not derived, so every inconsistency reports none (`outcome.rs:733-734`,
  `:1298`);
- the retained engine's external toggle and incremental grounding of an addition are reserved; the agent
  rebuilds instead (`crates/themelios-solve/src/agent.rs:484-487`);
- `TheoryAssignments` is an empty struct (`outcome.rs:1336`), so clingcon's integer assignments have nowhere to
  go;
- the conformance suite leaves a multi-shot backend's search over parts not yet grounded unsettled
  (`conformance.rs:441-456`);
- the reserved extension faults have no public constructor (`crates/themelios-solve/src/extend.rs:212`).

The ten capabilities a backend declares are `Optimization`, `NativeConsequences`, `Assumptions`,
`MultiShot`, `Externals`, `Cancellation`, `TimeBudget`, `Functions`, `Propagators` and `GroundProgram`
(`crates/themelios-solve/src/contract.rs:374-397`). No backend in the repository declares them for real.

**The design not yet on main.** The branch `origin/potassco-adapter` carries four documentation commits from
2026-10-10 (`941746e` to `699e5b3`, authored by Gregory): the threat model of record (`docs/threat-model.md`,
813 lines) and the full design of the Potassco adapter in `docs/design/solve.md` §11. It branched from
`a8bff63`, main has moved seven commits since, and `git merge-tree origin/main origin/potassco-adapter` merges
it without conflict. The specification requires the threat model to land before adapter-tier implementation
begins ([specification §12.4](../specification.md)); main's solve §11.3 says the same.

**FFI approach, from that design.** `themelios-potassco-sys` builds libclingo and libclingcon from their
unmodified upstream sources, each a submodule fixed at its release commit, linked statically, with
`links = "clingo"`. `themelios-potassco` is the safe adapter and the only crate besides `-sys` allowed unsafe
code (`unsafe_code = "allow"` in both manifests). Engine faults, panics in callbacks and the process-global
symbol interning of libclingo are contained in the trusted computing base the design names (solve §11.3;
threat model §5).

**Versions.** At `9f98a2b8` themelios pinned clingo 5.8.2 in the design, in `pixi.toml` (`clingo = "==5.8.2"`,
the differential authority) and in the `-sys` crate's comments, and the October branch pins clingcon 5.2.1.
zetesis ruling 0009 made clingo 5.8.3 its primary comparator. This ruling moves themelios to clingo **5.8.3**
and clingcon **5.2.2** (Decision). Upstream released clingo 5.8.3 on 2026-11-03 and clingcon 5.2.2 on 2026-11-05; conda-forge
ships clingo 5.8.0 to 5.8.3 and clingcon 5.2.0 to 5.2.2. `pixi.toml` has no clingcon package yet.

**Licensing.** clingo and clingcon are MIT (conda-forge metadata and upstream). Static linking of MIT code is
compatible with themelios's MIT licence; the adapter ships their licence texts with the crate.

**Downstream.** zetesis already reaches `themelios-solve` through its `zetesis-themelios` crate, at the pin
`4c163d0d`. KRML could add themelios as a second backend once this lands. That is context, recorded as
Gregory gave it in 0001, and not a ruling about KRML.

## Ruling

### 0. The October design of record governs

The design of record for this work is `docs/design/solve.md` together with the four commits of the
`potassco-adapter` branch (`941746e` to `699e5b3`): the adapter design of solve §11 and the threat model
(`docs/threat-model.md`). The only change made to it is the version pins of the Decision. Pull requests
implement it as written. A pull request that finds the design does not hold (a contract the engine cannot meet,
a type that cannot be built as specified, a test the design's law fails) stops at that point and brings Zetesis
Architect a specific question: what was found, where in the design, and the options. Zetesis Architect takes
it to Gregory through Chief. The pull request does not redesign, and it lands only what the answer allows.

### 1. Feature complete means this table is closed

Each row is a capability of the clingo or clingcon backend behind `themelios-solve`. It is closed when its
acceptance test is in the repository and green under `scripts/check.sh full` on macOS and Linux, and it implements the design of Ruling 0 with no
deviation that Gregory has not answered. The
differential tests run against the pinned clingo and clingcon packages from `pixi.toml` (the external
oracles, solve §11.2); "equal" means equal as sets after canonical rendering, never compared by message text.

| # | Capability | Closed by |
| --- | --- | --- |
| C1 | Threat model and adapter design on main | The `potassco-adapter` commits merged as written, plus one commit setting clingo 5.8.3 and clingcon 5.2.2; the link and anchor check passes. |
| C2 | `-sys` build | A clean build of `themelios-potassco-sys` on macOS arm64 and Linux x86_64 from the vendored submodules at the clingo 5.8.3 and clingcon 5.2.2 release tags, static; a test that the linked libraries report 5.8.3 and 5.2.2; the pull request reports clean build time and `target/` size, vendored sources included, on both hosts. osx-64 (which `pixi.toml` lists) is covered by building for `x86_64-apple-darwin` on the arm64 host and running the version test under Rosetta 2; where Rosetta is absent the pull request says osx-64 is build-only and names what it could not run. |
| C3 | Lowering and solving (`Backend` for clingo) | `conformance::run` over the clingo backend reports no failure; differential over the syntax and program corpora: the answer sets equal clingo's `--models=0`, and the shown output (`#show` atoms and terms) equals clingo's, compared on the displayed atoms and not only on the full answer sets. |
| C4 | `NativeConsequences` | Differential: brave and cautious consequences equal clingo's `--enum-mode=brave` and `--enum-mode=cautious`. |
| C5 | `Optimization` | The optimum and its trajectory reported; the two "reserved" tests (`outcome.rs:2796`, `:2802`) replaced; differential: optimal costs and optimal models equal clingo's `--opt-mode=optN`. |
| C6 | `Assumptions` and blame | Blame is derived (`outcome.rs:733`); a property test that every reported blame is a subset of the assumptions and is itself inconsistent, checked by re-solving under it. |
| C7 | `MultiShot` and `Externals` | The retained engine replaces the rebuild (`agent.rs:484-487`); `ground` takes part instances; a law test that every reasoning-loop step under the retained engine answers as a fresh rebuild does; the unsettled case of `conformance.rs:441-456` settled and tested. |
| C8 | `Cancellation` and `TimeBudget` | `interrupt` stops an in-flight solve and the outcome is inconclusive, not wrong; a budgeted solve on a hard instance returns within its budget plus a stated tolerance, on both hosts. |
| C9 | `Functions` and `Propagators` | The trampolines run `@`-functions and propagators; a panicking callback yields a `Fault` and the process continues; the difference-logic witness (solve §13.4, witness 14) passes. |
| C10 | `GroundProgram` | The exposed ground program equals clingo's ground output (`--text`) for the program corpus, canonically rendered. |
| C11 | Statistics | The `Statistics` trait (`outcome.rs:1345`) implemented with clingo's own statistics, provenance-marked; the keys a test reads equal those of clingo `--stats` output. |
| C12 | clingcon backend | `TheoryAssignments` carries integer assignments; `conformance::run` passes for the clingcon backend; differential: answer sets and assignments equal the clingcon binary's on a constraint corpus. |
| C13 | Fault containment | The hostile-input witness passes; on Linux the adapter tests run clean under AddressSanitizer and UndefinedBehaviorSanitizer and under Valgrind memcheck. |
| C14 | Facade | The `themelios` facade crate with the `potassco` feature; the examples of solve §14 compile and run. |
| C15 | Base-layer fit | One example written only against the facade's public API that runs the same program through clingo, clingcon and an engine-free stub as `dyn Backend`, with no downcast and no crate-private item. It stands in for KRML's second backend and the zetesis adapter. The zetesis case is not a row here: it is a zetesis 0.10.0 acceptance test under zetesis ruling 0012 (Decision, 11:38 AM). |
| C16 | Caller key | A statement built with a `CallerKey` returns it from every refusal, diagnostic and attributable engine error (Ruling 7). Law test with the stub backend: keys survive canonicalization and merge, and a refused statement's keys equal those it was built with. Engine test, under both the clingo and the clingcon backend: a keyed statement that makes the engine report an error the design maps to a statement (an undefined operation under clingo; a theory atom clingcon rejects at its rewrite) gives a `Fault` whose `keys()` equal the statement's key, and `keyed_diagnostics()` pairs the diagnostic with it. A fault with no attributable statement returns no key, and the test asserts that no key is invented. |
| C17 | Typed theory atoms | `&dom`, `&sum` with coefficients and comparison guards, `&distinct`, and `&minimize` and `&maximize` are built through the `themelios-program` API (`TheoryAtom::new` and the theory-term constructors) and solved by the clingcon backend with no text round-trip: a test whose lowering path calls neither the renderer nor the parser, and whose answer sets and assignments equal clingcon's on the equivalent text, which only the oracle reads. |
| C18 | Incumbent on stop | An optimization stopped by `interrupt` or by its time budget returns its best answer so far as an `Incumbent` with no `Optimum`, and the outcome says the optimum was not proved; a run that finishes returns the `Optimum`. Law test under the clingo backend (`#minimize`) and the clingcon backend (`&minimize`), including a stop before the first model, which returns no incumbent. |
| C19 | clingcon optimization | `optimization` is declared for the clingcon backend: `&minimize` and `&maximize` objectives are driven to a proven optimum, as solve §14 says they land with optimization. Differential: optimal costs and optimal assignments equal the clingcon binary's on an objective corpus. |
| C20 | Model-count cap | A `SolveRequest` field `models` caps enumeration: with a cap of n the run yields at most n models and concludes `Target`; with n above the model count it concludes exhausted. Tested under both backends and the stub, and the `budgets` declaration discloses a backend that cannot enforce it, as the time budget does. |

Out of scope, as solve §14 reserves them: projective enumeration (a follow-up ruling, Ruling 8), streaming
ground input, the fragment declaration and its router, located part refusals, an agent door from an
`Admitted`, request limits beyond time and the model-count cap of C20, `Send` live handles, a normalized
cross-backend statistics schema, and the in-house CP theory. They are named gaps, not part of "feature
complete". C20 grows the one request-side limit §14 says is grown when a consumer needs it, and C19 the
theory-objective optimum §14 says lands with optimization; neither redesigns anything.

### 2. Pull request order

Each pull request closes one or more rows and is small enough to review in one sitting:

1. Design: the `potassco-adapter` commits merged as written, plus one commit moving the design's pins to
   clingo 5.8.3 and clingcon 5.2.2 (C1). Documentation only.
2. Pins: `pixi.toml` moves to `clingo = "==5.8.3"` and gains `clingcon = "==5.2.2"`; the existing
   differentials (syntax, program, analysis) re-run against 5.8.3, and any divergence from 5.8.2 is recorded and
   brought as a question under Ruling 0, not silently re-baselined. If a syntax expectation must change, the
   pull request coordinates with 0001's, which edits `themelios-syntax`; whichever lands second rebases.
3. `-sys`: the clingo 5.8.3 and clingcon 5.2.2 submodules, build script, bindings, licence texts, static
   linking. The pull request measures and reports, on macOS and Linux: clean build time, incremental rebuild
   time, and `target/` size after `scripts/check.sh full`, vendored sources included, against main (C2).
4. Caller key: `CallerKey`, `Origin::Keyed`, `Provenance` and `WithProvenance` constructors in
   `themelios-program`; `Fault::keys` and `Fault::keyed_diagnostics` in `themelios-solve`; program.md §6.2 and
   solve §5.4 amended to match; the stub-backend law test of C16 (Ruling 7). This is the step that touches
   provenance and diagnostics, and it lands before the adapter so the adapter is written against it.
5. Adapter core: lowering, solving, determination, consequences, statistics and fault containment, with the
   location map returning each statement's keys, and the clingo half of C16's engine test (C3, C4, C11, C13,
   C16).
6. Optimization (C5).
7. Assumptions and blame (C6).
8. Retained engine, externals and part instances (C7).
9. Cancellation, budgets and the model-count cap (C8, C20).
10. `@`-functions and propagators (C9).
11. Ground program (C10).
12. clingcon, with typed theory atoms, its optimization and the incumbent-on-stop law, and the clingcon half of
    C16's engine test (C12, C16, C17, C18, C19).
13. Facade, examples and the base-layer example (C14, C15).

Pull requests 6 to 12 depend on 5, and 5 on 4; 6 to 12 may be reordered among themselves, except that C18
needs 6 and 9 before 12. 4, 6, 7 and 8 change `themelios-solve`'s outcome, fault and agent code and land one at
a time. Every pull request states which section of
the design of record it implements, and any question it raised under Ruling 0 with its answer.

### 3. Same push as 0001, independent pull requests

0001's implementation is one pull request touching `themelios-base` (diagnostics and views),
`themelios-syntax`, `docs/specification.md` §2, and `docs/design/base.md` and `syntax.md`. This ruling touches
`themelios-solve`, `themelios-potassco`, `themelios-potassco-sys`, `docs/design/solve.md`,
`docs/threat-model.md`, `pixi.toml` and `scripts/check.sh`, and, in step 4 only,
`crates/themelios-program/src/provenance.rs` and `docs/design/program.md` §6. The sets are disjoint except
`docs/specification.md`, where this ruling's design pull request changes only §12 status text; whichever lands
second rebases. Neither waits for the other. The adapter does not match exhaustively on `Severity`, so 0001's
new `Hint` variant cannot break it in either order.

### 4. The cleanup pass is scoped around this ruling

0003 does not wait for the themelios cleanup pass (ruling 0002). Until this ruling's last pull request merges,
0002 does not edit the paths listed in Ruling 3 for this ruling, which in step 4 include
`crates/themelios-program/src/provenance.rs` and `docs/design/program.md` §6, though 0002 is otherwise open on
`themelios-program`. Once step 4 merges, those two paths return to 0002. The duplicate tests in `crates/themelios-solve/src/agent.rs:2016-2134` and the
two "unused" dependencies `cargo machete` reports in `themelios-potassco` are this ruling's to resolve, not
0002's.

### 5. Gates

`scripts/check.sh differential` gains the adapter differentials, and `scripts/check.sh full` on macOS and
Linux decides landing (the local floor); hosted CI corroborates. The coverage floor of 90 applies to
`themelios-potassco`. Every unsafe block in the adapter carries a `SAFETY` argument, unsafe stays in `-sys`
and in the adapter's FFI module, and the count of unsafe blocks is reported in each pull request.

### 6. zetesis

Nothing here moves zetesis 0.9.0. Its pin `4c163d0d` stays; a later pin bump that uses the adapter is a
separate zetesis pull request.

### 7. A caller key names a statement

**The rule.** A caller may attach one opaque key to any statement it builds. The key rides in the statement's
provenance, which is where a statement's origin lives ([program §6.1](../design/program.md#61-in-node-not-a-side-table)):
no side table, no identifier themelios assigns and the caller must map back. Every refusal, diagnostic and
engine error that names a statement returns the statement's keys, read from that one place.

**The type.** The key is an `Origin` variant, because a key is a fact about where a statement came from, as a
parsed span is. The provenance already holds a set of origin facts, merged by union, so a statement can carry a
key and a span together, and two statements that canonicalize into one carry both keys (program §6.3).

```rust
// themelios-program, provenance.rs (program §6.2).
/// A key a caller chooses for a statement. Opaque: themelios compares and orders it, never reads it.
/// `Copy` and word-sized, so a keyed provenance still holds its lone origin inline (§6.3).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct CallerKey(u64);
impl CallerKey {
    pub const fn new(key: u64) -> CallerKey;
    pub const fn get(self) -> u64;
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Origin {
    Parsed(Location),
    Constructed,
    Transformed(TransformTag),
    Keyed(CallerKey),            // new, last, so the derived order of the others is unchanged
}

impl Provenance {
    pub fn keyed(key: CallerKey) -> Provenance;                         // Origin::Keyed alone
    pub fn keys(&self) -> impl Iterator<Item = CallerKey> + '_;         // in key order
}
impl<T> WithProvenance<T> {
    pub fn keyed(value: T, key: CallerKey) -> WithProvenance<T>;        // Constructed and Keyed
}

// themelios-solve, the Fault of solve §5.4.
impl Fault {
    pub fn keys(&self) -> Vec<CallerKey>;
        // the keys of the refused statement's provenance, in key order; empty for a fault that refused no
        // statement (a part, a request, a resource, an engine or adapter fault with no mapped statement).
        // Read from `refused()`, so it cannot disagree with it. O(statement)
    pub fn keyed_diagnostics(&self) -> Vec<(Diagnostic, Vec<CallerKey>)>;
        // `diagnostics()` paired with the keys of the statement each came from; the base `Diagnostic` is
        // unchanged, so no `themelios-base` type moves
}
```

**Why a variant of `Origin`, and not the other homes.**

- *An annotation.* `Annotations` is for tool and modeler notes (docs, labels, references); a key is not a note.
  Its kinds are non-exhaustive, so a kind is additive, whereas a variant of `Origin` is not. The cost accepted
  here is that adding `Origin::Keyed` breaks an exhaustive `match` on `Origin`. zetesis names `Origin` variants
  in tests (`crates/zetesis-themelios/tests/integration/formula_analysis.rs:76` and `crates/zetesis/tests/fixtures/consumer/tests/integration/macros.rs:75`), at its pin
  `4c163d0d`, which does not move; its next pin bump adds an arm. themelios is pre-1.0 and pinned by revision.
- *A field of `Fault` or `Diagnostic`.* That puts the identity beside the statement, which the program tier
  keeps in the statement. A second home would let the two disagree, and a `themelios-base` change would
  collide with 0001.
- *A `StatementId`.* The agent issues those and the caller does not choose them.
- *A wider key.* A byte string or `Box<[u8]>` would allocate in every provenance and give up the inline lone
  origin. `u64` carries a node index or a hash, which a compiler has. Widening later is a breaking change,
  accepted before 1.0.

**Where it applies.** Statements built through Door B. Door A statements carry `Origin::Parsed` locations, and
a caller who parsed owns its sources. A refused part names no statement, as the design says (solve §5.4,
program §6.3), so it returns no key. A fault with no attributable statement returns none, and the adapter does
not invent one. The key never enters a message: `Display` is unchanged, and the key is data, not text, so it
adds no injection surface to the threat model's text boundary.

**Consistent with the design of record.** `Fault::program` already keeps the refused statement whole, with its
provenance, so no span is made up and no statement goes unnamed; `refused()` already returns it. The adapter
already keeps a map from the locations it gives the AST to the statements it lowered (solve §11.1), which is the
route from an engine message back to the statement and so to its keys. The ruling adds an origin fact and two
reading methods and changes none of those. If a pull request finds the map cannot carry a statement's keys,
Ruling 0 applies.

### 8. Projection is a follow-up ruling

Projective enumeration stays reserved (solve §14). A ruling to be written after this ruling's pull requests
land, working title "Projected enumeration", decides it: what `#project` and a request-side projection mean for
`solve`, the consequence readings and the conformance suite. Its number is assigned when it is written and the
README index gets its row then. This ruling adds no row for it and no code for it.

## Consequences

- themelios becomes a base layer with a real engine behind its contract: KRML and zetesis can build on the
  facade without patching themelios.
- The build gains a C++ toolchain requirement and the cost of building clingo 5.8.3 and clingcon 5.2.2 from
  source. Under Gregory's disk-hygiene bar the `-sys` pull request reports clean build time and `target/` size
  on both hosts, and later pull requests report any growth against it.
- Divergences between the design and the engines come back as questions, not redesigns, which can pause a
  pull request until Gregory answers.
- The trusted computing base grows by the adapter's FFI module, bounded by the threat model.
- `themelios-program` gains one origin variant, which breaks exhaustive matches on `Origin`; zetesis absorbs it
  at its next pin bump.
- The table grows from 15 to 20 rows and the plan from 12 to 13 pull requests. C16 is new. C17 to C20 test
  capabilities the October design already specifies or reserves for this tier, and C2 and C3 are extended.
- `themelios-solve` code that 0002 would otherwise simplify waits until this ruling's last pull request.

## Compatibility

Not breaking for zetesis 0.9.0: the pin `4c163d0d07cf67180354d9b605e19df2d355529e` does not move, so the new
`Origin` variant never reaches it. Inside themelios, filling `TheoryAssignments` and the reserved optimum and blame changes public types of
`themelios-solve`; themelios is pre-1.0 and pinned by revision, and each pull request lists its API changes.

## Implementation notes

Owners: Forge implements through cloud agents, Crucible reviews, Chief merges, Zetesis Architect takes design
questions (Ruling 0) to Gregory through Chief, and Gregory answers them. The next action is Forge's design pull
request (Ruling 2, step 1), which can open now.

1. Rebase the four `potassco-adapter` commits onto main as they are, then a fifth commit that moves the pins
   to clingo 5.8.3 and clingcon 5.2.2. Keep Gregory's authorship on his commits.
2. The `-sys` crate builds with `cc` or `cmake` from the submodules; record the toolchain needed on each host
   in CONTRIBUTING. Update the crate's comments, which name 5.8.2 today.
3. The differential corpora are the existing syntax and program corpora plus a new constraint corpus for
   clingcon, each case small enough to run in the local gate.
4. Each pull request lists the rows it closes and the checks it ran.

## Open items

1. **Projected enumeration.** A follow-up ruling, to be written after this ruling's pull requests land
   (Ruling 8; Decision, 11:38 AM). Its number is assigned when it is written, and the README index gets
   its row then.
2. **Questions a pull request raises under Ruling 0**, when it finds the October design does not hold.
   Each goes to Gregory through Chief and is recorded here when it is raised.
