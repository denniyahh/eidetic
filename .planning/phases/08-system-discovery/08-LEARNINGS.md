---
phase: 08
phase_name: "System discovery"
project: "Eidetic"
generated: "2026-12-25"
counts:
  decisions: 3
  lessons: 4
  patterns: 3
  surprises: 3
missing_artifacts: []
---

# Phase 08 Learnings

## Decisions

### Print a scan and save nothing

`ude scan` is a read-only command that prints text or JSON. It exits 0 when it produced a report, and the report names each part that failed.

**Rationale:** Discovery works without setup, and one failed collector leaves the other results usable.

**Source:** [08-CONTEXT.md](08-CONTEXT.md) (D-01, D-07)

### Report an undeclared scope as failed

A scope that no collector declared is failed, so every row has one of the defined statuses.

**Rationale:** A gap in the program must not look like an empty machine.

**Source:** [08-01-SUMMARY.md](08-01-SUMMARY.md)

### Keep coverage out of the digest

The digest covers items and not coverage. The specification says that it is only comparable between scans with equal coverage.

**Rationale:** Phase 09 needs this limit when it compares saved scans.

**Source:** [08-10-SUMMARY.md](08-10-SUMMARY.md)

## Lessons

### Do not loosen a test to fit a fix

A fix accepted every rpm exit code, and an existing test case was changed to allow it. A failed call could then look complete. The second external review found it.

**Context:** When a fix breaks an existing test, first show that the old expectation was wrong.

**Source:** [External review](../../reviews/phase-08-4d17ad5/SUMMARY.md)

### Check the real format of a provider before comparing its records

Replacements were first compared by count, because the form of an entry was not known. The upstream source shows the package name in each entry, so they are now compared by name.

**Context:** Counts can agree while the packages differ.

**Source:** [External review](../../reviews/phase-08-4d17ad5/SUMMARY.md)

### Review the fixes of a review

Internal review and verification had passed before the external review confirmed 15 items. Its second round found defects in the fixes for the first.

**Context:** Fixes made late get the least scrutiny.

**Source:** [External review](../../reviews/phase-08-4d17ad5/SUMMARY.md)

### Record host evidence with its commit

Verification stayed open because the recorded host check was older than the last change to the collectors. A repeat had been run but not recorded.

**Context:** Write down the commit, time and result of a manual check when it runs.

**Source:** [08-UAT.md](08-UAT.md)

## Patterns

### Read the disk before a tool that can hide a failure

Compare what the tool lists with what is on disk.

**When to use:** A provider exits 0 and prints nothing when it cannot read its data.

**Source:** [08-06-SUMMARY.md](08-06-SUMMARY.md)

### Make the fault matrix demand each collector

A new collector fails `isolation_matrix_is_complete` until it has an entry for every kind of fault.

**When to use:** Independent parts must not affect each other, and more parts will follow.

**Source:** [08-08-SUMMARY.md](08-08-SUMMARY.md)

### Test the specification against the registry

A new collector, reason, list entry or report key fails `specification_lists_what_the_scan_reads` until section 2.4 names it.

**When to use:** The documentation is a promise about what is read.

**Source:** [08-10-SUMMARY.md](08-10-SUMMARY.md)

## Surprises

### rpm uses its exit code as a count

`rpm -q` exits with the number of unknown names, up to 254.

**Impact:** The exit code must be compared with the output, not with a list of accepted codes.

**Source:** [External review](../../reviews/phase-08-4d17ad5/SUMMARY.md)

### A secret check can match an ordinary path

A project path with mixed case and digits can be withheld as a possible secret.

**Impact:** The row is partial and the project is missing. Tracked in #17.

**Source:** [External review](../../reviews/phase-08-4d17ad5/SUMMARY.md)

### A full report is too long for a person to check

The operator asked for a scan of the report in place of reading it.

**Impact:** gitleaks and searches covered privacy. Whether every listed item is correct was not checked by a person.

**Source:** [08-UAT.md](08-UAT.md)
