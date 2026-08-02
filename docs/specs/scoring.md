# Scoring

## What counts — Decided

Three signal categories feed the score:

1. **Fixing lint/smell issues** — resolving findings from the configured
   analyzer(s) earns points; introducing new findings costs points.
2. **Code churn discipline** — net-positive, focused sessions (e.g. more
   cleanup/refactor than sloppy addition, reasonable diff size for the
   change) score better than large messy diffs.
3. **Test/build health** — keeping the build green and tests passing scores
   well; leaving things broken at session end costs points.

Explicitly out of v1 scoring: session consistency/regularity (idle gaps,
cadence across days). Not rejected — just not part of the initial model.

## Open questions

- Exact formula: how are the three categories weighted/combined into one
  score? Needs a first pass once real data (from tsc/Biome, see
  [tool-integrations.md](./tool-integrations.md)) is available to calibrate
  against.
- "New issues introduced" — detected by diffing analyzer output before/after
  the session, or by watching live analyzer runs during the session?
- Build/test health — does stats-tracker run the build/tests itself, or read
  results from something already run (CI, a watch task)?
- Should score be session-only, or also rolled up into a daily score when
  multiple sessions happen in one day?

## Future

- Session consistency as a scoring input (see [sessions.md](./sessions.md)).
