# 0002 Measure, simplify and optimize themelios

**Status:** Accepted, from Gregory's typed direction of 11:00 and 11:01 AM on 2026-12-04. One question stays
open: whether the cleanup may change public APIs (Open item 1). It is decided with the survey pull request, and
no API-changing pull request lands before it is answered.

**Date:** 2026-12-04

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 11:00 AM America/Chicago: "when it comes to our zetesis work, as we move towards version 0.10.0, we should also do a systematic cleanup, dedup effort etc. and use ub-mode crap tools etc. to kind of "Marie Kondo" and streamline the codebase to make it an exemplary and lean system. This can also in principle apply to the themelios work and I would like to complete the themelios-solve clingo and clingcon integration."
Meaning: operationalization by Zetesis Architect: themelios gets the same measured cleanup pass as zetesis 0.10.0 (zetesis ruling 0012). The clingo and clingcon integration is a separate ruling, [0003](0003-potassco-integration.md), and is not part of this pass.

Card: none (typed)
Asked: none (typed)
Picked, 11:01 AM America/Chicago: "zetesis has in particular gone through a signifcant amount of code churn and work, and while themelios has been stagnant, i suspect there's a lot of room for not only simplification but optimization as well"
Meaning: operationalization by Zetesis Architect: the pass has two goals, simplification and optimization. Both are measured before they are claimed.

Card: none (typed)
Asked: none (typed)
Picked, 11:02 AM America/Chicago: "the agents given that they run on linux can have access to not only samply but also valgrind and all manner of other tools to aid in this"
Meaning: operationalization by Zetesis Architect: Linux-only profilers and checkers are admitted as investigation tools and, where deterministic, as gates; macOS stays a first-class gate host (Ruling 5).

## Context

**What is there.** At `9f98a2b8` themelios has nine crates and 100,750 lines of Rust, of which 56,802 are in
`src/` (line counts include comments and documentation). Source lines per crate:

| Crate | `src/` lines | All `.rs` lines |
| --- | ---: | ---: |
| `themelios-program` | 16,868 | 32,304 |
| `themelios-syntax` | 15,800 | 21,293 |
| `themelios-solve` | 10,260 | 19,225 |
| `themelios-macros` | 5,483 | 7,275 |
| `themelios-base` | 3,090 | 4,528 |
| `themelios-analysis` | 3,086 | 12,176 |
| `themelios-query` | 2,202 | 3,930 |
| `themelios-potassco` | 7 | 7 |
| `themelios-potassco-sys` | 6 | 12 |

There are 1,118 lines that open with a `pub` item (`fn`, `struct`, `enum`, `trait`, `type`, `const`, `mod`,
`use`) across the crates' `src/`. That count is a proxy for public API surface, not a measure of it; Ruling 3
replaces it with a real one. The lock file resolves 139 packages.

**Complexity.** `crapper --no-coverage` (the ub-mode CRAP tool, run with cyclomatic complexity only because no
coverage profile was on the box) reports 2,403 functions: 122 with complexity at least 10, 17 at least 20, and
2 at least 30. The highest:

| Function | Complexity | Site |
| --- | ---: | --- |
| `describe` | 70 | `crates/themelios-syntax/src/attach.rs:607` |
| `punctuation_normal` | 36 | `crates/themelios-syntax/src/lexer.rs:367` |
| `Parser::element` | 28 | `crates/themelios-syntax/src/parse/statements.rs:453` |
| `render_statement` | 26 | `crates/themelios-program/src/render.rs:206` |
| `Display for Diagnostic` (`fmt`) | 25 | `crates/themelios-base/src/diagnostic.rs:50` |
| `render_block` | 24 | `crates/themelios-base/src/view.rs:115` |

`themelios-program` holds the most functions at complexity 10 or more (52). A `match` over a closed syntax
enum scores high and may be the clearest form; complexity alone condemns nothing, which is why the score
needs the coverage half.

**Duplication.** `dryer crates` reports 3,918 similar pairs, 3,216 of them with similarity at least 0.95. Most
are short (under ten lines) and many are tests or benches. Twenty-two pairs are at least ten lines and at
least 0.95 similar. The ones that are mechanisms, not test fixtures:

- The iterative fold with an explicit work list exists three times: `TheoryTerm::try_fold`
  (`crates/themelios-program/src/program/directive.rs:160-187`) and `Term::try_fold`
  (`crates/themelios-program/src/term.rs:407-437`), 28 identical lines; and the shallow-drop guard in
  `Drop for Symbol` (`crates/themelios-program/src/symbol.rs:599-615`) and `Drop for Term`
  (`crates/themelios-program/src/term.rs:954-969`), with a third at `directive.rs:377-389`. The three algebras
  were made alike on purpose (commit `832388f`, "Order the clone and drop items alike in the three algebras");
  whether one generic work-list routine should replace them is a design question, not a given.
- Aggregate and rule element handling repeat in
  `crates/themelios-program/src/program/aggregate.rs:73-107` against `:141-175`, and `aggregate.rs:207-235`
  against `crates/themelios-program/src/program/rule.rs:360-388`.
- `crates/themelios-program/src/render.rs:487-504` and `:506-523` are one rendering routine twice.
- Test fixtures: `crates/themelios-solve/src/agent.rs:2016-2134` repeats three near-identical tests;
  `crates/themelios-program/benches/raising.rs` repeats one bench body four times.

**Dependencies.** `cargo machete` 0.9.1 reports two unused dependencies, both in
`crates/themelios-potassco/Cargo.toml`: `themelios-potassco-sys` and `themelios-solve`. They are unused
because the adapter is an empty reserved crate. Ruling 0003 fills it, so they are not dead code to remove.

**Performance.** Each tier carries criterion benches (eight files under `crates/*/benches/`) and
machine-independent shape checks (`tests/scaling_shape.rs`, specification §10.2). There is no recorded
absolute baseline: the benches are run by hand and their numbers are not kept. An optimization therefore has
nothing to be measured against until a baseline is recorded.

**Parallel work.** Ruling [0001](0001-v1-suggestions-and-hint.md) is about to change `themelios-base`
(diagnostics and the views) and `themelios-syntax` (the parser's `Hint`, suggestions). Ruling
[0003](0003-potassco-integration.md) will fill `themelios-potassco`, `themelios-potassco-sys` and parts of
`themelios-solve`. Several of the hot spots above sit in exactly those files.

**zetesis.** zetesis 0.9.0 depends on seven themelios crates pinned at
`4c163d0d07cf67180354d9b605e19df2d355529e` (zetesis `Cargo.toml:56-62`). Nothing merged here changes what
that revision builds.

## Ruling

### 1. Measure first, then subtract, then optimize

The pass runs in three phases, each a series of small pull requests: a dead-code and duplication sweep; then
the complexity hot spots by CRAP score with coverage; then optimization against a recorded baseline. A phase
does not start until the previous phase's pull requests have landed or been closed, so each phase measures the
code the previous one left. Within a phase, removing comes before adding (subtract before you add).

### 2. Scope around 0001 and 0003

0003 runs at equal priority with 0001 and does not wait for this pass. This pass yields to both:

- Until 0001's implementation pull request merges, this pass does not edit `crates/themelios-base/src/diagnostic.rs`,
  `crates/themelios-base/src/view.rs`, `crates/themelios-syntax/src/diagnostic.rs`,
  `crates/themelios-syntax/src/attach.rs` or `crates/themelios-syntax/src/parse/`, nor `docs/specification.md`,
  `docs/design/base.md` or `docs/design/syntax.md`.
- Until 0003's last pull request merges, this pass does not edit `crates/themelios-solve/`,
  `crates/themelios-potassco/`, `crates/themelios-potassco-sys/`, `docs/design/solve.md`, `pixi.toml` or
  `scripts/check.sh`.
- Until 0003's step 4 (the caller key) merges, this pass also does not edit
  `crates/themelios-program/src/provenance.rs` or `docs/design/program.md` §6, though `themelios-program` is
  otherwise open. Those two paths join the pass at the next phase boundary after step 4.
- Everything else is open from the start: `themelios-program` (but for the two paths above), `themelios-analysis`, `themelios-query`,
  `themelios-macros`, the rest of `themelios-base` and `themelios-syntax`, and the benches of all crates
  outside the excluded paths.

A file freed when 0001 or 0003 merges joins the pass at the next phase boundary, not mid-phase.

### 3. What the survey must produce before phase one

The first pull request is measurement only and changes no code:

- CRAP scores with coverage, from `crapper` over the `cargo llvm-cov` LCOV of `scripts/check.sh coverage`,
  so a complex but fully covered function is told apart from a complex untested one.
- The public API surface per crate, listed with `cargo public-api` (or rustdoc JSON where that tool does not
  build), replacing the `pub`-line proxy above.
- The duplication report filtered to pairs of ten lines or more, classified as mechanism, fixture or
  intentional parallel.
- A performance baseline: every criterion bench run on the macOS and the Linux machine, the numbers, machine,
  toolchain and commit recorded under `docs/` as an observation.
- The build footprint: `target/` size after `scripts/check.sh full`, per host.

### 4. Nothing gets slower, and every speedup is a number

A pull request in phase two or three reports the affected benches before and after, on the same machine and
toolchain, with the run count and spread. A change slower beyond the benches' measured noise is not merged. A
claimed speedup states what was measured, by which tool, on which host, the before and after, and why the
change explains the difference (benchmark-checklist and explain-the-number discipline). The shape checks
(specification §10.2) stay green in every pull request.

### 5. Tools and hosts

The tool table in zetesis ruling 0012 applies here unchanged, with one difference: themelios has no GPU code.
In short: Valgrind (callgrind, cachegrind, massif, DHAT, memcheck), `perf`, heaptrack and sanitizers are
Linux tools; samply runs on both; Instruments on macOS. Deterministic instruction-count benches may gate on
Linux. Every wall-clock gate and the coverage floor (90, `scripts/check.sh coverage`) must be green on macOS
too. The local `scripts/check.sh full` on macOS and Linux decides landing; hosted CI corroborates.

### 6. Breaking changes and the zetesis pin

Whether a simplification may change a public API is Open item 1, decided with the survey pull request. Until
it is answered, no pull request that changes a public API lands; internal changes proceed. Once it is
answered, every API change follows the answer and is listed in its pull request. The pass never moves zetesis: a pin bump is a separate zetesis pull request,
which takes any breakage deliberately, and zetesis 0.9.0 keeps `4c163d0d`.

### 7. Build size

Build size is kept under control. This is an operationalization by Zetesis Architect of the rule Gregory set
for zetesis, on the card "What build-size limit should the zetesis cleanup hold?" (zetesis ruling 0012, 11:32 AM
America/Chicago): each pull request reports the `target/` size after `scripts/check.sh full` next to the
baseline from Ruling 3, and growth beyond 10 percent needs a reason in the pull request. The pass may change
profiles (for example `debug = "line-tables-only"` for `dev`, as zetesis does), but only with the before and
after sizes and with backtraces still carrying source lines.

## Consequences

- themelios gains a recorded performance baseline, which it lacks today, and every later optimization claim has
  something to be checked against.
- The pass starts on `themelios-program`, `themelios-analysis`, `themelios-query` and `themelios-macros`,
  where most of the long duplicates are. Hot spots in `themelios-syntax` and `themelios-base`
  (`attach.rs:607`, `view.rs:115`, `diagnostic.rs:50`) wait for 0001.
- Some hot spots will stay. A long `match` over a closed enum that is fully covered is accepted and recorded as
  reviewed, so the next survey does not raise it again.
- Forge's agents spend time measuring before they change anything. That is the cost of not guessing.

## Compatibility

Not breaking for zetesis 0.9.0: the pin `4c163d0d07cf67180354d9b605e19df2d355529e` does not move, and nothing
merged on themelios main changes what that revision builds. Public API changes inside themelios wait for Open item 1
(Ruling 6); any that land are listed in their pull request, and the next zetesis pin bump absorbs them.

## Implementation notes

Owners: Forge implements through cloud agents, Crucible reviews, Chief merges, and Gregory decides the open
items. The next action is Forge's survey pull request (step 1).

1. **Survey (no code change).** The measurements of Ruling 3, committed as an observation under `docs/`.
   Acceptance: Crucible can reproduce each number from the commands recorded with it. Zetesis Architect brings
   Open item 1 to Gregory through Chief with the survey's API listing.
2. **Phase one: dead code and duplication**, outside the excluded paths of Ruling 2. One mechanism per pull
   request: the `render.rs:487-523` pair, the aggregate and rule element pairs, the bench and test fixtures.
   The three-algebra fold and drop are argued in their own pull request against `program.md`, which chose
   the parallel form. Acceptance: `scripts/check.sh full` green on macOS and Linux, the differentials
   unchanged, coverage not lower.
3. **Phase two: CRAP hot spots** by score with coverage, highest first, each pull request a single function
   or a single file. A refactor that leaves the score no lower is not merged.
4. **Phase three: optimization** against the baseline, one claimed speedup per pull request, under Ruling 4.
5. **Freed files.** When 0001 merges, the syntax and base hot spots join at the next phase boundary; when
   0003's last pull request merges, so does `themelios-solve`.
6. **Nothing for zetesis in this pass.**

## Open items

1. **Card: "Should themelios cleanup change public APIs before v1?"** Asked with the survey pull request,
   which lists the public API per crate. Options: "Yes, listed in each PR
   (recommended)" / "Only internal changes" / "Hold API changes for one batch". Recommendation: yes, listed in
   each pull request. themelios is pre-1.0 and pinned by revision, and holding a simpler API back would keep
   the debt this pass exists to remove.
