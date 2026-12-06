# Roadmap

Planned work, in blocks. Each block is independently shippable; entries inside a
block are ordered. Status is `now`, `next` or `later`. Finished work leaves this
file.

Cross-repo items are marked **[cc+tc]**: they change `src/engine.rs`,
`src/cli.rs`, `src/main.rs`, `parity/**` or `parity/vectors.json`, which are
byte-identical across both repos (`parity/check.py`), so they ship as one wave on
the same branch name in both repositories.

## Block A - Rule precision

Misfires found by the secondary corpus (`eval/README.md`).

| # | Item | Status |
|:-:|:-----|:------|
| A5 | Matcher coverage: add testing-library matchers as the corpus surfaces them; the JS matcher set is gated per language (see `src/rules.rs`). Needs D1's labels: unlabelled, the corpus shows hits, not misfires. | later |

## Block B - Cleanup-pass safety

| # | Item | Status |
|:-:|:-----|:------|
| B2 | Drop the blank line a removed span leaves behind without touching pre-existing blank lines. | later |

## Block C - Configuration

| # | Item | Status |
|:-:|:-----|:------|

## Block D - Evaluation

| # | Item | Status |
|:-:|:-----|:------|
| D1 | Truth labels for a slice of the secondary corpus, so precision stops being a hit-rate estimate. The 350 manifest payloads carry only `{kind, commit, path}`; `build_secondary_corpus.py` calls the corpus "not a labelled truth set" and `measure` reports hits per rule, not precision. Scope: label one repo's `write` payloads, reusing the primary corpus's `expected` field and the `eval/replay_removal_truth.json` shape (`{note, cases:[{key,kind,path}]}`). | next |
| D2 | Differential oracle against an independent test-smell implementation, gated on the "reference flags, we spare" group only. No trusted peer exists yet. | later |

## Block E - Infrastructure

| # | Item | Status |
|:-:|:-----|:------|
| E3 | Setup skill for the published hook wiring (the `npm run doctor` wrapper shipped in test-checker#110 and comment-checker#66). | later |

## Not adopted

| Idea | Why |
|:-----|:----|
| Semantic test-file admission in `comment-checker` | Every code file is comment-worthy; a "is this a test" gate has no comment-domain meaning. |
| Comment-checker's spare-unless-proven keyword posture | Inverted product stance: this repo flags unless justified, so a keyword would acquit a `no-assertion` test that merely names a reason. |
| File-wide in-source suppression marker | Retired in favour of the committed, reason-bearing `.test-checker.json`. |
