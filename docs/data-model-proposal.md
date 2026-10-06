# Proposed Data Model & Query Contract

This proposal outlines the storage schemas and query contracts for `eidetic` to fulfill its dual mandate.

---

## 1. Storage Schema: SQLite Event Ledger

### Table: `snapshots`
Captures raw points in time when system audits occurred.
```sql
CREATE TABLE snapshots (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp DATETIME DEFAULT CURRENT_TIMESTAMP,
    trigger_type TEXT NOT NULL,       -- 'timer', 'manual', 'boot', 'hook'
    host_os TEXT NOT NULL,           -- 'aurora', 'kinoite', 'darwin'
    status TEXT NOT NULL,            -- 'clean', 'drift_detected'
    metadata_json TEXT               -- image version, commit checksum, etc.
);
```

### Table: `events`
Captures discrete, semantic customization deltas.
```sql
CREATE TABLE events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    snapshot_id INTEGER REFERENCES snapshots(id),
    timestamp DATETIME DEFAULT CURRENT_TIMESTAMP,
    subsystem TEXT NOT NULL,         -- 'rpm-ostree', 'flatpak', 'brew', 'systemd-user', 'systemd-system', 'filesystem'
    action TEXT NOT NULL,            -- 'added', 'removed', 'modified', 'retired'
    entity_name TEXT NOT NULL,       -- package name, unit name, directory path
    previous_state TEXT,             -- previous version/status
    current_state TEXT,              -- new version/status
    details_json TEXT                -- extra attributes (e.g., unit description, flatpak origin)
);

CREATE INDEX idx_events_subsystem ON events(subsystem);
CREATE INDEX idx_events_timestamp ON events(timestamp);
CREATE INDEX idx_events_action ON events(action);
```

### Table: `monitored_paths`
Defines root directory scopes and ignore patterns for filesystem tracking.
```sql
CREATE TABLE monitored_paths (
    path TEXT PRIMARY KEY,
    description TEXT,
    recursive BOOLEAN DEFAULT 1,
    exclude_patterns TEXT            -- comma-separated globs (e.g., '*/.git/*,*/node_modules/*,*/target/*')
);
```

---

## 2. Querying Contracts

### For AI Agents
Agents can issue targeted queries to understand system customizations with minimal token consumption:
```bash
# Query recent additions in the last 7 days
sqlite3 -json ./data/eidetic.db "
  SELECT timestamp, subsystem, action, entity_name, current_state 
  FROM events 
  WHERE timestamp >= datetime('now', '-7 days')
  ORDER BY timestamp DESC;
"

# Query the lifecycle of a specific package or unit
sqlite3 -json ./data/eidetic.db "
  SELECT timestamp, action, entity_name, details_json
  FROM events
  WHERE entity_name LIKE '%bitwarden%'
  ORDER BY timestamp ASC;
"
```

### For Humans (Git Markdown View)
The ledger automatically generates and updates Git-tracked Markdown summaries:
* `ledger/LATEST.md`: Current declared inventory (layered packages, flatpaks, enabled units, tracked roots).
* `ledger/CHANGELOG.md`: Chronological changelog grouped by week/month of all system alterations.
