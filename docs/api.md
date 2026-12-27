# API

[Zurück zur Übersicht](../README.md#dokumentation)

Die Schnittstelle dient der eigenen Oberfläche und kann sich mit jeder Version ändern. JSON in UTF-8, Anfragen bis 16 KiB. Außer den mit „offen“ markierten Adressen brauchen alle ein Sitzungs-Cookie; bis zum Passwortwechsel antworten sie mit `password_change_required`.

| Methode und Pfad | Zugriff | Zweck |
|---|---|---|
| `GET /health` | offen | `ok` |
| `GET /api/auth/status` | offen | `user` (oder `null`) und `version` |
| `POST /api/auth/login` | offen | `{"username","password"}`; setzt das Cookie |
| `POST /api/auth/logout` | angemeldet | Sitzung beenden |
| `POST /api/auth/password` | angemeldet | `{"old","new"}` |
| `GET /api/tests?stufe=1` | angemeldet | Testkatalog, `vorhanden` je Datei, Version des Prüflings |
| `POST /api/runs` | angemeldet | `{"stufe":1}`; startet einen Lauf, Antwort 202 |
| `GET /api/runs` | angemeldet | gespeicherte Läufe, neueste zuerst |
| `GET /api/runs/{id}` | angemeldet | ein Lauf mit allen Ergebnissen; `aktuell` = laufender, sonst letzter (`null`, wenn es keinen gibt) |
| `GET /api/runs/{id}/csv` | angemeldet | derselbe Lauf als CSV |

## Beispiel

Das Passwort nicht auf der Kommandozeile angeben, sonst steht es in der Shell-Historie. Nötig sind `curl` und `jq`; `server.crt` ist das Zertifikat von StreamTest (Zugriff über `localhost`):

```bash
U=https://localhost:8080; C="curl -s --cacert server.crt -b sitzung.txt -c sitzung.txt"
umask 077
read -rsp 'Passwort: ' PW; echo
printf '%s' "$PW" | jq -Rs '{username:"admin",password:.}' |
  $C -H 'Content-Type: application/json' --data-binary @- $U/api/auth/login; unset PW
$C -H 'Content-Type: application/json' -d '{"stufe":1}' $U/api/runs
$C $U/api/runs/aktuell | jq '.ergebnisse[] | select(.ergebnis != "bestanden")'
$C -X POST $U/api/auth/logout; rm sitzung.txt
```

Das selbstsignierte Zertifikat holen: `docker cp streamtest:/data/tls/server.crt .`

## Lauf

```json
{
  "id": "1798380494939", "stufe": 1, "start_ms": 1798380494939, "ende_ms": 1798380495366,
  "abgebrochen": false, "pruefling": "stream-analyzer 0.2.3 (FFmpeg 9.1)", "gesamt": 70, "benutzer": "admin",
  "ergebnisse": [
    {"id": "h261", "ergebnis": "bestanden", "erkannt": "h261 352×288", "meldung": "", "ms": 26}
  ]
}
```

`ende_ms` ist `null`, solange der Lauf läuft. `ergebnis`: `bestanden`, `abweichung`, `unvollstaendig`, `nicht_erkannt`, `absturz`, `zeit`, `uebersprungen`, `ungueltig`.

## Fehler

Form: `{"error":"<kennung>"}`

| Status | Kennung | Bedeutung |
|---|---|---|
| 400 | `unknown_stage` | Stufe ist nicht 1 oder 2 |
| 400 | `password_too_weak`, `invalid_credentials` | Passwortwechsel abgelehnt |
| 401 | `not_logged_in` | Sitzung fehlt oder ist abgelaufen |
| 401 | `invalid_credentials`, `too_many_attempts` | Anmeldung abgelehnt |
| 403 | `password_change_required` | erst das Passwort ändern |
| 403 | `bad_origin` | Anfrage stammt von einer fremden Seite |
| 404 | `not_found` | Lauf unbekannt |
| 409 | `already_running` | es läuft schon ein Test |

Ungültige oder zu große Anfragen lehnt der Server mit 4xx ohne Kennung ab, z. B. 413.
