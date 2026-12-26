# Sicherheit

Sicherheitslücken bitte nicht öffentlich als Issue melden, sondern über „Security → Report a vulnerability“ im GitHub-Repository.

## Schutzmaßnahmen

* Login-Pflicht, erzwungener Wechsel des Standardpassworts, PBKDF2-HMAC-SHA256 mit 600 000 Runden, Login-Bremse.
* Cookies `HttpOnly`, `SameSite=Strict`, bei HTTPS `Secure`; Herkunftsprüfung bei schreibenden Anfragen; CSP ohne Inline-Code.
* Geöffnet werden nur Dateien aus dem eingebauten Testkatalog, geprüft per SHA-256. Keine Pfade oder Adressen aus Anfragen.
* Der StreamAnalyzer läuft je Testfall als eigener Prozess mit leerer Umgebung, Zeit- und Speichergrenze.
* Container ohne Shell und Root-Rechte, lauffähig mit schreibgeschütztem Dateisystem.
