# Records & History

## Premise — Decided

A private, personal history — not a social leaderboard. Purpose is to show
your best days and tell you when you've hit a new record.

## Tracked record categories — Decided

- **Best score** — highest computed session/day score (see
  [scoring.md](./scoring.md)).
- **Most issues fixed** — raw count of lint/smell issues resolved in a
  session or day.
- **Longest streak** — consecutive days/sessions meeting some bar (e.g.
  net-positive session, build stayed green).
- **Cleanest session** — fewest new issues introduced relative to lines
  changed.

## Open questions

- Streak bar: what exactly must be true for a day/session to "count" toward
  a streak (net-positive score? zero new issues? build green?) — needs a
  concrete threshold once scoring is calibrated.
- Records at session grain, day grain, or both? (e.g. "best single session"
  vs "best day" when multiple sessions occur).
- How is a new record surfaced — inline in the end-of-session summary, a
  separate notification, both?
- Retention: keep full history forever, or roll up older data?

## Future

- Per-project record history, once per-project tracking exists (see
  [data-model.md](./data-model.md)).
