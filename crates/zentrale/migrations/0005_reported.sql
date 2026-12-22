-- Was die Zentrale schon gemeldet hat, damit es auch nach einem Neustart nicht noch einmal in den
-- Verlauf und an den Webhook geht.

-- Die gemeldeten Fehler, die das Gerät noch hat, als JSON-Liste von Texten (activity.rs).
ALTER TABLE devices ADD COLUMN apply_errors TEXT NOT NULL DEFAULT '[]';
