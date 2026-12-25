# External review of Eidetic PR #14

Gemini 4 Neon (agy, high effort) and DeepSeek Flash (pi, high effort) reviewed `feature/phase-08-code` against `origin/develop` in three rounds on 2026-12-25. Each reviewer worked in its own snapshot and changed no tracked source or test file. The driving agent checked each finding against the source, upstream rpm-ostree or the host.

| Round | Commit | Result |
|---|---|---|
| 1 | `8a2f110` | 15 confirmed items, filed as #16 and fixed |
| 2 | `c0799d6` | Defects in the round 1 fixes, fixed in `4d17ad5` |
| 3 | `4d17ad50c02168010e29a943e6130096832f862b` | No confirmed blocking defect |

## Confirmed and fixed

- Round 1: broken parent links, rpm exit codes, names with an architecture, unexplained remote replacements, casks without a version, aliases, taps, slots of local packages, rpm failure reasons, an unresolvable home, paths as origins, manager data outside the home, Flatpak installations without a repository, documentation test keys and the entry limit wording.
- Round 2, caused by the round 1 fixes: accepting every rpm exit code could turn a failed call into a false `complete`, and an existing test had been loosened to allow it. The exit code must now match the number of unknown names, up to 254, and the test case is back.
- Round 2: applied remote replacements were compared by count. They are now compared by source and package name.
- Round 2: a receipt without a tap was ignored, and a file was accepted as a home by the projects collector.

## Disputed in round 3

DeepSeek called one finding blocking. It and the related suspicions do not hold:

- "The new package name is compared, not the old one." Upstream `check_goal_solution` stops with an error unless both packages have the same name.
- "Requests with a version or architecture become partial" (both reviewers). Upstream supports only package names in remote replacement requests.
- "Cask receipts are at a deeper level." On the test host, all casks keep the receipt directly in `.metadata`, and none is deeper.
- "rpm may write unknown names to stderr." The rpm on the test host writes them to stdout.

## Residual

- An ordinary project path with mixed case and digits can be withheld as a possible secret. The row is then `partial` with `identifier-withheld`. Reproduced.
- No test covers a home directory behind a broken link. Both reviewers traced the behaviour as correct.
- An rpm answer about a name that was not asked for counts toward the expected exit code. Real rpm repeats only its arguments.
- When rpm fails and also writes invalid text, the reason is `malformed-output` and not `provider-error`. The row is `partial` either way.
- The known limits in the pull request still apply.
