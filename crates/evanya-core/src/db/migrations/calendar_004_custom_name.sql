-- A name the user gave a calendar. Discovery keeps rewriting display_name
-- from the provider, so the user's own name lives apart from it and wins
-- wherever the calendar is shown. NULL (or empty) shows the provider's name.
ALTER TABLE calendars ADD COLUMN custom_name TEXT;
