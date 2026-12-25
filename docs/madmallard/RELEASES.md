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

## MM-REL-1 qualification record

Helper: `packaging/madmallard/custom-release.sh` (verify, backup, exclusion check, restore), with
behaviour tests in `packaging/madmallard/custom-release-tests.sh` (34 checks, fixture bundles only).
This record is append-only by release attempt. A check is not complete because a branch merged or
a CI job was scheduled; record the exact artifact and evidence for each gate.

| Attempt | Stable SHA | Gate | Required evidence | Result |
|---|---|---|---|---|
| 2026-12-24 (MAD-827) | 1815334e | Stable source | Exact merged commit on `madmallard/stable` | Recorded: `1815334e` (PR #21). Fresh checkout only; not a release candidate |
| 2026-12-24 | 1815334e | Helper tests | `custom-release-tests.sh` on a Linux host | Passed 30/30 after QA fixes (shasum-only hashing, fail-closed ps). Fixture bundles only; no macOS run, so the macOS shasum path is covered by a shasum-only PATH test on Linux, not by macOS itself |
| 2026-12-25 | 1815334e | Helper tests | `custom-release-tests.sh` on a Linux host | Passed 34/34 after PR review fixes (exclusion check resolves relative and symlinked paths and refuses a missing bundle; hashing errors fail the tree hash) |
| 2026-12-24 | 1815334e | Build | Clean-worktree desktop and CLI build of that SHA | Pending: not run in this run (no authorized build host step recorded) |
| 2026-12-24 | 1815334e | Bundle identity | Version, commit, architecture and SHA-256 of the staged bundle | Pending authorized signing host |
| 2026-12-24 | 1815334e | Signature | `custom-release.sh signature APP` output on macOS, naming the expected team | NOT RUN: macOS only; exits 2 on Linux |
| 2026-12-24 | 1815334e | CLI compatibility | Version/help or control-protocol smoke against the same bundle | Pending |
| 2026-12-24 | 1815334e | Safe exclusion | `custom-release.sh exclude-check APP` immediately before replacement | Helper implemented and tested; point-in-time only, see deferral below |
| 2026-12-24 | 1815334e | Backup | `backup` output: copy path and tree SHA-256 | Helper tested on fixtures; live backup pending authorized install host |
| 2026-12-24 | 1815334e | Rollback | Restore rehearsal on fixtures, then post-restore tree hash | Passed on fixtures (restore, tamper refusal, running-helper refusal) |
| 2026-12-24 | 1815334e | Project safety | Before/after project and settings hashes; no project opened | Not run: no install performed |

**Deferral.** Installing over a running app cannot be made race-free with this helper: `exclude-check`
is a point-in-time `ps` check, so a launch between the check and the replacement is not caught.
Per the policy above, replacement is deferred until a race-free exclusion primitive exists. The
helper does not implement `install`; it only verifies, backs up and restores.

**Mac steps for the authorized host (not run here).**
1. In a clean worktree at the merged stable SHA, build desktop and CLI; record SHA-256 of the signed zip.
2. `custom-release.sh zip-sha BUNDLE.zip <recorded-sha256>`; unzip to a private directory.
3. `custom-release.sh plist-version <unzipped>/FilmCraft.app <upstream semantic version>`.
4. `custom-release.sh signature <unzipped>/FilmCraft.app`; the output must name the expected team.
5. `custom-release.sh backup /Applications/FilmCraft.app <immutable backup dir>` and keep its `.tree-sha256`.
6. Run the CLI smoke check from the staged bundle, then stop: do not open FilmCraft or any project.
7. Only with Greg's approval and with no replacement while `exclude-check` is non-empty, replace the
   bundle by hand; verify `tree-hash`; leave it unlaunched.
8. Rollback: `custom-release.sh restore <backup dir>/FilmCraft.app /Applications/FilmCraft.app`.

No install, launch, quit, restart, project access or settings change was performed in this run.
