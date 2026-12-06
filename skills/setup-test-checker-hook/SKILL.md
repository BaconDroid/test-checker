---
name: setup-test-checker-hook
description: Use when wiring the test-checker PostToolUse hook into a project, verifying an existing installation, or diagnosing why the hook reports nothing. Covers the build, the exact wrapper command, and the doctor.
---

# Setting up the test-checker hook

`test-checker` reports weakened or superfluous tests **after** a write lands. It cannot prevent or
undo the write; exit `2` is feedback the agent reads on its next turn.

## When to use

- The user asks to install, wire, or enable the test checker.
- Findings stopped appearing, or a write went unchecked with no message.
- Someone reports `exit 127`, `did not run`, or a silent pass.
- A CI job needs the same gate the hook uses.

## 1. Build the binary

This fork publishes no npm package and no Homebrew formula. Build from source:

```bash
git clone https://github.com/BaconDroid/test-checker
cd test-checker
cargo install --path . --locked
```

Rust 1.85+ and a C compiler are required (the tree-sitter grammars are C).

Confirm before wiring anything:

```bash
command -v test-checker && test-checker --version
```

`--version` must print `test-checker <version>` and exit `0`. If it does not, stop here - a hook
wired to a binary that cannot run reports nothing and looks like a clean pass.

Prebuilt binaries exist on GitHub Releases but lag the source tree. Build from source when the
latest behaviour matters.

## 2. Wire the hook

Register a `PostToolUse` hook for `Write|Edit|MultiEdit`. Copy the command **verbatim** from the
README `## Setup` block - do not paraphrase it:

```json
{
  "hooks": {
    "PostToolUse": [
      {
        "matcher": "Write|Edit|MultiEdit",
        "hooks": [
          {
            "type": "command",
            "command": "if command -v test-checker >/dev/null 2>&1; then exec test-checker; fi; cat >/dev/null; echo '[test-checker] did not run - nothing checked this write.' >&2; exit 1"
          }
        ]
      }
    ]
  }
}
```

`tests/readme_hook.rs` runs that exact text. A bare `test-checker`, a `|| exit 0`, or any other
weakening that turns a missing binary into a silent pass **fails the build**. If the wiring needs to
change, change the README first and let the test follow.

The wrapper exists because a bare command exits `127` without reading stdin when the binary is
absent. The edit then goes unchecked and nothing says so. The wrapper resolves the binary, passes
its exit code through, and only when the binary is missing drains stdin (so a large payload never
raises `SIGPIPE`) and exits `1` with `did not run`.

It assumes a POSIX shell: `command -v`, `cat`, and `>&2` must exist. On Windows without one, wire
`test-checker.exe` directly or run it through a shell that provides them.

## 3. Verify with the doctor

Run the doctor **from the directory whose settings file should be checked**:

```bash
bash scripts/doctor.sh
# or, from a source checkout with the npm wrapper:
npm run doctor
```

It checks four things and stops at the first failure:

| Check | Failure means |
|---|---|
| binary on `PATH` | not installed, or `PATH` does not reach it |
| `--version` exits `0` | binary is broken; rebuild it |
| `.claude/settings.json` references `test-checker` | hook is missing or misnamed (absent file is a note, not a failure) |
| known-bad payload exits `2`, known-good exits `0` | the gate contract is broken |

A clean run ends with `doctor: OK`. The doctor also warns about legacy `test-checker: allow`
file-wide markers, which no longer suppress anything - migrate them to `.test-checker.json`.

## Exit codes

| Code | Meaning |
|------|---------|
| `0` | pass, or a deliberate skip (skips print a visible `Skipping:` line) |
| `2` | at least one finding remains after filters and the confidence gate |
| `1` | did not run - an internal failure, or the wrapper could not run the binary; nothing was checked |

Malformed, empty, unknown-tool, and non-test payloads exit `0` with a `Skipping:` line. Treat `1` as
a wiring defect, never as a pass.

## Common failures

| Symptom | Cause | Fix |
|---|---|---|
| `exit 127`, no message | bare `test-checker` instead of the wrapper | use the README command verbatim |
| `[test-checker] did not run` | binary not on `PATH` in the hook's environment | install it, or point `PATH` at the build directory |
| Findings never appear | hook matcher does not match the tool name | matcher must be `Write\|Edit\|MultiEdit` |
| Everything is a finding | confidence gate too low | set `--min-confidence medium` (the default) or higher |
| Check runs but always passes | hook wired to a different checker | run the doctor; it exercises the real gate |

## Never

- Weaken the wrapper to make a missing binary look like a clean pass.
- Treat `exit 1` as success - nothing was checked.
- Edit `.test-checker.json` to silence a finding the user did not ask to suppress.
- Assume the hook blocks a write. It reports; the agent decides what to do next.
