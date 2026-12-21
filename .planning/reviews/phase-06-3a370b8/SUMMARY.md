# Eidetic Phase 06 external plan review

Reviewed commit `3a370b8c8287fe4c51d86341030a1f68ea4a8b34`.

- **agy** ran Gemini 4 Neon High at high effort. The review completed.
- **DeepSeek** ran DeepSeek Flash through Pi and LiteLLM. The first response hit its output limit. The retry completed with the same documents and a shorter response budget.
- [auto] Reviewed the three plans, phase context, and validation strategy because they contain the requested changes and the decisions needed to evaluate them. Both completed responses exited zero and included the completion marker. All five snapshot files still matched the commit after review.

## Fix before execution

1. **06-02 Task 2 may begin with a passing test.** agy flagged that Task 1 already calls for resolving intent and rendering the whole target report in both formats. Task 2 then asserts those same outputs and requires an assertion-level RED result. Reserve a specific observable behavior for Task 2 or move its assertions into Task 1. In 06-03, state where impact rows first appear so the second task has a clear RED assertion. [Target tasks and gate](../../phases/06-profiles-and-targets/06-02-PLAN.md#L60) · [Preview tasks](../../phases/06-profiles-and-targets/06-03-PLAN.md#L68)
2. **Preview can present a proposal that would create an inheritance cycle.** agy flagged that the plan validates the declared graph and then selects children without checking whether the proposed parent is one of those children or descends from one. A minimal graph control started acyclic, became cyclic after the descendant proposal, and stayed acyclic with an unrelated replacement. Define how the read-only preview reports a cyclic proposal and what it returns when the two revisions are equal. [Catalog validation](../../phases/06-profiles-and-targets/06-01-PLAN.md#L85) · [Preview selection](../../phases/06-profiles-and-targets/06-03-PLAN.md#L68)
3. **Define the JSON contract before asserting exact outputs.** agy found inconsistent or incomplete field descriptions. Specify the `RevisionRef` and `LocalEntry` input shapes, permitted `state` values for resolved entries, and how the preview represents removal, omission, and conflict. Both reviewers flagged transitive impact rows. Carry the downstream-review status explicitly and make clear that a direct child's candidate applies to that child only. Add controls for invalid operation and value combinations and for inherited omission provenance. [Resolve contract](../../phases/06-profiles-and-targets/06-01-PLAN.md#L61) · [Preview contract](../../phases/06-profiles-and-targets/06-03-PLAN.md#L59) · [Impact behavior](../../phases/06-profiles-and-targets/06-03-PLAN.md#L83)

## Validation gaps

- **History and ordering.** Both reviewers identified a gap in the preview test. Preview JSON omits history, so byte equality after permutation cannot establish chronological preservation. Assert the declared sequence through `ude profiles target` and preserve that order while varying unordered arrays. The target report test already checks declared order. Specify the history field's optionality and whether repeated revision pins are valid. State the sort keys for unordered entries and children. [Existing target history assertion](../../phases/06-profiles-and-targets/06-02-PLAN.md#L60) · [Preview report and permutation check](../../phases/06-profiles-and-targets/06-03-PLAN.md#L59)
- **Input and diagnostics.** agy verified gaps in the planned checks for token bounds, wrong JSON value types, invalid target kinds, and separate duplicate revision and entry cases. Add focused controls for these boundaries and exercise the stable diagnostic with empty stdout in JSON mode. The directory fixture checks one non-regular input class. Cover any additional host input classes the implementation claims to reject promptly. [Input controls](../../phases/06-profiles-and-targets/06-01-PLAN.md#L69) · [Target controls](../../phases/06-profiles-and-targets/06-02-PLAN.md#L60)
- **Wave verification.** agy identified that the validation strategy calls for the full suite after every wave. The first two plans' verification sections list focused tests and formatting. Carry the existing full-suite gate into each plan so executors see it. [Validation strategy](../../phases/06-profiles-and-targets/06-VALIDATION.md#L22) · [Wave 1 verification](../../phases/06-profiles-and-targets/06-01-PLAN.md#L115) · [Wave 2 verification](../../phases/06-profiles-and-targets/06-02-PLAN.md#L104)

## Disputed or unverified findings

- DeepSeek proposed a clone ID and clone-specific update rules. Phase 06 already plans an independent container with unchanged intent and explicitly defers clone resolution. Tighten the fixture by giving it the same starting intent and asserting its unchanged output through the target CLI. A clone ID or a clone operation would expand phase scope. [Phase boundary](../../phases/06-profiles-and-targets/06-CONTEXT.md#L51) · [A7 fixture](../../phases/06-profiles-and-targets/06-03-PLAN.md#L82)
- agy's Serde concern depends on decoder implementation. The observed issue is an undefined wire contract. The potential library-root change does not apply to this checkout, which has `src/main.rs` and no `src/lib.rs`. The effects of a future schema change and unresolved GSD prohibitions on phase close were unverified. The plan already describes the limits of credential-material checks. [Input contract](../../phases/06-profiles-and-targets/06-01-PLAN.md#L61) · [Credential-material scope](../../phases/06-profiles-and-targets/06-01-PLAN.md#L34)

No Phase 06 Rust feature tests were run. The findings concern the plans and their verification criteria.

## Fix round

The three revised plans address the task sequencing, cycle handling, JSON contract, history evidence, input diagnostics, and per-wave gates. The revision keeps A7 inside the phase's read-only scope. The independent container now shares the VM's starting intent and has explicit before-and-after target-report assertions. Phase 06 still defers clone operations, schema versioning, and the broader credential-enforcement contract.

The plan checks validate the revised instructions. Runtime acceptance remains pending implementation.
