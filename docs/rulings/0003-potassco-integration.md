# 0003 Complete the clingo and clingcon backends behind `themelios-solve`

**Status:** Accepted. Gregory decided the goal (11:15 AM), the pins (clingo 5.8.3 and clingcon 5.2.2) and the
build (vendored source, static) on 2026-12-04, and that the October design of record governs (11:32 AM).
Forge implements it in the pull request order of Ruling 2.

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
Asked: Which clingo and clingcon should themelios pin?
Picked: "clingo 5.8.3 and clingcon 5.2.2 (recommended)"
Meaning: operationalization by Zetesis Architect: themelios pins clingo 5.8.3 and clingcon 5.2.2 everywhere: the vendored sources of the `-sys` crate, the design of record, and `pixi.toml`, which supplies the differential oracles. zetesis 0009 has the same primary clingo, so the two projects compare against one clingo. The existing differentials are re-run against 5.8.3 in their own pull request (Ruling 2, step 2).
Card: "Where should the themelios adapter build clingo from?", 2026-12-04 11:31 AM America/Chicago
Asked: Where should the themelios adapter build clingo from?
Picked: "Vendored source, static, as designed (recommended)"
Meaning: operationalization by Zetesis Architect: `themelios-potassco-sys` builds libclingo and libclingcon from their unmodified upstream sources, as submodules at the release commits of 5.8.3 and 5.2.2, linked statically, on macOS and Linux, as the October design says. No system or pixi library is linked. Under Gregory's disk-hygiene bar, the `-sys` pull request measures and reports the cost (Ruling 2, step 3).

Card: none (typed)
Asked: none (typed)
Picked, 11:32 AM America/Chicago: "the themelios clingo and clingcon integratoin should be straightforward since I believe it was cleanly designed"
Meaning: operationalization by Zetesis Architect: the October design of record governs the implementation (Ruling 0). Pull requests implement it as written. Where one finds the design does not hold, it stops and brings a specific question to Zetesis Architect, which goes to Gregory through Chief; it does not redesign.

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
| C2 | `-sys` build | A clean build of `themelios-potassco-sys` on macOS arm64 and Linux x86_64 from the vendored submodules at the clingo 5.8.3 and clingcon 5.2.2 release tags, static; a test that the linked libraries report 5.8.3 and 5.2.2; the pull request reports clean build time and `target/` size, vendored sources included, on both hosts. |
| C3 | Lowering and solving (`Backend` for clingo) | `conformance::run` over the clingo backend reports no failure; differential over the syntax and program corpora: the answer sets equal clingo's `--models=0`. |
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
| C15 | Base-layer fit | One example written only against the facade's public API that runs the same program through clingo, clingcon and an engine-free stub as `dyn Backend`, with no downcast and no crate-private item. It stands in for KRML's second backend and the zetesis adapter. |

Out of scope, as solve §14 reserves them: projective enumeration, streaming ground input, the fragment
declaration and its router, located part refusals, an agent door from an `Admitted`, request limits beyond
time, `Send` live handles, a normalized cross-backend statistics schema, and the in-house CP theory. They are
named gaps, not part of "feature complete".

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
4. Adapter core: lowering, solving, determination, consequences, statistics and fault containment (C3, C4,
   C11, C13).
5. Optimization (C5).
6. Assumptions and blame (C6).
7. Retained engine, externals and part instances (C7).
8. Cancellation and budgets (C8).
9. `@`-functions and propagators (C9).
10. Ground program (C10).
11. clingcon (C12).
12. Facade, examples and the base-layer example (C14, C15).

Pull requests 5 to 11 depend on 4 and may be reordered among themselves. 5, 6 and 7 change
`themelios-solve`'s outcome and agent code and land one at a time. Every pull request states which section of
the design of record it implements, and any question it raised under Ruling 0 with its answer.

### 3. Same push as 0001, independent pull requests

0001's implementation is one pull request touching `themelios-base` (diagnostics and views),
`themelios-syntax`, `docs/specification.md` §2, and `docs/design/base.md` and `syntax.md`. This ruling touches
`themelios-solve`, `themelios-potassco`, `themelios-potassco-sys`, `docs/design/solve.md`,
`docs/threat-model.md`, `pixi.toml` and `scripts/check.sh`. The sets are disjoint except
`docs/specification.md`, where this ruling's design pull request changes only §12 status text; whichever lands
second rebases. Neither waits for the other. The adapter does not match exhaustively on `Severity`, so 0001's
new `Hint` variant cannot break it in either order.

### 4. The cleanup pass is scoped around this ruling

0003 does not wait for the themelios cleanup pass (ruling 0002). Until this ruling's last pull request merges, 0002 does not edit the paths listed
in Ruling 3 for this ruling. The duplicate tests in `crates/themelios-solve/src/agent.rs:2016-2134` and the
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

## Consequences

- themelios becomes a base layer with a real engine behind its contract: KRML and zetesis can build on the
  facade without patching themelios.
- The build gains a C++ toolchain requirement and the cost of building clingo 5.8.3 and clingcon 5.2.2 from
  source. Under Gregory's disk-hygiene bar the `-sys` pull request reports clean build time and `target/` size
  on both hosts, and later pull requests report any growth against it.
- Divergences between the design and the engines come back as questions, not redesigns, which can pause a
  pull request until Gregory answers.
- The trusted computing base grows by the adapter's FFI module, bounded by the threat model.
- `themelios-solve` code that 0002 would otherwise simplify waits until this ruling's last pull request.

## Compatibility

Not breaking for zetesis 0.9.0: the pin `4c163d0d07cf67180354d9b605e19df2d355529e` does not move. Inside
themelios, filling `TheoryAssignments` and the reserved optimum and blame changes public types of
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

None. The pins and the build source were decided on 2026-12-04 (Decision).
