# Branch, PR and commit naming

Adopted for Mad Mallard FilmCraft work under MAD-833. Applies to new branches, PRs and commits. Existing open branches and PRs keep their names; do not rename or force-push them to match.

## Branches

`<type>/<id>-<purpose>`

- **type** is one of `feat`, `fix`, `docs`, `test`, `chore`, `refactor`, `ci`, `sync`.
- **id** is the backlog or issue identifier when one exists, lower-case: `mm-edit-2`, `mad-827`. Omit it if there is none.
- **purpose** is a concise kebab-case description: `transcript-review`, `release-helper`.
- Examples: `feat/mm-edit-2-transcript-review`, `fix/mad-827-release-helper`.
- No agent-name prefixes (`alex/`, `codex/`, and similar). No date suffixes.

## PR titles

Conventional Commit style: `type(scope): summary`, concise, lower-case summary, no trailing full stop.

- Example: `feat(editor): review transcript suggestions`.
- Put the id in the PR body, not the title, unless the title already carries it.

## Commits

FilmCraft's root [AGENTS.md](../../AGENTS.md) rule still applies: the commit subject starts with the task id, for example `MM-EDIT-4: suggest transcript-driven B-roll`. Every commit needs a task id; if the work has none, get one before committing. MAD-833 asked for Conventional Commit subjects in commits too; that conflicts with the repo rule, and the repo rule wins until an RFC changes it.

- One task per commit.
- AI-authored commits end with the attribution line the environment requires.

## Pull requests

- Target the integration branch: `madmallard/stable` for FilmCraft. Upstream submissions follow the upstream contributing guide.
- Before starting, and again before opening a PR, search open and closed issues, PRs and recent commits on the integration branch for the same work. If it already exists, say so and stop.
- The description links the issue and the sprint in [SPRINTS.md](SPRINTS.md), and states scope, tests run (and those not run), risks, rollback and security impact.

## Record

Adoption is recorded in MAD-833. Other Mad Mallard projects adopt this in their own repositories by their own PRs.
