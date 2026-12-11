-- Phase 21: kanji schedules, synced so kanji progress matches on every device.
--
-- One SM-2 card per kanji, like card_reviews for words but keyed by the kanji
-- itself and not tied to a word: a kanji keeps its schedule when the words
-- using it are deleted. Whichever card was reviewed later wins.

CREATE TABLE kanji_reviews (
    user_id          UUID NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    kanji            TEXT NOT NULL,
    interval         INT NOT NULL DEFAULT 0,
    ease             DOUBLE PRECISION NOT NULL DEFAULT 2.5,
    repetitions      INT NOT NULL DEFAULT 0,
    lapses           INT NOT NULL DEFAULT 0,
    due_at           BIGINT NOT NULL DEFAULT 0,
    last_reviewed_at BIGINT,
    change_seq       BIGINT NOT NULL DEFAULT nextval('change_seq'),
    PRIMARY KEY (user_id, kanji)
);
CREATE INDEX kanji_reviews_user_seq ON kanji_reviews (user_id, change_seq);
