# Sprints

Reviewed 2026-12-14. Target rapid 1–3 working day Sprints containing multiple related feature slices, not a delivery guarantee. Start the next ready slice after verification; maintenance proceeds in parallel. P0 safety and broken builds preempt feature work. Each slice needs an independently reviewable PR.

| Sprint | Goal | Status | Acceptance gate |
|---|---|---|---|
| S0 | Creator foundations | Merged | Chapters, transcripts, thumbnail, metadata, Finder open: PRs #4–8; retain behavior during sync. |
| S1 | Nondestructive editing review | In progress | PR #9 merged: transcript gap/filler suggestions; PR #17 merged: nested speech safety regression; add contextual review UI and explicit selected-cut/undo flow in separate PRs. |
| S2 | Faster episode assembly | In progress | Repeated speech candidates (#14), branded templates (#18), audio review (#16) merged; B-roll candidates, template UI/preset QA and audio presets remain; review before applying; no speech or media silently lost. |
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

## Accelerated creator delivery

- Sprint A — Editing acceleration: contextual transcript review, seek and selection, safe undoable edits, repeated-take review, B-roll candidates and dialogue/audio review.
- Sprint B — Episode finishing: branding presets, logo replacement and preview, audio leveling and ducking, caption styling, unified export preflight and metadata.
- Sprint C — Repurpose and publish: independent vertical sequence copies, highlight candidates, manual framing and safe zones, caption and export presets for YouTube long-form/Shorts, TikTok, Instagram and Facebook.
- Sprint D — Production hardening: representative long-form and short-form pilot, batch export, workflow timing, regression fixes and release qualification.

Run maintenance and feature slices in independent worktrees. Start the next ready slice without waiting for the entire Sprint to merge. Keep individual PRs reviewable and retain all safety gates. No paid service or automatic publication is implied.
