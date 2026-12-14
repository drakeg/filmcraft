# Custom release ledger and policy

Stable baseline checked 2026-12-11: `120dc533e` (v0.21.1 custom, PR #8). Prior session recorded local install of this SHA and user-confirmed Finder open. Current installed SHA must be rechecked before any update. PR #9 merged in stable d3fb341a4; not yet a verified installed release. Upstream merge in progress, not installable. Do not infer a passing CI result from merge status.

| Change | PR | State |
|---|---|---|
| YouTube chapters | #4 | Merged |
| Timeline transcript exports | #5 | Merged |
| Publishing thumbnail | #6 | Merged |
| Publishing metadata | #7 | Merged |
| macOS Finder integration | #8 | Merged; installed baseline previously verified |
| Editing review | #9 | Merged; installed validation pending |
| Nested speech pause safety | MM-EDIT-1A | Proposed; validation pending |

Use upstream semantic version and record custom build commit separately; do not invent a release tag. Install only a merged stable SHA with relevant regression checks and a successful release build (desktop and CLI). Build in separate clean worktree, stage signed bundle, verify identity, SHA, signature and CLI compatibility; preserve rollback bundle. Require safe exclusion of FilmCraft and helpers immediately before replacement; if race-free exclusion is unavailable, defer. Never quit, launch or restart the editor, touch projects or settings, or install upstream-only/draft builds. Verify replacement without launching; restore backup if unsuccessful. Report SHA, checks, backup and reason for deferral. No paid service or public release implied by local install authorization.
