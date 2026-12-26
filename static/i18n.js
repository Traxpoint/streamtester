'use strict';
// Neue Texte immer in beiden Sprachen pflegen.
const TEXT = {
  de: {
    login: 'Anmelden', logout: 'Abmelden', user: 'Benutzer', password: 'Passwort', save: 'Speichern', cancel: 'Abbrechen',
    changePw: 'Passwort ändern', mustChange: 'Bitte zuerst ein eigenes Passwort setzen (mindestens 8 Zeichen).',
    oldPw: 'Bisheriges Passwort', newPw: 'Neues Passwort', repeatPw: 'Neues Passwort wiederholen', pwDiffer: 'Die neuen Passwörter stimmen nicht überein.',
    stage: 'Stufe', stage1: 'Schnelltest', stage2: 'Volltest',
    title1: 'Schnelltest: ein Test je Standard', title2: 'Volltest: Sollwerte und fehlerhafte Dateien',
    robust: 'Robustheit', soll: 'Soll', depth: 'Bit', subject: 'Geprüft wird', run: 'Lauf', csv: 'Als CSV laden', start: 'Test starten', running: 'Test läuft …',
    search: 'Format oder Datei suchen', format: 'Format', result: 'Ergebnis', detected: 'Erkannt', time: 'Dauer', origin: 'Testdatei',
    noRun: 'noch kein Lauf', live: 'laufender Test', aborted: 'unvollständig',
    allAreas: 'Alle Bereiche', broadcast: 'Broadcast', proav: 'ProAV', ueberwachung: 'Überwachung', streaming: 'Streaming',
    frei: 'freie Lizenz', 'eingeschränkt': 'eingeschränkte Lizenz', 'ungeklärt': 'Lizenz ungeklärt', allResults: 'Alle Ergebnisse', offen: 'Noch nicht geprüft', bestanden: 'Bestanden', abweichung: 'Abweichung', unvollstaendig: 'Unvollständig', nicht_erkannt: 'Nicht erkannt',
    absturz: 'Absturz', zeit: 'Zeitüberschreitung', uebersprungen: 'Übersprungen', ungueltig: 'Test ungültig',
    missing: (n) => `${n} Testdateien fehlen. Den Ordner „AV-Testdateien“ nach /testdaten einbinden, um auch diese Formate zu prüfen.`,
    lang: 'English',
    e: { invalid_credentials: 'Benutzer oder Passwort falsch.', too_many_attempts: 'Zu viele Versuche. Bitte eine Minute warten.', password_too_weak: 'Mindestens 8 Zeichen, nicht das Standardpasswort.', already_running: 'Es läuft bereits ein Test.', bad_origin: 'Anfrage abgelehnt: Die Adresse der Seite passt nicht zum Server.', net: 'Server nicht erreichbar.' },
  },
  en: {
    login: 'Sign in', logout: 'Sign out', user: 'User', password: 'Password', save: 'Save', cancel: 'Cancel',
    changePw: 'Change password', mustChange: 'Set your own password first (at least 8 characters).',
    oldPw: 'Current password', newPw: 'New password', repeatPw: 'Repeat new password', pwDiffer: 'The new passwords do not match.',
    stage: 'Stage', stage1: 'Quick test', stage2: 'Full test',
    title1: 'Quick test: one test per standard', title2: 'Full test: reference values and faulty files',
    robust: 'Robustness', soll: 'Reference', depth: 'bit', subject: 'Under test:', run: 'Run', csv: 'Download CSV', start: 'Start test', running: 'Test running …',
    search: 'Search format or file', format: 'Format', result: 'Result', detected: 'Detected', time: 'Time', origin: 'Test file',
    noRun: 'no run yet', live: 'current test', aborted: 'incomplete',
    allAreas: 'All areas', broadcast: 'Broadcast', proav: 'ProAV', ueberwachung: 'Surveillance', streaming: 'Streaming',
    frei: 'free licence', 'eingeschränkt': 'restricted licence', 'ungeklärt': 'licence unclear', allResults: 'All results', offen: 'Not tested yet', bestanden: 'Passed', abweichung: 'Mismatch', unvollstaendig: 'Incomplete', nicht_erkannt: 'Not recognised',
    absturz: 'Crash', zeit: 'Timeout', uebersprungen: 'Skipped', ungueltig: 'Test invalid',
    missing: (n) => `${n} test files are missing. Mount the “AV-Testdateien” folder at /testdaten to test these formats too.`,
    lang: 'Deutsch',
    e: { invalid_credentials: 'Wrong user or password.', too_many_attempts: 'Too many attempts. Please wait one minute.', password_too_weak: 'At least 8 characters, not the default password.', already_running: 'A test is already running.', bad_origin: 'Request rejected: the page address does not match the server.', net: 'Server not reachable.' },
  },
};
let LANG = (() => { try { const s = localStorage.getItem('streamtest_lang'); if (s in TEXT) return s; } catch { /* ohne Speicher */ } return navigator.language.startsWith('de') ? 'de' : 'en'; })();
const t = (k) => TEXT[LANG][k] ?? k;
function applyTexts() {
  document.documentElement.lang = LANG;
  document.querySelectorAll('[data-t]').forEach((e) => { e.textContent = t(e.dataset.t); });
  document.querySelectorAll('[data-ph]').forEach((e) => { e.placeholder = t(e.dataset.ph); e.setAttribute('aria-label', t(e.dataset.ph)); });
  document.getElementById('lang').textContent = t('lang');
}
