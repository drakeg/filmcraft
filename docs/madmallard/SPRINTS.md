# Sprints

Reviewed 2026-12-11. Target 1–3 working days per small feature slice, not a delivery guarantee. Start the next ready slice after verification; maintenance proceeds in parallel. P0 safety and broken builds preempt feature work. Each slice needs an independently reviewable PR.

## Kanban tracking

Sprint tracking uses the existing Paperclip FilmCraft project board: [/MAD/projects/a3686340-44f0-4175-8269-9b339ff8ee58](/MAD/projects/a3686340-44f0-4175-8269-9b339ff8ee58). The board is shared across project work, while this file remains the authoritative sprint record for FilmCraft.

| Board status | Meaning in this repository |
|---|---|
| Backlog | Captured in `BACKLOG.md`, not yet prepared for execution. |
| Ready | Acceptance criteria are clear and the slice can be claimed without unresolved dependencies. |
| In progress | An owner is actively implementing or validating the slice. |
| Review | The change is available for independent review; it is not complete until review and required checks pass. |
| Blocked | A named dependency or decision prevents progress; record the blocker and next action in the issue. |
| Done | The acceptance gate passed, documentation is current, and the corresponding GitHub change is merged or explicitly recorded as the approved terminal state. |

The coordinator owns board hygiene; the creator engineer owns implementation status; QA owns the review disposition. Move a card when its status changes, and link it to the relevant GitHub issue or PR. At sprint close, mark completed slices Done, carry unfinished slices forward with their current status and evidence, and update this table and `BACKLOG.md` in the same repository change.

Synchronization rule: GitHub `madmallard/stable` and the two planning files in this directory are the source of truth. The board is an execution view, not a competing backlog. Changes to scope, priority, acceptance criteria, or sprint status must be made in the GitHub files first (or in the same reviewed PR), then reflected on the board; board-only cards do not establish FilmCraft scope.

| Sprint | Goal | Status | Acceptance gate |
|---|---|---|---|
| S0 | Creator foundations | Merged | Chapters, transcripts, thumbnail, metadata, Finder open: PRs #4–8; retain behavior during sync. |
| S1 | Nondestructive editing review | In progress | PR #9: transcript gap/filler suggestions; verify no project or history mutation; add contextual review UI and explicit selected-cut/undo flow in separate PRs. |
| S2 | Faster episode assembly | Planned | Repeated speech candidates, B-roll candidates, reusable branded intro/outro and audio presets; review before applying; no speech or media silently lost. |
| S3 | Unified publishing workspace | Planned | Export video, captions, transcripts, chapters, thumbnail and metadata with validation and per-channel presets; no upload. |
| S4 | Shorts workflow | Planned | Duplicate source sequence safely, vertical reframing, caption safe zones, per-platform export, review before export. |
| S5 | Pilot and hardening | Planned | Run representative full edit/export on isolated copies; measure editing effort and defects against baseline; improve bottlenecks; document onboarding. |
| S6 | Optional distribution | Discovery | Validate actual demand, licensing, API scopes and authentication before any direct publishing; explicit confirmation per upload. |

## Continuous maintenance lane

- Fetch upstream daily or more often; report fetched SHA, lag and conflicts. Integrate in dedicated worktree, never block unrelated features.
- Prioritize failing builds, CI, regressions and data integrity; prefer equivalent upstream features and upstream contributions where appropriate.
- Independently validate merged stable builds and install locally only under release policy. No release deadline overrides safety.

## Definition of done

Acceptance criteria demonstrably met; relevant tests, formatting, clippy and platform checks recorded; docs updated; PR reviewed and merged under branch protections. Installed is a separate status requiring exact SHA and bundle verification. Draft or untested code is not done. Record deviations and blockers; never count a plan as delivery.
