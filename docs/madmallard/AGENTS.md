# Fork-specific agent coordination

Read root AGENTS.md first; these instructions supplement, not replace, upstream standards. Work in Chat and authorized connected Mac tooling. Roles are responsibilities, not evidence that autonomous agents are provisioned.

| Role | Ownership | Trigger |
|---|---|---|
| Coordinator | Backlog, dependency decisions, scope and PR handoff | Each development session |
| Upstream integrator | Dedicated sync worktree and upstream contribution worktree | Existing hourly maintenance task; daily fetch minimum |
| Creator engineer | One claimed feature branch per backlog item | Interactive development or authorized scheduled agent |
| QA / release | Independent validation, CI triage, stable build and safe local install | Validated merge / maintenance run |
| Video editor | Authorized episode files only; no source-code edits or installs | Separate episode task |

Start with two development lanes (integrator and feature engineer); coordinator and release checks may be duties rather than extra scheduled agents. Keep editing separate. Do not create duplicate automations or multiple writers on one checkout. Use distinct worktrees/branches; inspect git status and running jobs; claim a task in PR/branch and release ownership on handoff. Coordinate a single low-priority local build lane, cap jobs while editing, use separate target directories if concurrent builds are unavoidable and resources permit. Never change a live editing project in a development session. Only edit authorized episode copies in editing lane; respect unsaved changes. CLI compatibility is part of release checks. No shared target overwrite while editing commands are using binaries.

Workflow: choose highest ready backlog item; check upstream equivalents and existing PRs; implement minimal slice; format/test; push draft if validation incomplete; address CI; respect protections; update backlog and release ledger; proceed to next ready item. Record exact SHA, PR, tests executed, failures, blockers and next owner. Do not claim progress for planning or running tests alone. Never use paid resources or publish media without authorization. If Mac is unavailable or a checkout/build is owned, defer that operation and choose independent safe work.

Keep root upstream documentation intact. Add fork-specific planning changes here, link from README, and use verified technology/status badges only; do not claim upstream CI as fork CI. Follow root contribution/security and translation rules.
