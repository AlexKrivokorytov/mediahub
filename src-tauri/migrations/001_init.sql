-- Genres (action, romance, horror, edit, comedy, ...)
CREATE TABLE IF NOT EXISTS genres (
    id   INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE
);

-- Anime/movie titles
CREATE TABLE IF NOT EXISTS titles (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL,
    description TEXT,
    poster_url  TEXT,
    mal_id      INTEGER,
    status      TEXT CHECK(status IN ('watching', 'completed', 'plan_to_watch')) DEFAULT 'plan_to_watch',
    created_at  TEXT DEFAULT (datetime('now'))
);

-- Many-to-many: title ↔ genre
CREATE TABLE IF NOT EXISTS title_genres (
    title_id  INTEGER REFERENCES titles(id) ON DELETE CASCADE,
    genre_id  INTEGER REFERENCES genres(id) ON DELETE CASCADE,
    PRIMARY KEY (title_id, genre_id)
);

-- Seasons of a title
CREATE TABLE IF NOT EXISTS seasons (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    title_id      INTEGER NOT NULL REFERENCES titles(id) ON DELETE CASCADE,
    season_number INTEGER NOT NULL,
    name          TEXT,
    UNIQUE(title_id, season_number)
);

-- Episodes (series) — belong to a season
CREATE TABLE IF NOT EXISTS episodes (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    season_id      INTEGER NOT NULL REFERENCES seasons(id) ON DELETE CASCADE,
    episode_number INTEGER NOT NULL,
    title          TEXT,
    file_path      TEXT NOT NULL,
    duration_sec   INTEGER,
    is_watched     INTEGER DEFAULT 0,
    UNIQUE(season_id, episode_number)
);

-- Short video edits (no seasons, standalone)
CREATE TABLE IF NOT EXISTS edits (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    name       TEXT NOT NULL,
    file_path  TEXT NOT NULL,
    genre_id   INTEGER REFERENCES genres(id),
    tags       TEXT,
    created_at TEXT DEFAULT (datetime('now'))
);

-- Watch history / progress
CREATE TABLE IF NOT EXISTS watch_history (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    episode_id  INTEGER REFERENCES episodes(id) ON DELETE CASCADE,
    watched_at  TEXT DEFAULT (datetime('now')),
    progress_sec INTEGER DEFAULT 0
);

-- Seed default genres
INSERT OR IGNORE INTO genres (name) VALUES
    ('action'), ('romance'), ('horror'), ('comedy'),
    ('thriller'), ('sci-fi'), ('fantasy'), ('slice of life'),
    ('edit'), ('amv');
