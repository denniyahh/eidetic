---
created: 2026-11-21T02:50:19.714Z
title: Doctor checks a fixed allowed_signers path, not gpg.ssh.allowedSignersFile
area: audit
severity: minor
files:
  - src/audit/mod.rs
---

## Problem

`ude doctor --host` reads `$XDG_CONFIG_HOME/git/allowed_signers` (src/audit/mod.rs, the allowed_signers check in `audit_host`), while git verifies SSH signatures against the file named by `gpg.ssh.allowedSignersFile`. On a machine whose config points elsewhere, doctor can pass or fail a file git never reads. Found by the phase 03 researcher (03-RESEARCH.md, Open Questions item 3) and left out of CLI-01, which hardens the parser, not the file location. Reasoned from the code, not reproduced.

## Solution

Read `gpg.ssh.allowedSignersFile` with `git config --global --type=path --get` (exit 1 = unset) and audit that file, falling back to today's path only when the key is unset; report which file was checked. Test: a config pointing at another file is audited (a malformed line there is Critical) with a control where the key is unset and today's path is used.
