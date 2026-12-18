CREATE TABLE departures (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    traffic_date TEXT NOT NULL,
    train_number TEXT NOT NULL,
    from_sig TEXT NOT NULL,
    to_sig TEXT NOT NULL,
    scheduled TEXT NOT NULL,
    scheduled_arrival TEXT,
    estimated TEXT,
    actual TEXT,
    estimated_arrival TEXT,
    actual_arrival TEXT,
    canceled INTEGER NOT NULL DEFAULT 0,
    deviations TEXT NOT NULL DEFAULT '[]',
    outcome TEXT,
    outcome_delay_minutes INTEGER,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE (traffic_date, train_number)
);
CREATE INDEX idx_departures_day_dir ON departures (traffic_date, from_sig, to_sig, scheduled);
CREATE INDEX idx_departures_arrival ON departures (from_sig, to_sig, scheduled_arrival);

CREATE TABLE observations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    departure_id INTEGER NOT NULL REFERENCES departures (id),
    observed_at TEXT NOT NULL,
    estimated TEXT,
    actual TEXT,
    canceled INTEGER NOT NULL DEFAULT 0,
    deviation TEXT NOT NULL DEFAULT '[]'
);
CREATE INDEX idx_observations_dep ON observations (departure_id, id);

CREATE TABLE assessments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    departure_id INTEGER NOT NULL REFERENCES departures (id),
    assessed_at TEXT NOT NULL,
    score INTEGER,
    level TEXT NOT NULL,
    reasons TEXT NOT NULL DEFAULT '[]'
);
CREATE INDEX idx_assessments_dep ON assessments (departure_id, id);

CREATE TABLE train_messages (
    id TEXT PRIMARY KEY,
    header TEXT,
    text TEXT NOT NULL,
    start_time TEXT,
    end_time TEXT,
    affected TEXT NOT NULL DEFAULT ',',
    seen_at TEXT NOT NULL
);

CREATE TABLE collector_state (
    key TEXT PRIMARY KEY,
    value TEXT
);
