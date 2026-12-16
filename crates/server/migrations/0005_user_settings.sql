-- Phase 39: settings that follow you between devices (furigana, round
-- length, goals and so on; see sabi_core::settings::SharedSettings).
--
-- One copy per user, kept as the JSON the app sent, so settings a newer
-- version of the app adds are passed on to other devices unchanged.
-- Whichever copy was changed later wins; on a tie the stored one stays.

CREATE TABLE user_settings (
    user_id    UUID PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    settings   TEXT NOT NULL,
    updated_at BIGINT NOT NULL,
    change_seq BIGINT NOT NULL DEFAULT nextval('change_seq')
);
