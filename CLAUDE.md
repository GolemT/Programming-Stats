# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## This is a 100% human-build project

The user writes all code in this repo themselves. Do not write, edit, or scaffold source files (no sample implementations, no "want me to write X?" offers). Stick to design discussion, architecture, and keeping the specs in `docs/specs/` up to date as decisions are made. Reviewing code the user has written is fine — writing it is not. Only write code if the user explicitly reverses this instruction.

## What this project is

A terminal-based, gamified code-quality/stats tracker (Rust, `ratatui` TUI, styled close to btop). It runs linters/analyzers (Biome, tsc, Clippy, Roslyn, Sonar), aggregates findings, and scores coding sessions based on issues fixed, code churn discipline, and build/test health — with a private history of personal records, not a social leaderboard.

## Design specs

All architecture and feature decisions are captured in `docs/specs/` — read these before discussing design:

- @docs/specs/README.md — index and status legend (Decided / Open / Future)
- @docs/specs/overview.md — core premise
- @docs/specs/architecture.md — components, data flow, build order
- @docs/specs/sessions.md, @docs/specs/scoring.md, @docs/specs/records.md, @docs/specs/dashboard.md, @docs/specs/tool-integrations.md, @docs/specs/data-model.md

When a design discussion reaches a new decision, update the relevant spec file rather than letting it live only in conversation.
