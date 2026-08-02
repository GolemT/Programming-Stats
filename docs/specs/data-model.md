# Data Model & Storage

## Scope — Decided

Start with a **global aggregate**: one history across all repos/projects
worked in, since a real workday spans multiple repos. Per-project tracking
is planned as a **setting to add later**, not the initial default.

## Open questions

- Where does session/history data live — a local file (e.g. under
  `~/.local/share/stats-tracker/` or similar), embedded DB (SQLite), or
  something else?
- Schema for a session record: start/end time, per-tool issue counts
  (before/after), lines added/removed, build/test pass state, computed
  score. Needs a first concrete pass once [scoring.md](./scoring.md) is
  nailed down.
- When per-project scoping is added, does it replace global aggregate data
  or layer on top (global stays as roll-up of per-project)?
- Any need to associate a session with a specific repo/branch even while
  aggregate-only, so per-project can be backfilled later? (Leaning yes —
  cheap to capture now, expensive to reconstruct later.)

## Future

- Per-project tracking as an opt-in setting.
- Possible export (CSV/JSON) for the user's own analysis outside the TUI.
