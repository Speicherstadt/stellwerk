-- Die Fehler aus dem letzten `applied` des Geräts als JSON-Liste von Texten: Nur was dort noch
-- nicht steht, kommt in den Verlauf und an den Webhook, auch nach einem Neustart der Zentrale.
ALTER TABLE devices ADD COLUMN apply_errors TEXT NOT NULL DEFAULT '[]';
