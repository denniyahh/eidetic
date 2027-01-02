# Memory Recall (MemPalace)

_Wing: eidetic · Mode: augment · Transport: MCP_

Check each item against the current code before relying on it.

## Prior decisions
- Scope evidence uses device, inode and available birth identity from the opened directory. D-22 now relaxes the device part at comparison time only. — `drawer_eidetic_planning_49317d62d47a96cc4a96ccd9` (09-04-PLAN)
- Incomplete scopes leave earlier references in place and never prove absence. — `drawer_eidetic_decisions_42dde958bd2ada29db5f997d` (09-CONTEXT)

## Patterns
- Stage and sync the catalog before installing a body. — `drawer_eidetic_milestones_bddf6ea49361a9eac4a0ee6e` (09-LEARNINGS)
- Bind a preview token to the full validated input, recompute it on confirm, and refuse a stale one. — `drawer_eidetic_planning_2cf6d0baa4918202a90667fa` (10-07-PLAN)
- The user-services scan drops transient units and replaces instances with their template. — `drawer_eidetic_planning_a3ea9608d37f991ee53080fe` (08-07-PLAN)

## Surprises / gotchas
- A Cargo run whose filter matches no test still exits 0. Check the test count too. — `drawer_eidetic_milestones_dd4540c67ff164c41ed2215e` (07-LEARNINGS)
- An interrupted save can leave a body that no catalog lists. Readers ignore it. — `drawer_eidetic_milestones_2ca5e9cad4a9055977907d93` (09-03-SUMMARY)
