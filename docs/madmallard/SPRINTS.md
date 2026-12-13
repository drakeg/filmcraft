# Sprints

Reviewed 2026-12-13 at `cf8f4200b6dce517b233aede7f97c299650d67bc` (`madmallard/stable`). Target 1–3 working days per small feature slice, not a delivery guarantee. Start the next ready slice after verification; maintenance proceeds in parallel. P0 safety and broken builds preempt feature work. Each slice needs an independently reviewable PR.

| Sprint | Goal | Status | Acceptance gate |
|---|---|---|---|
| S0 | Creator foundations | Merged | Chapters, transcripts, thumbnail, metadata, Finder open: PRs #4–8; retain behavior during sync. |
| S1 | Nondestructive editing review | In progress | PR #9 and MM-EDIT-1A/MM-EDIT-3 are present on stable with committed regression tests; runtime CI/independent QA and installed-release validation remain unverified. Add contextual review UI and explicit selected-cut/undo flow in separate PRs. |
| S2 | Faster episode assembly | Next ready sprint | Repeated speech candidates and B-roll candidates are present on stable; verify them independently, then continue reusable branded intro/outro and audio presets; review before applying; no speech or media silently lost. |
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
