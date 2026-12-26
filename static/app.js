'use strict';
// Alle Adressen relativ: die App läuft auch unter /apps/<name>/ (Align Controller).
const $ = (id) => document.getElementById(id);
const VERDICTS = ['bestanden', 'abweichung', 'unvollstaendig', 'nicht_erkannt', 'absturz', 'zeit', 'uebersprungen', 'ungueltig'];
let cases = [], stage = 1, run = null, mustChange = false, timer = 0;

async function api(path, body) {
  let r;
  try {
    r = await fetch(`api/${path}`, body === undefined ? {} : { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
  } catch { throw new Error('net'); }
  if (r.ok) return r.status === 202 ? null : r.json();
  const code = (await r.json().catch(() => ({}))).error || `HTTP ${r.status}`;
  if (code === 'not_logged_in') show('login');
  if (code === 'password_change_required') { mustChange = true; show('pwchange'); }
  throw new Error(code);
}
const message = (e) => t('e')[e.message] || e.message;

function show(id) {
  for (const x of ['login', 'pwchange', 'app']) $(x).hidden = x !== id;
  $('logout').hidden = id === 'login';
  $('btn-pw').hidden = id !== 'app';
  $('pw-why').hidden = !mustChange;
  $('pw-cancel').hidden = mustChange;
  if (id !== 'app') { clearTimeout(timer); $(id).querySelector('input').focus(); }
}

const el = (tag, text, cls) => { const e = document.createElement(tag); if (text !== undefined) e.textContent = text; if (cls) e.className = cls; return e; };
const time = (ms) => new Date(ms).toLocaleString(LANG);

function target(c) {
  if (c.art === 'robust') return t('robust');
  const s = c.soll || {};
  return [s.breite && `${s.breite}×${s.hoehe ?? '?'}`, s.bit && `${s.bit} ${t('depth')}`, s.abtastrate && `${s.abtastrate} Hz`, s.kanaele && `${s.kanaele} Kan.`, s.variante].filter(Boolean).join(', ');
}

// Katalog der Stufe laden, falls er nicht schon angezeigt wird
async function useStage(n) {
  if (n === stage && cases.length) return;
  const d = await api(`tests?stufe=${n}`);
  stage = n; cases = d.faelle; $('analyzer').textContent = d.pruefling;
}

function fillFilters() {
  $('stage').replaceChildren(new Option(t('stage1'), 1), new Option(t('stage2'), 2));
  $('stage').value = stage;
  const keep = [$('area').value, $('verdict').value];
  $('area').replaceChildren(...['', 'broadcast', 'proav', 'ueberwachung', 'streaming'].map((v) => new Option(t(v || 'allAreas'), v)));
  $('verdict').replaceChildren(...['', ...VERDICTS, 'offen'].map((v) => new Option(t(v || 'allResults'), v)));
  $('area').value = keep[0]; $('verdict').value = keep[1];
}

function draw() {
  const res = new Map((run?.ergebnisse || []).map((r) => [r.id, r]));
  const busy = !!run && !run.ende_ms;
  $('stage').value = stage; $('stage').disabled = busy;
  $('heading').textContent = t(`title${stage}`);
  $('start').disabled = busy;
  $('start').textContent = t(busy ? 'running' : 'start');
  $('progress').hidden = !busy;
  if (busy) {
    $('progress').firstElementChild.max = run.gesamt;
    $('progress').firstElementChild.value = res.size;
    $('progress').lastElementChild.textContent = `${res.size} / ${run.gesamt}`;
  }
  $('csv').hidden = !run || busy;
  if (run) $('csv').href = `api/runs/${run.id}/csv`;
  const count = {};
  for (const r of res.values()) count[r.ergebnis] = (count[r.ergebnis] || 0) + 1;
  $('summary').replaceChildren(...VERDICTS.filter((v) => count[v] || (run && ['bestanden', 'absturz'].includes(v))).map((v) => {
    const s = el('span', undefined, v); s.append(el('b', count[v] || 0), t(v)); return s;
  }));
  const missing = cases.filter((c) => !c.vorhanden).length;
  $('missing').hidden = !missing;
  $('missing').textContent = t('missing')(missing);

  const words = $('q').value.toLowerCase().split(/\s+/).filter(Boolean);
  $('area').hidden = stage === 2;
  const rows = [];
  for (const c of cases) {
    const r = res.get(c.id), v = r?.ergebnis || 'offen';
    if (stage === 1 && $('area').value && !c.bereiche.includes($('area').value)) continue;
    if ($('verdict').value && v !== $('verdict').value) continue;
    const hay = `${c.titel} ${c.datei} ${target(c)} ${r?.erkannt || ''}`.toLowerCase();
    if (!words.every((w) => hay.includes(w))) continue;
    const tr = el('tr');
    const name = el('td', c.titel); name.append(el('small', stage === 2 ? c.bereiche.join(', ') : c.bereiche.map(t).join(', ')));
    const verdict = el('td'); verdict.append(el('span', t(v), `v ${v}`));
    const seen = el('td', r?.erkannt || ''); if (r?.meldung) seen.append(el('small', r.meldung));
    if (stage === 2 && target(c)) seen.append(el('small', `${t('soll')}: ${target(c)}`));
    const file = el('td'); const a = el('a', c.datei.split('/').pop()); a.href = c.url; a.target = '_blank'; a.rel = 'noopener';
    file.append(a, el('small', `${c.quelle}, ${c.lizenz}`));
    if (c.lizenz_status !== 'frei') file.append(el('small', `⚠ ${t(c.lizenz_status)}`, 'lic'));
    tr.append(name, verdict, seen, el('td', r ? `${r.ms} ms` : '', 'num'), file);
    rows.push(tr);
  }
  $('rows').replaceChildren(...rows);
}

async function loadRuns(select) {
  const list = await api('runs');
  const opts = list.map((r) => new Option(`${t(`stage${r.stufe}`)} ${time(r.start_ms)}: ${r.bestanden} / ${r.geprueft}${r.abgebrochen ? ` (${t('aborted')})` : ''}`, r.id));
  if (run && !run.ende_ms) opts.unshift(new Option(t('live'), 'aktuell'));
  $('runs').replaceChildren(...(opts.length ? opts : [new Option(t('noRun'), '')]));
  $('runs').value = select || $('runs').options[0].value;
}

async function poll() {
  clearTimeout(timer);
  try {
    run = await api('runs/aktuell');
    if (run) await useStage(run.stufe);
    draw();
    if (!run) return;
    if (run.ende_ms) { $('analyzer').textContent = run.pruefling; await loadRuns(run.id); } else timer = setTimeout(poll, stage === 2 ? 2000 : 700);
  } catch (e) { $('error').textContent = message(e); }
}

async function openApp() {
  mustChange = false;
  show('app');
  fillFilters();
  try {
    run = await api('runs/aktuell');
    await useStage(run?.stufe || 1);
    await loadRuns(run && !run.ende_ms ? 'aktuell' : run?.id);
    draw();
    if (run && !run.ende_ms) poll();
  } catch (e) { $('error').textContent = message(e); }
}

$('f-login').onsubmit = async (ev) => {
  ev.preventDefault();
  const f = ev.target, msg = f.querySelector('.err');
  msg.textContent = '';
  try {
    const { user } = await api('auth/login', { username: f.username.value.trim(), password: f.password.value });
    f.reset();
    if (user.must_change_password) { mustChange = true; show('pwchange'); } else openApp();
  } catch (e) { msg.textContent = message(e); }
};
$('f-pw').onsubmit = async (ev) => {
  ev.preventDefault();
  const f = ev.target, msg = f.querySelector('.err');
  msg.textContent = '';
  if (f.new.value !== f.again.value) { msg.textContent = t('pwDiffer'); return; }
  try { await api('auth/password', { old: f.old.value, new: f.new.value }); f.reset(); openApp(); } catch (e) { msg.textContent = message(e); }
};
$('logout').onclick = async () => { await api('auth/logout', {}).catch(() => {}); run = null; show('login'); };
$('btn-pw').onclick = () => show('pwchange');
$('pw-cancel').onclick = openApp;
$('start').onclick = async () => {
  $('error').textContent = '';
  $('start').disabled = true;
  try { await api('runs', { stufe: +$('stage').value }); } catch (e) { $('error').textContent = message(e); }
  await poll();
  loadRuns('aktuell').catch(() => {});
};
$('runs').onchange = async (ev) => {
  if (!ev.target.value) return;
  clearTimeout(timer);
  if (ev.target.value === 'aktuell') return poll();
  try { const r = await api(`runs/${ev.target.value}`); await useStage(r.stufe); run = r; draw(); } catch (e) { $('error').textContent = message(e); }
};
$('stage').onchange = async (ev) => {
  try { await useStage(+ev.target.value); run = null; $('runs').value = ''; draw(); } catch (e) { $('error').textContent = message(e); }
};
for (const id of ['q', 'area', 'verdict']) $(id).oninput = draw;
$('lang').onclick = () => {
  LANG = LANG === 'de' ? 'en' : 'de';
  try { localStorage.setItem('streamtest_lang', LANG); } catch { /* ohne Speicher */ }
  applyTexts(); fillFilters(); draw();
};

applyTexts();
(async () => {
  try {
    const s = await api('auth/status');
    $('version').textContent = s.version;
    if (!s.user) show('login'); else if (s.user.must_change_password) { mustChange = true; show('pwchange'); } else openApp();
  } catch (e) { show('login'); $('login').querySelector('.err').textContent = message(e); }
})();
