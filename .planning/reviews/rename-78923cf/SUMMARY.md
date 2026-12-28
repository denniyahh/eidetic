# External review of Eidetic PR #18

Claude Fable 5.2 (claude, medium effort), GPT-6.3 Astra (codex, medium effort) and Gemini 4 Neon (agy, high effort) reviewed `feature/eidetic-rename` in four rounds on 2026-12-28. No lane was dropped. Each round used a new snapshot. The driving agent, Claude Opus 5.6, checked the findings against the source and wrote the fixes, so the claude lane is not an independent model family. The other two are.

| Round | Commit | Scope | Result |
|---|---|---|---|
| 1 | `78923cf` | Whole branch against `origin/develop` | Nine confirmed items, filed as #19 |
| 2 | `35af262` | Fixes for round 1 | Gaps in the fixes, fixed in `8cdd2ee` |
| 3 | `8cdd2ee` | Fixes for round 2 | One defect in a fix, fixed in `8a4047c` |
| 4 | `8a4047c57751396923c1da7f6f0b24704752b785` | Last fix, with the others as context | No blocking defect from any lane |

## Confirmed and fixed

- Round 1, reproduced with the built command: under ignore rules from before the rename, `.eidetic/state.json` and the new backups were not ignored. The state holds file contents. Saving now creates `.eidetic/.gitignore`, and the command and `doctor` name the missing backup rule.
- Round 1: a state moved by another command could be read as empty. Conflicting state files were reported only after the template store was opened. An old template directory could hide a new one. The project type reader followed links. Messages named files that were not in use. Section 3.3 had omissions, and tests did not cover old setups.
- Round 2: the new ignore file was private to one user and needed hard links. `doctor` hid the backup warning behind the state warning. The project type and file mode did not follow a moved state.
- Round 3: an interrupted write could leave an empty ignore file that later saves trusted.

## Disputed

- "An existing `.eidetic/.gitignore` without the rule exposes the state" (codex, blocking). No released or old version creates that file, so a user wrote it. It is kept, and `doctor` reports the missing rule when the old name is ignored.
- "An unreadable override counts as absent" (codex, blocking). Correct, but it was in the code before the rename. Filed as #20.

## Residual

- Without a flush to disk, a power loss just after the first save could leave an empty ignore file. The project does not flush any of its files.
- A state directory that is renamed by hand is not ignored until the next save. `doctor` reports it.
- The fallbacks for a state that moves during a read of the project type or file mode have no test of their own. Neither has the interrupted write, nor the use of an installed old template directory.
- Two commands that save one project at the same time are still last-writer-wins, and managed files are committed before the state. Both were so before the rename.
- `ude` and `eidetic` do not share a push lock. Section 3.3 says not to run both.
- No date is set for ending support of the old names.
