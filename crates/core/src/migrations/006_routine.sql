-- Weekly routine: time blocks that repeat every week. Blocks sharing a group_id are the
-- same block on several days (edited together), each with its own detail.
CREATE TABLE routine_blocks (
    id        INTEGER PRIMARY KEY,
    group_id  INTEGER NOT NULL,
    weekday   INTEGER NOT NULL,            -- 0 = Monday … 6 = Sunday
    start_min INTEGER NOT NULL,            -- minutes after midnight
    end_min   INTEGER NOT NULL,            -- up to 1440
    title     TEXT NOT NULL,
    detail    TEXT NOT NULL DEFAULT '',    -- what it's for on this day
    color     TEXT                         -- hex, NULL = theme accent
);
CREATE INDEX idx_routine_day ON routine_blocks(weekday, start_min);
