# Related projects

Other comment/test hooks worth tracking. Review each by hand and port only convention-following,
non-superseded ideas.

| Project | Relationship | Notes |
|---|---|---|
| [`code-yeongyu/go-claude-code-comment-checker`](https://github.com/code-yeongyu/go-claude-code-comment-checker) | Upstream of `BaconDroid/comment-checker` | The original Go hook, rewritten in Rust; upstream still ships its `go/` tree, `clap`/`criterion`/`tempfile`, and bindings - those were dropped only by the `BaconDroid/comment-checker` fork. |
| [`BaconDroid/comment-checker`](https://github.com/BaconDroid/comment-checker) | Sibling of this repo | Shares `src/engine.rs`, the CLI, npm/CI/release and the `parity/` harness byte-for-byte (modulo names). |
| [`systemfsoftware/comment-checker`](https://github.com/systemfsoftware/comment-checker) | Independent Rust implementation (Apache-2.0) | A more elaborate, mutation-tested classifier (workspace, 37 languages, F1 corpus, setup skill). Ideas to mine below; **no code copied** (different architecture and license). |

## Ideas from `systemfsoftware/comment-checker` (evaluated)

| # | Idea (where) | Why it helps us | Status |
|---|---|---|---|
| 1 | **F1 evaluation corpus + per-kind floors** (`eval/corpus.json`, `tests/integration.rs`) | We ship 32 rules with a coverage/unit suite; a per-kind gate stops one weak rule hiding inside an aggregate. | Shipped - `eval/corpus.json` holds (fixture, expected rule) pairs with a per-rule floor test in `tests/integration.rs`. |
| 2 | **Mutation testing of the classifier** (`mutants.toml`, `mutation` workflow; `cargo mutants`) | Proves the rules are actually exercised (a surviving mutant = a missing test). | Shipped - `.cargo/mutants.toml` scopes `src/rules.rs` and `src/filters.rs`; the advisory weekly `cargo mutants` job is in `.github/workflows/mutation.yml`. |
| 3 | **Fragment unreliability** (`classify.rs`, `CONCEPTS.md`, plan U0) | On `Edit`/`MultiEdit` the input is a fragment: adjacent context is truncated, so context-aware verdicts must fail open there. Our diff rules (`test-removed`, `assertion-removed`) read old/new fragments and could misread a test that moved out of the edited fragment. | Shipped - context-dependent rules do not convict when the fragment boundary could hide the counterpart: whole-test rules require a complete test node, and `test-removed` / `assertion-removed` require both fragments to parse cleanly. |
| 4 | **Justification laundering** (plan `fix-justification-laundering`) | "A marker keyword must not acquit a proven violation." We added `allow-added`, but a linter directive at the start of a line can still drop a finding on a code line (`DirectiveFilter` strips the prefix and matches). | Shipped - a directive (and BDD keyword) only acquits a comment finding, never a provable weakening on a code line: `DirectiveFilter` and `BddFilter` gate on `is_comment_finding` in `src/filters.rs`. |
| 5 | **`CONCEPTS.md` vocabulary** — esp. **"Silent pass"** ("a hook must never claim a check it did not run") vs **fail-open** | Names the failure mode we guard against in `api.rs` (explicit `Skipping:` reasons, never a blanket success). | Shipped - both repos carry `CONCEPTS.md`, linked from both READMEs; degraded paths are covered per path by tests asserting their explicit `Skipping:` reason. |
| 6 | **Cited evidence on verdicts** (`RestateEvidence`) | Publishing the tokens a verdict rests on makes it checkable; ours carries only a `message`. | Not implemented - findings still carry only a `message`; no roadmap entry. |
| 7 | **License-header / generated-file justification** (`JUSTIFIED`: `LicenseHeader`, `GeneratedFile`) | Our `comment-checker` filters (BDD/directive/shebang) would flag a `SPDX-License-Identifier` header or a generated file's banner. | Shipped for `comment-checker` - a license-header and generated-file allow-list (`LICENSE_MARKERS`/`GENERATED_MARKERS` in its `src/filters.rs`, documented in its README). |
| 8 | **Setup/diagnostic skill + `doctor`** (`doctor.ts`; `command -v` + exit-code contract probes) | A binary that cannot resolve checks nothing; a doctor proves the wiring and the 0/2 contract end-to-end. | Shipped - `scripts/doctor.sh` covers the resolve and exit-code probe; the npm wrapper (`npm/test-checker/`) and setup skill (`skills/setup-test-checker-hook/SKILL.md`) are in the repo. |
| 9 | **Ordered declarative rule tables** (`Rule { reason, matches }`, `JUSTIFIED`/`UNNECESSARY`) | Validates our `MARKER_RULES` table direction; a full ordered table with predicates is the natural next step for `src/rules.rs`. | Direction confirmed; no entry on the roadmap until a concrete rule needs it. |

Not adopted: their workspace layout, pnpm/Effect launcher, Nix flake, changesets, and
turborepo/mutation CI — heavier tooling than these single-package repos need; take the ideas, not the
machinery.
