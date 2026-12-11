-- Phase 11: review answers, synced so "Your progress" matches on every device.
--
-- Answers are only added. One is known by its time (ms) and word, so an answer
-- sent twice is stored once. Only the newest 5,000 per user are kept, like in
-- the browser. Answers stay when their word is deleted, as they do locally.

CREATE TABLE review_history (
    user_id    UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    at         BIGINT NOT NULL,
    entry_id   TEXT NOT NULL,
    correct    BOOLEAN NOT NULL,
    mode       TEXT NOT NULL,
    change_seq BIGINT NOT NULL DEFAULT nextval('change_seq'),
    PRIMARY KEY (user_id, at, entry_id)
);
CREATE INDEX review_history_user_seq ON review_history (user_id, change_seq);
