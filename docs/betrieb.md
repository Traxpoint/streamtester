# Betrieb

[Zurück zur Übersicht](../README.md#dokumentation) · Startbefehl: [Schnellstart](../README.md#schnellstart) · Absicherung: [Checkliste](../SECURITY.md#checkliste-für-den-betrieb)

## Einstellungen

Als Umgebungsvariable (`docker run -e NAME=wert`):

| Name | Standard | Bedeutung |
|---|---|---|
| `PORT` | `8080` | Port im Container, auf allen Adressen des Containers |
| `TLS_MODE` | leer | `off` schaltet HTTPS ab. Leer: HTTPS an, mit gesetzter `APP_ID` aus |
| `TLS_CERT`, `TLS_KEY` | leer | eigenes Zertifikat und Schlüssel (PEM); beide angeben |
| `BASE_PATH` | leer | Pfad hinter einem Reverse Proxy, z. B. `/streamtest`. Leer: `/apps/<APP_NAME>`, wenn `APP_NAME` gesetzt ist |
| `TEST_TIMEOUT` | `30` | Höchstdauer je Aufruf des Prüflings in Sekunden (1 bis 600) |
| `TEST_JOBS` | `2` | gleichzeitige Prüfungen (1 bis 16) |
| `RUST_LOG` | `info` | Umfang der Meldungen, z. B. `warn` oder `debug` |

Im Image fest gesetzt und nur für Sonderfälle: `DATA_DIR`, `TEST_DIRS`, `ANALYZER`, `ANALYZER_INFO`, `ANALYZER_LD_LIBRARY_PATH`.

## Verzeichnisse

| Pfad | Zugriff | Inhalt |
|---|---|---|
| `/data` | schreiben | `auth.json` (Benutzer), `laeufe/` (letzte 50 Läufe), `tls/` (erzeugtes Zertifikat) |
| `/testdaten` | nur lesen | Ordner `AV-Testdateien` |

Der Container läuft als Benutzer 10001. Bei einem eigenen Ordner statt eines Docker-Volumes braucht dieser Benutzer Schreibrecht auf `/data`.

## Im Netz freigeben

Erst das Passwort setzen, dann den Container mit eigenem Zertifikat neu anlegen. Beide Dateien müssen für Benutzer 10001 lesbar sein:

```bash
docker rm -f streamtest
docker run -d --name streamtest --restart unless-stopped \
  --read-only --cap-drop ALL --security-opt no-new-privileges \
  --memory 512m --pids-limit 512 -p 8080:8080 \
  -v streamtest-data:/data -v "$PWD/AV-Testdateien:/testdaten:ro" \
  -v /pfad/zu/zertifikaten:/zertifikate:ro \
  -e TLS_CERT=/zertifikate/server.crt -e TLS_KEY=/zertifikate/server.key streamtest:0.2.3
```

### Reverse Proxy

Der Proxy übernimmt HTTPS, StreamTest läuft mit `TLS_MODE=off` und ist nur für den Proxy erreichbar. Er muss `X-Forwarded-Proto: https` und `X-Forwarded-Host` selbst setzen und Werte des Clients überschreiben. Bei einem Unterpfad `BASE_PATH` setzen; der Proxy darf den Pfad mitschicken oder entfernen.

## NETGEAR Align Controller

Das Image ist für den Betrieb als App vorbereitet (`app.json`): linux/amd64, ohne Root-Rechte, schreibgeschütztes Dateisystem, Statusprüfung `/health`, Betrieb unter einem Unterpfad. Als App ist HTTPS in StreamTest aus, das übernimmt der Controller.

Installiert wird nur über den **NETGEAR Align AppHub**. Er braucht das Image aus der Registry; Referenz und Digest stehen am Release in `streamtest-<version>-image.txt`. Die `.app`-Datei aus `dist/` ist für Docker-Hosts. Über den Controller laufen keine Live-Quellen. Auf einem echten Gerät ist die App noch nicht getestet.

## Update

```bash
(cd dist && sha256sum -c SHA256SUMS)
docker load -i dist/streamtest-<version>.app
docker rm -f streamtest      # Daten bleiben im Volume streamtest-data
```

Danach mit der neuen Versionsnummer wie im Schnellstart starten. Zurück geht es genauso mit der alten Nummer.

## Sichern und wiederherstellen

Die Sicherung enthält Passwort-Hash und TLS-Schlüssel, also vertraulich ablegen:

```bash
docker stop streamtest
(umask 077; docker run --rm -v streamtest-data:/data:ro busybox tar -C /data -cf - . > streamtest-data.tar)
docker start streamtest
```

Wiederherstellen in ein leeres Volume: `docker run --rm -i -v streamtest-data:/data busybox tar -C /data -xf - < streamtest-data.tar`

## Passwort zurücksetzen

```bash
docker stop streamtest
docker run --rm -v streamtest-data:/data busybox rm -f /data/auth.json /data/auth.bak
docker start streamtest
```

Danach gilt wieder `admin` / `password` mit erzwungenem Wechsel. Den Port in dieser Zeit nicht im Netz freigeben. Testläufe bleiben erhalten.

## Zertifikat erneuern

`/data/tls` löschen (wie oben mit `busybox rm -r /data/tls`) und den Container starten; es wird ein neues selbstsigniertes erzeugt.

## Fehlersuche

| Anzeichen | Ursache und Abhilfe |
|---|---|
| Viele Fälle „Übersprungen“ | Sammlung nicht eingebunden oder Ordner für Benutzer 10001 nicht betretbar: Pfad prüfen, `chmod -R a+rX AV-Testdateien` |
| „Test ungültig … nicht lesbar“ | Leserechte fehlen, gleicher Befehl |
| „Test ungültig … beschädigt oder verändert“ | Datei passt nicht zur Prüfsumme: aus der Quelle neu laden |
| „StreamAnalyzer nicht startbar“ | Image unvollständig gebaut oder Speicher zu knapp |
| `too_many_attempts` | 60 s warten |
| Anmeldung klappt, danach wieder Anmeldeseite | Browser verwirft das Cookie: Der Proxy meldet `X-Forwarded-Proto: https`, die Seite ist aber über HTTP geöffnet |
| `bad_origin` | Proxy setzt `X-Forwarded-Host` nicht |
| Container „unhealthy“ | `docker logs streamtest` ansehen |

Meldungen: `docker logs streamtest`. Sie enthalten Benutzernamen und Ergebnisse, keine Passwörter.
