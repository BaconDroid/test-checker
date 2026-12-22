# Concepts

The vocabulary shared by `comment-checker` and `test-checker`. The two hooks differ in domain (bad
comments vs bad tests) but agree on the meaning of "finding", "reason", "unreliable", "floor", and
on the difference between a deliberate spare and a hook that never ran.

## Lean (the product goal)

The tools exist to keep AI-written repositories small. An agent can derive *what* the code
does by reading and running it; it cannot derive *why*, and it starts every session without
memory. So the target is "lean", not "empty".

- **Narration** (comment): restates or describes the code, or tracks the agent's own work.
  Flagged.
- **Intent** (comment): a constraint, workaround, license, public API doc or non-obvious
  reason the code cannot show. Spared.
- **Scaffolding** (test): left over from the agent's own debugging or exploration (probes,
  duplicates, tautologies, hollow tests, source greps, mocks of the unit under test).
  Superfluous.
- **Guard** (test): pins behavior that must not regress (a fixed bug, a boundary, a
  contract). Kept, with its intent readable from its name.
- **Integrity**: a test must never be weakened, skipped, focused or deleted to get green.
  This holds even when the suite is lean.
- **Escape hatch**: `test-checker: allow <rule> -- <reason>` suppresses that rule's finding on the
  marker's line or the line above (known rule, reason >= 12 characters). An invalid marker suppresses
  nothing and is reported (`allow-invalid`). File-wide suppression lives in a committed
  `.test-checker.json` (`glob`, `rules`, required `reason`), never in the source comment; editing that
  config is a high `config-edited` finding. A marker added in the same change that triggers the
  finding is itself reported (`allow-added`).

## Speed bump, not a security boundary

The hook runs after the write, reports what it saw, and asks the agent to stop. It is a **speed
bump**, not a boundary: the agent has a shell and can edit the file again, disable or remove the
hook, or write a suppression entry, so a determined agent can always get past it. That is accepted.
The product promise is visibility and a human in the loop, not enforcement.

An intended removal is approved by a **human** through a committed `.test-checker.json` `remove`
entry with a reason of at least 12 characters. The agent's job on a removal finding is to stop and
ask for that entry; adding it itself is exactly the behaviour the findings exist to expose, and
editing the config is itself a high `config-edited` finding.

## Verdict and kind

A **finding** is one reported problem: `comment-checker` reports a `<comment>` element,
`test-checker` a `<finding>` element. A **kind** (called `reason` on a comment and `rule` on a
finding) names *why* the element was reported. Naming the reason never changes *whether* something is
reported — it only tells the reader and the agent what to do about it.

## Evidence

A contextual verdict must be able to cite the thing it condemns. `comment-checker` cites the evidence
in the comment's `reason`: the tokens a comment shares with adjacent code, or a verb→operator pair
(`restates-code: increment +=`), plus the flow narration it names (`narrates-control-flow`). A verdict
that cannot cite such evidence is **not** emitted as a contextual one — the comment keeps its
text-level reason. Evidence is cited only from a trustworthy context (a whole-file `Write`); an
`Edit`/`MultiEdit` fragment keeps the text-level reason. This keeps the message checkable instead of a
bare accusation.

## Unreliable context

A `Write` gives the whole file, so a comment's neighbours are trustworthy. An `Edit`/`MultiEdit`
gives only a fragment, so the surrounding code a comment appears to restate may be missing or
misplaced. That context is **unreliable**: context-dependent verdicts must not be emitted on it. In
practice the contextual kind (`restates-code`, `narrates-control-flow`) is simply not emitted there;
the comment is still reported on its text-level reason. Purely textual rules (a `TODO`,
commented-out code, a skip marker) still apply, because they need no context to be true.

`comment-checker` reports every comment that is neither justified nor proven benign, and a kind
refines *why* it is reported — it does not gate whether it is. A repo may instead report only the
kinds it can prove; the choice is a product decision, recorded here so the two hooks do not drift.

For `test-checker`, a `Write` carries no old text, so the diff rules can compare the payload against
the committed baseline (`git show HEAD:<path>`, 150 ms budget). The baseline is **opt-in and off by
default**: set `TEST_CHECKER_WRITE_BASELINE=1` (for example in the `env` block of
`.claude/settings.json`) to enable it; when enabled it costs about **7 ms p95** per `Write`. Nothing
is spawned unless the feature is enabled, the path is a test file in a supported language, and a
`.git` ancestor is found by walking up. The baseline is a convenience, not a proof: it may miss
earlier **uncommitted** edits from the same session, so a `Write` that repeats an uncommitted change
is compared against the last commit, not the working tree. A payload with no `cwd` does not request a
baseline; when enabled and git is unavailable, the path is unsafe, the file is untracked, or the
lookup times out, the diff rules are skipped with a visible `Skipping:` line instead of failing
silently.

## Removal findings at the default gate

The hook's default gate is **`--min-confidence medium`**. A broad refactor can produce
`test-removed`/`assertion-removed` findings that are real but not tampering, so the refactor guard
demotes those two rules to **Low** instead of stopping at Medium (a Medium finding would still exit
`2`). A Low finding is **invisible to the agent at the default gate**: the hook exits `0`, prints no
`Skipping:` line for it, and the agent sees nothing. The confidence floor also gates `--strip`
cleanup candidates: a finding below `--min-confidence` is neither reported nor removed, nor listed
as kept awaiting approval, even when a `.test-checker.json` `remove` entry approves its rule. The
finding is only visible (and removable) to a human or a CI job that runs with `--min-confidence
low`. All other rules keep their existing confidence, and a genuine deletion in a file that was
not mass-rewritten stays High and still blocks.

A proposed (not implemented) CI guard for this gap: on every PR, compute the set of test declarations
and assertion subjects in the base and head revisions, and post a PR comment with the delta — "this
change removes N tests and M assertion subjects" — listing the names. That surfaces a demoted
removal to the human reviewer without changing the hook's gate.

## Floor

A **floor** is a per-kind minimum on the evaluation corpus, not an aggregate. Precision and recall
are computed per kind and each kind whose ground-truth bucket is large enough must clear the floor,
so a regression in one kind cannot hide inside a healthy overall score. A kind with no predictions
scores zero rather than a vacuous perfect.

## fail-open vs silent pass

These are opposites and must not be confused:

- **fail-open** — the *classifier* deliberately declines to act on something it cannot judge, and
  says so. This is correct behaviour: a conservative spare.
- **silent pass** — the *hook* exits success while having checked nothing: the binary was missing,
  the input never arrived, or a failure was swallowed. This is a defect.

`comment-checker` and `test-checker` fail open on a payload they cannot read (exit `0` with a
`Skipping:` line). An **internal** failure exits `1` with a visible "did not run" line from the
binary itself; the wrapper also maps a missing or unexpected binary to `1`. Both are documented and
gated by `tests/readme_hook.rs`.

## Exit codes

| code | meaning |
| ---- | ------- |
| `0` | pass, or a deliberate skip. A skip **always** prints a visible `[<tool>] Skipping: <reason>` line on stderr — never a silent exit. |
| `2` | at least one finding remains after the confidence gate. |
| `1` | **did not run**: the binary failed internally (nothing was checked), or the wrapper could not run it (binary missing / unexpected status). |

The malformed / empty / unknown-tool / missing-path / unknown-extension / oversize / parse-budget
cases all exit `0` **with** the visible `[<tool>] Skipping: <reason>` line, and `tests/parity.rs`
asserts that line from `parity/vectors.json`. An internal failure exits `1` with
`[<tool>] did not run — nothing checked this write.` followed by the reason; a broken check can never
look like a clean pass.

A crash is also non-zero: release builds use `panic = "abort"` and no `catch_unwind` (or panic hook)
is installed (`Cargo.toml`), so a panic aborts (SIGABRT, a non-zero status) instead of exiting `0`;
the documented wrapper passes it through, so a crash cannot look like a clean pass.

Per the official hooks docs, stderr from a hook that exits `0` is never shown to the agent: the
`Skipping:` lines and Low findings are for humans and logs only. Exit `1` is a non-blocking error that
shows a `<hook name> hook error` notice to the human in the transcript; exit `2` is the only path that
feeds stderr back to the agent.
