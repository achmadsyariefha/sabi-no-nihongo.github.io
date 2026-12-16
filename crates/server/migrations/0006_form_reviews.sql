-- Phase 42: word form review cards, synced like kanji cards.
--
-- One SM-2 card per word and form you missed in a quiz, keyed by
-- "<word id>/<form id>". Not tied to daily_entries: the app drops cards of
-- deleted words. Whichever card was reviewed later wins.

CREATE TABLE form_reviews (
    user_id          UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    card             TEXT NOT NULL,
    interval         INT NOT NULL DEFAULT 0,
    ease             DOUBLE PRECISION NOT NULL DEFAULT 2.5,
    repetitions      INT NOT NULL DEFAULT 0,
    lapses           INT NOT NULL DEFAULT 0,
    due_at           BIGINT NOT NULL DEFAULT 0,
    last_reviewed_at BIGINT,
    change_seq       BIGINT NOT NULL DEFAULT nextval('change_seq'),
    PRIMARY KEY (user_id, card)
);
CREATE INDEX form_reviews_user_seq ON form_reviews (user_id, change_seq);
