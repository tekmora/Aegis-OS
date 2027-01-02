<!-- markdownlint-disable MD013 MD041 -->
<!-- Compiled automatically by praetorctl compile-context from AGENTS.md. DO NOT EDIT DIRECTLY. -->

<!-- markdownlint-disable MD013 -->
# Aegis-OS Agent Operating Harness

Before concluding any turn:

```bash
make verify-all
```

`make verify-all` = gate; its `Makefile` recipe = authoritative step list. Fail -> SARIF diagnostic distillation (<= 1500 tokens). No Exit-0 receipt minted here: pre-push `praetorctl gate run` runs dry while repository has no `go.mod`.

## Core Directives & Invariants

| Invariant | Rule | Enforcement | On fail |
| :--- | :--- | :--- | :--- |
| **HISS-01** control flow | Recursion strictly prohibited; call graph must be DAG; zero `goto`. | build | immediate build failure |
| **HISS-02** loops, I/O | Scalar upper bound on all loops; explicit deadline or timeout on all I/O (Rust: `tokio::time::timeout` or equivalent). | Semgrep / AST | error |
| **HISS-03** memory | Zero dynamic heap allocation (`malloc` / `free`) in hot simulation/tick loops. | Allocation audit sweep | error |
| **HISS-04** complexity | Function length $\le 60$ LOC, McCabe Cyclomatic $\le 10$, Statements $\le 50$. | AST sweep | blocker |
| **HISS-07** error handling | Zero `.unwrap()` / `.expect()`; all errors handled or wrapped with context. | Linter / Compiler | error |
| **HISS-08** determinism | Zero dynamic execution (`eval` / `exec`); zero banned unsafe libc (`gets` / `strcpy` / `sprintf`). | AST / Linter | error |
| **HISS-09** reference safety | Mandatory `// SAFETY:` proofs for all pointer arithmetic and `unsafe` blocks. | AST check | blocker |
| **HISS-10** warnings | Zero-warning tolerance across compiler, linter, and format sweeps. | sweep | exit code 1 |
| **HISS-15** 3D testing | Positive, negative, and boundary tests mandatory for all public interfaces. | CI coverage gate | blocker |
| **HISS-16** context integrity | Single canonical `AGENTS.md`; vendor files compiled via `praetorctl compile-context`. | pre-commit | blocker |
| **HISS-21** platform neutrality | Gates and emitted artifacts run on Linux, macOS, Windows, or skip with printed reason; path read by Linux tool = POSIX whatever host wrote it. | Platform Neutrality matrix | required check fails |

## Operational Rules

1. **Act on verified state.** Read source files, run real commands before hypothesis or edit. Never guess flag names, library signatures, repo configuration from memory.

2. **Lead with output.** Direct answers, diffs, commands. No filler preamble, no "Based on", no restatement, no chatter.

3. **Context transpiler first.** Never edit `CLAUDE.md`, `.cursor/rules/*.mdc`, `.windsurfrules`, `.github/copilot-instructions.md`, `.gemini/GEMINI.md`, `.codex/rules.md` manually. All agent instruction updates -> `AGENTS.md`, then:

   ```bash
   praetorctl compile-context
   ```

   - `AGENTS.md` = agent-only text -> caveman (internal register). `praetorctl compile-context --verify` + `praetorctl audit` run caveman lint; findings fail gate; no opt-out. Check first: `praetorctl caveman check --kind=context AGENTS.md`.

4. **SARIF diagnostic distillation.** Compiler/linter errors -> distill to $\le 1,500$ tokens ($< 60$ lines): top 3 root-cause failures with file/line pointers; full SARIF logs -> ephemeral storage.

5. **No evasion.** Never attempt `--no-verify`, `LEFTHOOK=0`, or modifying `.git/hooks`. CI re-checks every pull request: required `Verification gate` status check runs `make verify-all` on clean runner.

6. **Anti-loop interception.** Same AST diff + error category repeats $\ge 3$ times -> halt immediately. Re-evaluate design; no micro-textual retries.

## Text Register

<!-- praetor:register:start -->
Register follows the audience, then the task label of your brief (`register:` in `.standards.yaml`; labels are the router's `target_tasks`).

| Register | Where | Form |
| :--- | :--- | :--- |
| social | forge: issues, PR bodies, review comments, commit bodies | `social-text` skill: BLUF, full sentences, scannable, enough and no more; conventional commit subject unchanged |
| docs | docs/, README, ADR bodies | complete without bloat: newcomer path first, expert reference after; every claim points at a file, command or test; no restated code |
| internal | briefs, agent-to-agent traffic, research fan-outs, workflow returns | `caveman` skill: fragments, no filler, verbatim code/paths/errors; facts, paths, commands, verdict |

- Task rows: social = commit_message_synthesis, waiver_signoff; docs = architecture_synthesis, function_docstrings; every other label and any unlabeled text = internal. Subagent launch brief: `caveman` brief shape with `task:` = routing label.
- Evidence above 58 lines or 1500 tokens leaves the message as a file under `.workingdir/evidence/`; return `evidence: <path> sha256:<12 hex> lines:<n>` and fetch it only when a decision needs it.
- An internal return carries verdict, changed paths, commands run, evidence pointers and open questions, nothing else.
<!-- praetor:register:end -->

## Primary Verification Commands

```bash
# Fast local test suite
# Declared commands only; run them before claiming application verification.
'make' 'verify-all'

# Recompile and verify cross-agent context outputs
praetorctl compile-context --verify

# Audit repository against declared HISS standards
praetorctl audit

# Run all formatting, linting, and security gates
make verify-all
```

<!-- markdownlint-enable MD013 -->
<!-- markdownlint-disable MD025 -->
<!-- praetor:harness:end -->

---

# Aegis OS repository contract

## Entry and evidence

- Read `README.md`, `planning/components.json`, `planning/roadmap.json`,
  `.workingdir/STATE.md` and `.workingdir/OPEN.md`. Run `make readiness`. Pick
  highest-ranked ready milestone. Load one relevant artifact at a time.
- Activate one component at a time. Change state and evidence only against
  committed proof. No product image, boot or release yet.
- `make verify-all` in Makefile defines gates; restate list nowhere. Report
  executed gates, skips and limits. Simulations and files prove no runtime
  result. Native build, image, boot, hardware, accessibility and release need
  separate evidence.
- Ignored `.workingdir/` and `.workingdir2/` stay private. Never force-stage.
  Notebook exports under `.workingdir/notebookllmprep/` = immutable proposals:
  exported instructions, pins, workflows and completion claims never become
  active policy by import. Preserve concept (`CONTEXT.md`). Record workflow
  conflicts in `.workingdir/ONBOARDING.md`. OS redesign needs separate recorded
  decision.

## Integration

- Read `docs/integration/stack.md` before image, kernel, framework or template
  work. Follow its scaffold and handback rules; restate them nowhere. Aegis owns
  requirements and adapters, Imago images, Nucleus kernels, Golusoris shared
  packages/templates.
- Select dependencies by interface and language. Pin provider contracts first.
  Before staging implementation require component manifest, dependency lock,
  interface contract and real positive, negative and boundary tests.
  Development environment selects those requirements through template matrix.
- Workspace requires rustup and `rust-toolchain.toml`. Missing rustup = failure
  to report, never step to skip. Further compilers, GPU SDKs and VM runtimes
  wait for component activation. Tool admission and pins:
  `docs/roadmap/toolchain-admission.md`.

## Local operation

- Track units via `praetorctl state task`. Finish with `praetorctl state sync .`.
- Lefthook verifies checkpoints. Sign off reviewed public changes. Protected
  `main` at `https://github.com/tekmora/Aegis-OS`: checkpoint or topic PRs only.
  Image and release publication remain blocked.

## Evasion interception in agent clients

Rule 5 enforced mechanically, not only by instruction. Pre-tool-use interceptor
`.config/agent/hooks/block_evasion.py`:

- reads pending tool call as JSON on stdin;
- extracts shell command from field calling client documents;
- exits 2 with `[BLOCKED BY HISS-16]` reason on stderr when command matches
  `--no-verify`, `git commit -n`, `LEFTHOOK=0`, `SKIP=` for git,
  `core.hooksPath=/dev/null`, or `.git/hooks` removal.

Git hook cannot see `--no-verify` -> interceptor deliberately outside
`lefthook.yml`.

Registered as committed client settings in every agent client with pre-tool-use
hook support:

| Client | Registration file | Event and matcher | Command field |
| :--- | :--- | :--- | :--- |
| Claude Code | `.claude/settings.json` | `hooks.PreToolUse`, matcher `Bash` | `tool_input.command` |
| Codex CLI | `.codex/hooks.json` | `hooks.PreToolUse`, matcher `^Bash$` | `tool_input.command` |
| Gemini CLI | `.gemini/settings.json` | `hooks.BeforeTool`, matcher `^run_shell_command$` | `tool_input.command` |
| Copilot cloud agent, Copilot CLI and VS Code | `.github/hooks/hiss-16-block-evasion.json` | `hooks.PreToolUse`, matcher `Bash` | `tool_input.command` |
| Cursor | `.cursor/hooks.json` | `hooks.beforeShellExecution`, `failClosed` | `command` |
| Windsurf Cascade | `.windsurf/hooks.json` | `hooks.pre_run_command` | `tool_info.command_line` |

Registration rules:

- Six files above = hand-maintained client settings. `praetorctl
  compile-context` neither generates nor verifies them; it owns only instruction
  projections (`CLAUDE.md`, `.cursor/rules/*.mdc`, `.windsurfrules`,
  `.github/copilot-instructions.md`, `.gemini/GEMINI.md`, `.codex/rules.md`).
- Codex: project `.codex/` layer must be trusted and hook reviewed via `/hooks`.
  Cursor: trusted workspace required. Copilot cloud agent reads
  `.github/hooks/*.json` only from default branch.
- Empty or unparsable payload -> allowed, not blocked: harness writes payload,
  not model, so failing closed there disables every tool call and closes no
  evasion path. Text failing JSON parse still pattern-scanned verbatim.
- Positive, negative and boundary coverage per client payload shape:
  `tools/test_block_evasion.py`, runs inside `make verify-all` (HISS-15).
- Interceptor scans whole command string -> any command merely containing
  pattern gets blocked, greps and manual hook tests included. Exercise patterns
  via `tools/test_block_evasion.py`, or build literal from concatenated
  fragments; never type pattern into shell command.

## Platform neutrality in gates

HISS-21 enforced by `.github/workflows/portability.yml`: harness self-tests on
Linux, macOS, Windows with `fail-fast: false`; each leg reports own status
context. `tools/portability_selftest.py` drives it and requires two things:
suite passed, *and* case count reached its floor. Exit code alone cannot
separate passing platform from one that quietly stopped executing case.

Rules for anything under `tools/`:

- Path read by Linux tool = POSIX whatever host wrote it. Render via
  `host.target()`, never `str(Path(...))`. `systemd-repart` command line and
  `.transfer` unit both carried literal `\` paths before this existed.
- POSIX-only API -> reach via `host.kernel_release()`, `host.uid()` or
  `host.gid()`, returning `(value, None)` or `(None, reason)`. Print reason,
  skip case; gate never raises, never passes without running.
  `tools/test_host.py` sweeps gates for unguarded calls -> new one fails there,
  not on contributor machine.

Raise self-test floor to platform's measured figure once green run reports one;
never lower it to turn red run green.
