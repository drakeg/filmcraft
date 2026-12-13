# Custom release ledger and policy

Stable branch checked 2026-12-13: `cf8f4200b6dce517b233aede7f97c299650d67bc`. Previously installed baseline remains `120dc533e` (v0.21.1 custom, PR #8); current installed SHA must be rechecked before any update. PR #9, MM-EDIT-1A and MM-EDIT-3 are merged in stable but are not verified installed releases. MM-AUDIO-1 explicitly records that its intended checks were not runnable because `cargo` was unavailable. Do not infer a passing CI result from merge status.

| Change | PR | State |
|---|---|---|
| YouTube chapters | #4 | Merged |
| Timeline transcript exports | #5 | Merged |
| Publishing thumbnail | #6 | Merged |
| Publishing metadata | #7 | Merged |
| macOS Finder integration | #8 | Merged; installed baseline previously verified |
| Editing review | #9 | Merged; installed validation pending |
| Nested speech pause safety | MM-EDIT-1A | Merged stable `27d1c9e0`; installed validation pending |
| Repeated phrase/take review | MM-EDIT-3 | Merged stable `cf8f4200`; installed validation pending |
| Audio path review | MM-AUDIO-1 | Stable review record; checks not run (`cargo` unavailable) |

Use upstream semantic version and record custom build commit separately; do not invent a release tag. Install only a merged stable SHA with relevant regression checks and a successful release build (desktop and CLI). Build in separate clean worktree, stage signed bundle, verify identity, SHA, signature and CLI compatibility; preserve rollback bundle. Require safe exclusion of FilmCraft and helpers immediately before replacement; if race-free exclusion is unavailable, defer. Never quit, launch or restart the editor, touch projects or settings, or install upstream-only/draft builds. Verify replacement without launching; restore backup if unsuccessful. Report SHA, checks, backup and reason for deferral. No paid service or public release implied by local install authorization.
