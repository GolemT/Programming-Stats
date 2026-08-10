# Tool Integrations

## V1 — Decided

**tsc / Biome (TypeScript)** is the first integration, chosen to match the
user's actual day-to-day work at work (not this project's own Rust
language).

## Later (from README, order TBD)

- Clippy (Rust)
- Roslyn (C#)
- Sonar scanner

## Invocation mechanism per tool — Decided (Biome, tsc), Future (rest)

Researched whether each tool offers a persistent/daemon process to avoid
per-invocation cold-start cost (relevant since the file watcher can trigger
scans very frequently). Findings:

- **Biome** — has an official, documented daemon: `biome start`/`stop` plus
  a `--use-server` flag on the normal CLI. The CLI invocation shape doesn't
  change (still `Command::new("biome")...`) — the flag just makes that
  short-lived CLI process act as a thin client to an already-warm background
  process instead of doing a full cold analysis itself. **Decided: use
  `--use-server` from the start.** Zero architecture cost, official API,
  doesn't affect the project-version-fidelity reasoning (still runs the
  project's own pinned Biome install). Start the daemon **eagerly at
  `BiomeScanner` construction** (explicit `biome start`) rather than
  lazily on the first `check` call, so startup cost lands on session setup
  instead of the first live file-change event. Consequence: this makes
  scanner construction fallible (starting a process can fail), so
  `BiomeScanner::new()` needs to return a `Result`.

  **Implemented and working** (`src/scanners/biome.rs`). Notes from getting
  it there:
  - `biome start`'s launcher process does exit on its own — the earlier
    claim here that it "never returns control to the caller" was wrong.
    The `.output()` hang came from a different mechanism: `.output()` pipes
    stdout/stderr and reads them to EOF, and the *daemon* (forked by the
    launcher, kept alive on purpose) inherits those piped file descriptors
    and never closes them — so the EOF read never completes even though
    the launcher itself exited cleanly. Fix: launch with `.spawn()` and
    explicit `Stdio::null()` on stdout/stderr, never `.output()`/`.status()`/
    `.wait()` on it — fire-and-forget, matching the "shared resource, not
    something you own" framing decided earlier.
  - Separately, **`check --use-server` fails fast rather than waiting for
    the daemon** — if none is reachable at the exact moment it's called, it
    exits non-zero with empty stdout immediately, no retry/backoff of its
    own. Since `.spawn()` returns before the daemon has necessarily
    finished coming up, this is a real race, reproduced directly: racing
    `check` against a just-launched `start` gives `"No running instance of
    the Biome daemon server was found."` on stderr and 0 bytes on stdout.
    Fix: `BiomeScanner::new()` retries a lightweight `check --use-server`
    call (short sleep between attempts, capped attempt count) until stdout
    comes back non-empty, before returning `Ok(Self)` — readiness is
    judged by non-empty stdout, not exit code, since `check` legitimately
    exits non-zero on a *successful* run that found lint issues.
  - `biome start` **is idempotent** — confirmed by calling it twice in a
    row while a daemon was already up; it just reports "already running"
    and exits 0. No need to check daemon state before calling it.
- **tsc** — `tsserver` (the actual persistent process behind VS Code's TS
  support) has a real, documented JSON protocol, but no existing client
  library (Rust or otherwise) — would mean hand-rolling the protocol.
  `tsc --watch` stays resident but only emits human-readable text, no JSON.
  **Decided for v1: plain shell-out + text parsing**, as already planned.
  Revisit tsserver only if cold-start proves to be a measured problem.

  **Why tsc isn't redundant with Biome:** Biome's linter is purely
  syntactic/AST-based — no type checker, no cross-file type inference, by
  design (that's part of how it stays fast). tsc's diagnostics come from
  full-program type inference: wrong argument types, incompatible
  assignments, typo'd/missing object properties, bad return types,
  `strictNullChecks` violations, generic constraint violations. None of
  that is visible without a type checker, so the two tools surface
  different bug classes rather than overlapping. (Even ESLint's "type-aware"
  rules only get this by internally invoking the TS type checker via
  `parserServices` — it's tsc's analysis, not an independent signal — which
  is exactly the cost Biome opted out of.) Confirms the parsing effort is
  worth it rather than being duplicate work.

  Parsing notes for when this gets implemented: use
  `tsc --noEmit --pretty false` — this forces the stable one-line-per
  -diagnostic format (`file(line,col): error TSxxxx: message`) regardless
  of TTY detection (plain `tsc` auto-formats into multi-line colorized code
  frames on a TTY as of TS 5.x). Some diagnostics (generic type mismatches
  especially) wrap onto indented continuation lines with no
  `file(line,col):` prefix — parser needs to append those to the previous
  diagnostic's message rather than treating them as new entries.

  Also unlike Biome, tsc needs a real `tsconfig.json` to produce meaningful
  output — a standalone file compiles with default options only. See
  [architecture.md](./architecture.md#scanner-project-root-discovery-tsc--decided)
  for the nearest-wins directory-walk resolution algorithm and the decision
  to leave monorepos (multiple sibling `tsconfig.json`s) unsupported for v1.
- **Clippy** — no daemon for `cargo clippy` itself. The closest thing is
  `rust-analyzer` (a different tool — the LSP server) configured to run
  Clippy on save, but that's a **push**-based model (server notifies you
  when diagnostics change) rather than the CLI's **pull** model (you ask,
  it answers) — a different interaction shape, not a drop-in swap. Future.
- **Roslyn** — the `VBCSCompiler` compiler-server used by `dotnet build` is
  real and persistent but is a build-speed cache only, with no diagnostics
  query API. A genuine standalone Roslyn LSP server exists but Microsoft
  describes it as "early and very experimental." Future.
- **Sonar** — `sonar-scanner` has no daemon (fresh JVM every run). The only
  persistent option is the full SonarQube *server* (own DB, HTTP API,
  minutes-scale — wrong shape for per-save checks) or SonarLint's language
  server, reachable only via an undocumented, reverse-engineered protocol
  per third-party investigation. Future — don't chase this.

Net: no uniform daemon story across tools. Only Biome's is low-risk enough
to adopt now; the rest stay one-shot CLI invocations for the foreseeable
future, each for a different reason (missing, wrong interaction model,
experimental, or unofficial/too heavy).

## Open questions

- How is "new issue" vs "pre-existing issue" determined per tool — diffing
  full-project analyzer output before/after a session, or scoping to files
  touched during the session?
- Sonar scanner is a network/service-backed tool (not a local CLI like the
  others) — will need separate auth/config handling whenever it's picked up.
- Multi-tool projects (e.g. a repo with both tsc and Biome) — do their
  findings get combined into one issue count, or tracked separately?
