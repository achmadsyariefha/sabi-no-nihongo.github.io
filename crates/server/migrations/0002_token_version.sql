-- Phase 7: ending sessions.
--
-- Every access token carries the user's token_version. Changing the password
-- or signing out everywhere adds 1, so every token issued before stops
-- working. Tokens from before this column existed count as version 0.

ALTER TABLE users ADD COLUMN token_version INT NOT NULL DEFAULT 0;
