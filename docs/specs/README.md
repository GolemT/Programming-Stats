# Specs

Working specs for stats-tracker, captured from design discussions so decisions
aren't lost between sessions. Each file covers one area. Update these as
decisions change — they reflect current thinking, not a frozen contract.

- [overview.md](./overview.md) — what this project is and the core premise
- [architecture.md](./architecture.md) — components (scanners, aggregator, file watcher, TUI) and build order
- [sessions.md](./sessions.md) — what a "session" is and its lifecycle
- [scoring.md](./scoring.md) — what earns/loses points
- [records.md](./records.md) — history, personal bests, "new record" moments
- [dashboard.md](./dashboard.md) — live TUI view and end-of-session summary
- [tool-integrations.md](./tool-integrations.md) — which linters/analyzers feed the tracker, in what order
- [data-model.md](./data-model.md) — storage scope and persistence

## Status legend

Each doc marks items as:
- **Decided** — settled in discussion, build against this
- **Open** — direction agreed, details still TBD
- **Future** — explicitly deferred, not v1
