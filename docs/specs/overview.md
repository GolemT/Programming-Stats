# Overview

## Premise

Make coding at work feel more like a game — without turning it into a fake
gamification layer bolted on top. **The stats themselves are the game.**
There's no separate points-for-points'-sake system; motivation comes from
seeing real, meaningful numbers about your own coding sessions and trying to
beat your own past performance.

A single computed **score** can be derived from the underlying stats (see
[scoring.md](./scoring.md)), but the score is a summary of real signal
(issues fixed, churn discipline, build health) — not an arbitrary XP curve.

## Core loop

1. Start a session (manually) before you start coding.
2. While coding, a live dashboard shows running stats — issues found/fixed,
   lines changed, build/test status.
3. Stop the session. Get an end-of-session summary and score.
4. The session is recorded into history. If it beats a personal best, that's
   surfaced ("new record" — see [records.md](./records.md)).
5. Over time, a private history/leaderboard shows your best days and trends.

## Non-goals (for now)

- No social/multiplayer leaderboard — this is a **private**, personal
  leaderboard against your own history.
- No arbitrary game mechanics (badges, fake currencies, streak-shaming) that
  aren't grounded in a real code-quality or productivity signal.

## Tools referenced in README

- Clippy (Rust)
- tsc (TypeScript)
- Roslyn (C#)
- Biome (ESLint & Prettier)
- Sonar scanner

See [tool-integrations.md](./tool-integrations.md) for which one comes first
and why.
