# Sessions

## Boundary — Decided

Sessions are **manually started and stopped**, not inferred from file
activity or git events. E.g. `stats-tracker start`, `stats-tracker stop`, or
a toggle inside the TUI.

Rationale: automatic boundaries (idle timeout, git commit windows) don't
reliably match "I sat down to focus on this" — manual control keeps the
score honest and avoids counting idle/meeting time as part of a session.

## Open questions

- What happens if a session is left running (forgot to stop)? Options:
  auto-stop after some idle threshold as a safety net, or just let the user
  correct it after the fact.
- Can a session span multiple projects/repos, given tracking starts as a
  global aggregate (see [data-model.md](./data-model.md))? Likely yes — one
  session, stats attributed globally first, per-project breakdown later.
- Pause/resume support, or is stop/start good enough?

## Future

- Per-project session scoping once the per-project setting (see
  [data-model.md](./data-model.md)) lands.
