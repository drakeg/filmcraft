# Prioritized backlog

P0 urgent stability, P1 current creator value, P2 next workflow, P3 discovery. Estimates are relative: S small, M medium, L split before implementation. Status snapshot 2026-12-11; check live Git and PR state before claiming work.

## Kanban synchronization

The backlog is tracked on the dedicated Paperclip FilmCraft Sprint Board: [/MAD/projects/4128bf07-67b4-4d2f-b06b-a69a4c072c1d](/MAD/projects/4128bf07-67b4-4d2f-b06b-a69a4c072c1d). Use the board statuses `Backlog`, `Ready`, `In progress`, `Review`, `Blocked`, and `Done` as the execution view; their definitions and sprint-close handoff rules are in [`SPRINTS.md`](SPRINTS.md).

This file and `SPRINTS.md` on `madmallard/stable` remain authoritative. Each board card must point to one backlog ID and its GitHub issue or PR. The coordinator updates priority and scope here, the assigned engineer updates implementation state, and QA records review evidence before a card moves to Done. When a card changes status or acceptance criteria, update the relevant GitHub file in the same reviewed change; reconcile board cards from these files after each sprint review. Do not create board-only backlog items or use MMC-prefixed IDs as FilmCraft scope.

| ID | Priority | Size | State | Acceptance criteria |
|---|---|---|---|---|
| MM-SYNC-1 | P0 | L | Active | Complete current upstream integration, no unresolved paths, preserve creator features, build/test, open stable-target PR. |
| MM-SYNC-2 | P0 | M | Ready after sync | Daily upstream lag check, incremental sync, no duplicate implementation; record tested SHA. |
| MM-REL-1 | P0 | M | Ongoing | Validated stable only, safe exclusion of running app, signed verified bundle, backup/rollback, no project mutation. |
| MM-QA-1 | P0 | M | Ready | Regression matrix: Finder open/dirty cancel, audio playback recovery, consent, updater protection, silence preview/ripple/undo, publishing exports. |
| MM-QA-2 | P1 | M | Ready | Measure CI durations and bottlenecks; optimize without dropping required tests; separate CI PR. |
| MM-EDIT-1 | P1 | S | Draft PR #9 | Read-only transcript gap/filler suggestions, parameter validation, explicit gap-not-silence warning, tests. |
| MM-EDIT-2 | P1 | M | Ready after EDIT-1 | Review panel with timestamp, context, seek, accept/reject, stale-result guard and undoable selected edits. |
| MM-EDIT-3 | P1 | M | Ready | Flag repeated phrases/takes without conflating intentional repetition; preserve surrounding context. |
| MM-EDIT-4 | P1 | M | Ready | Suggest B-roll opportunities from transcript and available media; no fabricated asset availability or auto-cut. |
| MM-BRAND-1 | P1 | M | Ready | Reusable intro/outro, logo and lower thirds; replaceable assets, preview and project-local presets. |
| MM-AUDIO-1 | P1 | M | Ready | Review dialogue levels, noise, music ducking and channel balance; reuse upstream audio tooling; no destructive default. |
| MM-PUB-5 | P1 | M | Ready | Unified publishing export with existing commands; preflight, explicit destinations, error reporting, no uploads. |
| MM-PUB-6 | P2 | M | Planned | Reusable channel profiles, captions and thumbnail variants; preserve originals. |
| MM-SHORT-1 | P2 | M | Planned | Isolated vertical sequence copy and manual framing; source remains unchanged. |
| MM-SHORT-2 | P2 | M | Planned | Reviewable highlight candidates, caption-safe layout and batch export. |
| MM-PILOT-1 | P2 | M | Planned | Baseline vs assisted full episode metrics and review corrections; document actual evidence. |
| MM-DIST-1 | P3 | L | Discovery | Evaluate platform APIs, permissions, terms, demand and costs; no automatic publication. |

Completed foundations: MM-PUBLISH-1 through 4 (#4–7), Finder integration (#8). Merged does not establish end-to-end workflow validation. Existing upstream PR #3759 remains separate contribution work; follow maintainer rules.
