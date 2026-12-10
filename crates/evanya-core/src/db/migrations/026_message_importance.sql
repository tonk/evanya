-- The importance the sender gave a message (the Importance, X-Priority,
-- X-MSMail-Priority and Priority headers): 1 high, 0 normal, -1 low.
-- NULL is not known yet: mail stored before these headers were read, which
-- a sync reads again from the server where it can.
ALTER TABLE messages ADD COLUMN importance INTEGER;
