# Repository Instructions & AI Agent Rules

## 1. Branching & PR Rules
* **Integration Target**: Pull Requests target the repository's integration branch.

## 2. Environment & Tooling
* **Local Instructions**: When `.agents/AGENTS.local.md` exists, read it as well and follow it alongside this file.
* **Tool Manager**: Use `mise` for toolchains and task management.
* **Verification (MANDATORY)**: Run `mise run check` before requesting review or opening a PR. During the edit loop, run narrower test commands for the code you changed.
* **Branch & Worktree Setup Helper**: Use `mise run start:wt <type> <issue-number> <slug>` (e.g. `mise run start:wt fix 123 short-slug`) to create task worktrees based on `$GSD_PUBLISH_BASE_REF` (default `origin/main`), populated with the workflow tooling.

## 3. Worktree-Safe Contribution Flow
* **Sync, then isolate**: Update this primary checkout first. For AI-assisted work, create the task branch in a separate worktree via `mise run start:wt <type> <issue-number> <slug>`.
* **Validation**: Run `mise run check` from the task worktree before requesting review or opening a PR. Use narrower test commands during the edit loop.
* **Publishing**: Push task branches to `origin`; open the PR only after the approved issue and the required test evidence are ready.
* **Local state**: Never stage `.local/`; it is intentionally locally ignored and can contain machine-specific GitHub state.

### Contribution Boundary Automation

The `start:wt` helper bases contribution branches on `$GSD_PUBLISH_BASE_REF` (default
`origin/main`); do not branch a contribution from a personal workspace branch, whose private
commits would otherwise enter the PR ancestry. The helper then injects the workflow tooling into
the new worktree and installs a worktree-local hook path, preserving the repository hooks while
adding the publish checks.

The pre-push hook rejects any committed path under `.agents/`, `.planning/`, or `scratch/`, plus
`mise.toml`, when compared with `$GSD_PUBLISH_BASE_REF`. These files are development capabilities
and planning state, not contribution files. Do not bypass the hook with `--no-verify`.

Before pushing, inspect the exact PR surface with:

```bash
git diff --name-only "${GSD_PUBLISH_BASE_REF:-origin/main}...HEAD"
git diff --check "${GSD_PUBLISH_BASE_REF:-origin/main}...HEAD"
```

If a private customization needs to change during development, edit it in the injected worktree
but stage only the intended contribution files. The helper's publish guard is the final safety net,
not a substitute for reviewing the staged diff.

## 4. PR & Contribution Formatting (CRITICAL)
* **PR Title Format**: Must strictly follow `type(#<issue>): short summary` (e.g. `fix(#123): branch protection checks`). Do not use brackets like `[fix]`.
* **CI Verification Rules**:
  * Query CI status with `gh pr checks <PR_NUMBER>`.
  * NEVER post a comment to maintainers stating that a PR is ready for review until ALL CI checks have completed successfully (100% green).
