# Sicherheit

## Sicherheitslücke melden

Bitte **nicht** als öffentliches Issue. Ist im Repository „Security → Report a vulnerability“ sichtbar, diesen Weg nutzen, sonst den Inhaber des Repositorys direkt ansprechen. Hilfreich sind Version, Schritte zum Nachstellen und mögliche Folgen. Keine Passwörter, Schlüssel oder fremden Daten mitschicken.

Korrekturen gibt es nur für die neueste Version.

## Was geschützt wird

StreamTest öffnet Mediendateien, von denen ein Teil absichtlich fehlerhaft ist, mit einem Programm, das selbst getestet wird. Ein Absturz dort ist zu erwarten und darf die App nicht treffen. Vorgesehen ist der Betrieb auf dem eigenen Rechner oder in einem vertrauenswürdigen Netz, **nicht** offen im Internet.

## Schutzmaßnahmen

| Bereich | Maßnahme |
|---|---|
| Anmeldung | Pflicht für alle Testdaten und Aktionen. Der Wechsel des Standardpassworts wird erzwungen, vorher ist nichts anderes möglich |
| Passwörter | PBKDF2-HMAC-SHA256, 600 000 Runden, eigener Salt, Vergleich in konstanter Zeit; mindestens 8 Zeichen |
| Login-Bremse | nach 10 Fehlversuchen 60 s Sperre je Benutzername |
| Sitzungen | 256 Bit Zufall, im Speicher nur als SHA-256; Ende nach 8 h Leerlauf oder 7 Tagen; Passwortwechsel beendet die anderen Sitzungen |
| Cookie | `HttpOnly`, `SameSite=Strict`, bei HTTPS `Secure` |
| Browser | CSP ohne Inline-Code und fremde Quellen, `nosniff`, `X-Frame-Options`, Herkunftsprüfung bei schreibenden Anfragen |
| Eingaben | höchstens 16 KiB je Anfrage. Geöffnet werden nur Dateien aus dem eingebauten Katalog, nie Pfade oder Adressen aus Anfragen |
| Testdateien | SHA-256-Prüfung vor jedem Test; veränderte Dateien werden nicht geöffnet |
| Prüfling | eigener Prozess je Testfall, leere Umgebung, höchstens 2 GiB Adressraum, Zeitgrenze, begrenzte Ausgabe |
| CSV | Schutz vor Formeln in Tabellenprogrammen |
| Dateien in `/data` | atomar geschrieben, Rechte `0600` |
| Container | Benutzer 10001, keine Shell, kein Paketmanager; läuft mit schreibgeschütztem Dateisystem und ohne Linux-Capabilities |
| Lieferkette | `Cargo.lock` verbindlich, FFmpeg auf einen Commit festgelegt, `cargo audit` bei jedem Push und wöchentlich, Dependabot |

## Bekannte Grenzen

* **Standardpasswort:** Bis zur ersten Anmeldung kann sich jeder mit Zugriff auf den Port als `admin` anmelden und das Passwort setzen. Deshalb zuerst nur an `127.0.0.1` binden.
* **Keine Trennung vom App-Prozess:** Der Prüfling läuft als derselbe Benutzer im selben Container. Eine ausgenutzte Lücke in einem Decoder könnte `/data` lesen, auch Passwort-Hash und TLS-Schlüssel. Nur die Dateien der Sammlung verwenden; der Container sollte sonst nichts Wertvolles sehen.
* **Login-Bremse** zählt je Benutzername, nicht je Adresse. Wer den Port erreicht, kann `admin` aussperren oder mit vielen Anmeldungen Rechenzeit binden.
* **Weitergeleitete Kopfzeilen** (`X-Forwarded-Prefix`, `-Proto`, `-Host`) werden ohne Prüfung des Absenders übernommen. Hinter einem Proxy darf der Port nicht zusätzlich direkt erreichbar sein, und der Proxy muss diese Kopfzeilen selbst setzen.
* **Ohne Anmeldung abrufbar:** Startseite, `/static/`, `/health` und `/api/auth/status` (nennt die Version).
* **Selbstsigniertes Zertifikat:** Es schützt nicht vor einem Angreifer, der sich dazwischenschaltet, solange der Browser es nicht kennt. Es läuft praktisch nicht ab (Jahr 4096).
* **Ein Konto:** Es gibt nur `admin`, keine Rollen, keine Benutzerverwaltung und keinen zweiten Faktor.
* **Sicherungskopie:** `auth.bak` enthält den vorherigen Passwort-Hash.
* **Bau:** Die CI holt den StreamAnalyzer vom aktuellen Stand seines Hauptzweigs und bindet GitHub-Actions über Versionsnamen statt Commits ein.

## Checkliste für den Betrieb

- [ ] Beim ersten Start an `127.0.0.1` binden und das Passwort setzen, erst danach im Netz freigeben.
- [ ] Mit `--read-only --cap-drop ALL --security-opt no-new-privileges --memory 512m --pids-limit 512` starten.
- [ ] Testsammlung nur lesend einbinden (`:ro`). Kein Docker-Socket, keine weiteren Ordner.
- [ ] Im Netz ein eigenes Zertifikat verwenden (`TLS_CERT`, `TLS_KEY`) oder einen Reverse Proxy mit HTTPS.
- [ ] `TLS_MODE=off` nur, wenn ein Proxy davor HTTPS übernimmt und der Port sonst nicht erreichbar ist.
- [ ] Port per Firewall auf die nötigen Rechner beschränken, nie ins Internet weiterleiten.
- [ ] `/data` und Sicherungen davon vertraulich behandeln (Passwort-Hash, TLS-Schlüssel).
- [ ] Prüfsumme des Pakets vor dem Laden vergleichen: `cd dist && sha256sum -c SHA256SUMS`.

## Vor einer Veröffentlichung des Repositorys

* Der Git-Verlauf (0.1.0 und 0.2.0) enthält zwei Testdateien mit ungeklärter Lizenz. Verlauf vorher bereinigen, siehe [Testdaten](docs/testdaten.md#lizenzstatus).
* Als vertraulich gekennzeichnete Herstellerunterlagen gehören nicht ins Repository, auch nicht in Auszügen. Vor der Veröffentlichung die Angaben zum Align Controller mit den Vorgaben von NETGEAR abgleichen.
* Danach unter „Settings → Code security“ die private Meldung von Sicherheitslücken und Secret Scanning einschalten.
