# Architecture

## Components — Decided

- **Scanners (command runners)** — one per tool (Biome, tsc, Clippy,
  Roslyn, Sonar...). Each shells out to (or otherwise invokes) the
  underlying tool and produces a list of findings in a shared, generic
  shape. See [tool-integrations.md](./tool-integrations.md) for tool order
  and open questions per tool.
- **Aggregator** — merges findings from all active scanners into one set of
  usable data for the current project/session.
- **File watcher** — observes file changes during a session; per changed
  file, looks at the line diff and the diff in findings (before vs after)
  to feed [scoring.md](./scoring.md).
- **TUI** — the live dashboard (see [dashboard.md](./dashboard.md)),
  styled close to **btop** (dense, panel-based, live-refreshing terminal
  UI). Renders the aggregator's output plus session/score state.

Data flows one direction: scanners → aggregator → (file watcher diffs
findings + lines) → scorer → TUI / summary.

## Generic finding shape — Decided, implemented as `Issue`

The shared struct (named `Issue` in code, `src/scanners/mod.rs`) that every
scanner normalizes its tool-specific output into:

- `file: PathBuf` — path of the affected file
- `line` / `column: u64` — location
- `problem_id: String` — the specific lint rule/diagnostic id (Biome's
  `category`, tsc's `TSxxxx` code, etc. — settled on `problem_id` as the
  name after confirming this concept exists across all five target tools;
  see [tool-integrations.md](./tool-integrations.md))
- `message: String` — human-readable description
- `scanner: Scanners` — which tool/scanner produced it, as an enum
  (`Scanners::Biome`, ...) rather than a string `source` field

Dropped from the original draft: `severity`. The current `BiomeScanner`
parsing struct doesn't capture it — not a deliberate decision to exclude it
long-term, just hasn't been wired up yet. Worth revisiting once scoring
needs to weight warnings vs. errors differently (see
[scoring.md](./scoring.md)).

## Scanner interface — Decided, implemented as `Scanner` trait

```
trait Scanner {
    fn run(&self) -> Result<Vec<Issue>, anyhow::Error>;
    fn get_scanner_name(&self) -> Scanners;
}
```

`Scanners` is a plain, payload-free enum (currently just `Scanners::Biome`)
used both as the tag on `Issue` and as the typed selector passed to
`get_scanner()` — deliberately kept free of any scanner instance/config
payload so it stays cheap to compare and copy; session-scoped config lives
on each scanner struct instead (e.g. `BiomeScannerConfig`).

## Build order — Decided

Bottom-up, one vertical slice at a time, TUI last:

1. **First scanner: Biome.** Chosen over tsc first because
   `biome check --reporter=json` gives structured output — validates the
   `Finding` shape without also fighting a text parser.
2. **Done.** `Issue` + `Scanner` trait defined, `BiomeScanner` implemented
   and printing real findings via `dbg!`/`println!` (no TUI yet). Uses
   Biome's daemon (`--use-server`, eager-started at construction with a
   retry loop for the startup race — see
   [tool-integrations.md](./tool-integrations.md) for the full daemon
   story). Still open: `BiomeScannerConfig` is an empty stub — `run()`
   still checks `std::env::current_dir()` rather than a configured project
   path, so it only produces meaningful results when run from inside a
   target project's directory (validated so far against a small fixture
   at `test-data/`).
3. Add a second scanner (tsc) once the shape holds up, to confirm the
   abstraction generalizes. **Next up.**
4. Aggregator to combine multiple scanners' findings.
5. File watcher + line-diff/findings-diff computation feeding
   [scoring.md](./scoring.md).
6. TUI (btop-style) on top of the now-proven data layer.

## Scanner project-root discovery (tsc) — Decided

tsc requires a `tsconfig.json` to produce meaningful results (a standalone
file compiles with default options only, missing the project's real
`strict`/`lib`/path-alias settings) — unlike Biome, which can limp along
without a config file. Resolution algorithm:

- Walk upward from a starting directory (the scanned/changed file's
  directory, or cwd) checking each level for `tsconfig.json`. Stop at the
  **first** match — "nearest wins", same convention ESLint/Prettier use for
  config resolution — then invoke `tsc -p <that-dir>` rather than relying
  on cwd.
- If none is found, stop at the repo boundary (presence of `.git`), not the
  filesystem root — otherwise the walk can wander into unrelated parent
  directories on disk.
- **Monorepos (multiple independent `tsconfig.json` roots in one repo) are
  explicitly out of scope for v1.** Nearest-wins assumes a single project
  root per session; a repo with several sibling `tsconfig.json`s (common in
  monorepos) isn't handled yet — see Future below.

This resolves the `tsconfig.json`-discovery half of the open question
below; *which tools are active for a session* is still open.

## TUI style — Decided (direction), Open (specifics)

Lean close to **btop**: dense multi-panel layout, live-refreshing, terminal-
native look (borders, sparklines/graphs, color-coded severity). Exact panel
layout TBD once there's real data to display (see
[dashboard.md](./dashboard.md) for what should be on screen).

## Open questions

- Scanner invocation: sync/blocking shell-out per refresh, or spawn once
  and stream/watch mode where the tool supports it (Biome/tsc both have
  watch modes — could avoid re-invoking from scratch each time)?
- Where do scanner configs (which tools are active for a given
  project/session) get declared — a config file, auto-detected from repo
  contents (e.g. presence of `biome.json`, `tsconfig.json`), or both?
- Error handling when a scanner tool isn't installed or fails to run.

## Future

- Monorepo support: multiple independent `tsconfig.json` roots within one
  repo/session, each scanned separately with findings attributed per
  package, rather than the current single-project-root assumption.
