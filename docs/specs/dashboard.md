# Dashboard & Summary

## Decided

Both a live view and an end-of-session summary:

- **Live TUI dashboard** (ratatui) — kept open in a pane while coding,
  showing running stats as the session progresses (issues found/fixed,
  churn, build/test status).
- **End-of-session summary** — shown when the session is stopped: final
  score, stats for the session, and whether any records were broken (see
  [records.md](./records.md)).

## Open questions

- What exactly is on the live dashboard screen — current score estimate,
  raw counters, a diff of issues fixed vs introduced so far, elapsed time?
- Refresh strategy — poll analyzers on an interval, or react to file save
  events?
- Does the end-of-session summary print to stdout (for piping/logging) or
  stay a TUI screen?

## Future

- Historical views inside the TUI (browsing past sessions/records) rather
  than a separate command.
