'use strict';
const REPO = 'ByBogdy/victory-bogdy';
const HOME = `https://github.com/${REPO}`;
const API = `https://api.github.com/repos/${REPO}`;
const BRANCH = 'experiment/amd-preload';
const BRANCHES = [BRANCH, 'main']; // Notices are published on either.
const FRESH = 20 * 60 * 1000; // GitHub answers 60 anonymous requests an hour, and the launcher shares them: one round is six.
const TEXT = {
  es: {
    'nav.home': 'Inicio', 'nav.downloads': 'Descargas', 'nav.performance': 'Rendimiento', 'nav.help': 'Ayuda', 'home.downloads': 'Todas las descargas', 'home.high': 'Lo principal', 'help.h': 'Instalar y ayuda', 'history.title': 'Historia', 'history.full': 'Historia completa en GitHub', 'more': 'Ver más', 'less': 'Ver menos', 'fps.latest': 'Última medición', 'fps.betas': 'Incluir las betas', 'fps.nobetas': 'Ocultar las betas',
    skip: 'Ir al contenido', 'nav.history': 'Historia', 'pc.parts': 'Componentes', 'pc.setup': 'Configuración', 'pc.more': 'Todos los detalles',
    'hero.h': 'VIctory Bogdy para AMD y NVIDIA',
    'report.h': 'Informes de rendimiento', 'report.p': 'Indica tu GPU, versión, ajustes y recorrido. Puedes pegar un fragmento depurado o adjuntar un log o una captura. Los informes y adjuntos son públicos.', 'report.cta': 'Enviar informe de rendimiento',
    'hero.launcher': 'Descargar el launcher', 'hero.need': 'Necesitas tu propia copia autorizada del juego: el proyecto no incluye archivos del juego.',
    'tile.latest': 'Versión recomendada', 'tile.launcher': 'Launcher', 'tile.count': 'Versiones publicadas', 'tile.downloads': 'Descargas en GitHub', 'tile.stars': 'Estrellas',
    'live.h': 'En vivo desde GitHub', 'live.feed': 'Últimos cambios', 'live.news': 'Último aviso del proyecto', 'live.all': 'Todos los cambios', 'live.at': 'Actualizado a las ', 'live.load': 'Cargando…', 'live.fail': 'GitHub no responde ahora; se reintentará en unos minutos.',
    'live.commit': 'Cambio en el código', 'live.pr': 'Pull request', 'live.merged': 'integrado', 'live.open': 'abierto', 'live.closed': 'cerrado', 'live.release': 'Versión publicada', 'live.issues': 'Incidencias abiertas',
    'fps.h': 'FPS reales medidos', 'fps.p': 'Rango de FPS dentro del mundo en cada versión, en un solo PC y sin contar los fotogramas generados. Pasa por una barra para ver las condiciones.',
    'fps.cap': 'Son observaciones de partidas, no un benchmark controlado: las escenas, la carga y el modo de imagen cambian entre versiones. Compara solo dentro del mismo modo, y con cuidado.',
    'fps.table': 'Ver los datos en una tabla', 'fps.goal': 'Objetivo: 30', 'col.v': 'Versión', 'col.f': 'FPS reales', 'col.m': 'Modo de imagen', 'col.n': 'Condiciones',
    'history.h': 'Cómo empezamos y por dónde vamos', 'feat.h': 'Qué incluye el port',
    'rel.h': 'Versiones y descargas', 'rel.p': 'Leídas de GitHub, con el SHA-256 que publica GitHub para cada archivo. El launcher comprueba la descarga.',
    'rel.list': 'Historial de versiones', 'rel.all': 'Todas las versiones en GitHub', 'rel.open': 'Notas', 'rel.dl': 'descargas', 'rel.get': 'Descargar',
    'file.exe': 'Launcher para Windows', 'report.bug': 'Reportar un fallo',
    'inst.h': 'Cómo instalarlo', 'inst.need': 'Qué necesitas', 'inst.guide': 'Guía rápida completa', 'inst.trouble': 'Solución de problemas',
    'status.h': 'Estado del proyecto', 'pc.h': 'PC de pruebas', 'pc.p': 'En otro equipo los resultados serán distintos.',
    'faq.h': 'Preguntas frecuentes',
    'foot.legal': 'Proyecto comunitario independiente bajo GPL-3.0-or-later. Sin afiliación ni respaldo de ninguna editora de videojuegos. Las marcas son de sus dueños.',
    'foot.credits': 'Créditos y procedencia del código', 'foot.assets': 'Aviso legal', 'foot.privacy': 'Esta página no usa cookies ni analíticas. Tu navegador consulta la API pública de GitHub para mostrar los datos en vivo y guarda en tu equipo el idioma y la última respuesta.',
  },
  en: {
    'nav.home': 'Home', 'nav.downloads': 'Downloads', 'nav.performance': 'Performance', 'nav.help': 'Help', 'home.downloads': 'All downloads', 'home.high': 'Highlights', 'help.h': 'Install and help', 'history.title': 'History', 'history.full': 'Full history on GitHub', 'more': 'Show more', 'less': 'Show less', 'fps.latest': 'Latest measurement', 'fps.betas': 'Include the betas', 'fps.nobetas': 'Hide the betas',
    skip: 'Skip to content', 'nav.history': 'History', 'pc.parts': 'Components', 'pc.setup': 'Settings', 'pc.more': 'Full details',
    'hero.h': 'VIctory Bogdy for AMD and NVIDIA',
    'report.h': 'Performance reports', 'report.p': 'Include your GPU, runtime version, settings and route. Paste a sanitized excerpt or attach a log or screenshot. Reports and attachments are public.', 'report.cta': 'Send a performance report',
    'hero.launcher': 'Download the launcher', 'hero.need': 'You need your own authorized copy of the game: the project includes no game files.',
    'tile.latest': 'Recommended version', 'tile.launcher': 'Launcher', 'tile.count': 'Versions released', 'tile.downloads': 'GitHub downloads', 'tile.stars': 'Stars',
    'live.h': 'Live from GitHub', 'live.feed': 'Latest changes', 'live.news': 'Latest project notice', 'live.all': 'All changes', 'live.at': 'Updated at ', 'live.load': 'Loading…', 'live.fail': 'GitHub is not answering now; it will be tried again in a few minutes.',
    'live.commit': 'Code change', 'live.pr': 'Pull request', 'live.merged': 'merged', 'live.open': 'open', 'live.closed': 'closed', 'live.release': 'Version released', 'live.issues': 'Open issues',
    'fps.h': 'Measured real FPS', 'fps.p': 'The in-world FPS range of each version, on one PC and without generated frames. Point at a bar to see the conditions.',
    'fps.cap': 'These are observations from play sessions, not a controlled benchmark: scenes, load and picture mode change between versions. Compare only within one mode, and with care.',
    'fps.table': 'See the data as a table', 'fps.goal': 'Goal: 30', 'col.v': 'Version', 'col.f': 'Real FPS', 'col.m': 'Picture mode', 'col.n': 'Conditions',
    'history.h': 'How it started and where it is', 'feat.h': 'What the port includes',
    'rel.h': 'Releases and downloads', 'rel.p': 'Read from GitHub, with the SHA-256 GitHub gives for each file. The launcher checks the download.',
    'rel.list': 'Version history', 'rel.all': 'All releases on GitHub', 'rel.open': 'Notes', 'rel.dl': 'downloads', 'rel.get': 'Download',
    'file.exe': 'Launcher for Windows', 'report.bug': 'Report a bug',
    'inst.h': 'How to install it', 'inst.need': 'What you need', 'inst.guide': 'Full quick start', 'inst.trouble': 'Troubleshooting',
    'status.h': 'Project status', 'pc.h': 'Test PC', 'pc.p': 'Results on another PC will differ.',
    'faq.h': 'Frequently asked questions',
    'foot.legal': 'Independent community project under GPL-3.0-or-later. Not affiliated with or endorsed by any game publisher. Trademarks belong to their owners.',
    'foot.credits': 'Credits and code provenance', 'foot.assets': 'Legal notice', 'foot.privacy': 'This page uses no cookies or analytics. Your browser asks the public GitHub API for the live data and keeps the language and the last answer on your device.',
  },
};

const $ = (s) => document.querySelector(s);
const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text !== undefined) e.textContent = text; return e; };
const link = (href, text, cls) => { const a = el('a', cls, text); a.href = href.startsWith(`${HOME}/`) ? href : HOME; return a; };
const svg = (tag, attrs, text) => { const e = document.createElementNS('http://www.w3.org/2000/svg', tag); for (const k in attrs) e.setAttribute(k, attrs[k]); if (text !== undefined) e.textContent = text; return e; };
const saved = (k) => { try { return localStorage.getItem(k); } catch { return null; } };
const save = (k, v) => { try { localStorage.setItem(k, v); } catch { /* private window or full */ } };

let lang = saved('lang') === 'es' ? 'es' : 'en'; // English unless the visitor chose Spanish.
// What GitHub answered: { at, repo, releases, commits, items, notices }; `failed` after a round without an answer.
let live = null;
let failed = false;
try { live = JSON.parse(saved('live')); } catch { /* none */ }
if (!live || !Array.isArray(live.releases)) live = null;
// A copy saved before the recommended version was out would show the previous one: ask GitHub again.
if (live && !live.releases.some((r) => r.tag === RECOMMENDED)) live = null;

const t = (k) => TEXT[lang][k] ?? k;
const pick = (pair) => pair[lang === 'es' ? 0 : 1];
const locale = () => (lang === 'es' ? 'es-ES' : 'en-GB');
const num = (n) => n.toLocaleString(locale(), { maximumFractionDigits: 2 });
const day = (iso) => new Date(iso.length === 10 ? `${iso}T12:00:00Z` : iso).toLocaleDateString(locale(), { day: 'numeric', month: 'long', year: 'numeric' });
const moment = (iso) => new Date(iso).toLocaleString(locale(), { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
const range = (f) => (f.lo === f.hi ? num(f.lo) : `${num(f.lo)}–${num(f.hi)}`);

function tip(event, text) {
  const box = $('#tip');
  if (!text) { box.hidden = true; return; }
  box.textContent = text; box.hidden = false;
  const r = event.currentTarget.getBoundingClientRect();
  box.style.left = `${Math.min(Math.max(8, r.left + r.width / 2 - box.offsetWidth / 2), window.innerWidth - box.offsetWidth - 8)}px`;
  box.style.top = `${Math.max(8, r.top - box.offsetHeight + 24)}px`;
}

// Long lists show their first entries; the button under them opens the rest, and a redraw keeps it open.
const opened = new Set();
function fold(box, nodes, size, id, anchor = box) {
  box.replaceChildren(...nodes);
  anchor.parentNode.querySelector(`[data-fold="${id}"]`)?.remove();
  if (nodes.length <= size) return;
  const button = el('button', 'ghost'); button.type = 'button'; button.dataset.fold = id; button.setAttribute('aria-controls', box.id);
  const apply = () => {
    const open = opened.has(id);
    nodes.forEach((n, i) => { n.hidden = !open && i >= size; });
    button.textContent = open ? t('less') : `${t('more')} (${nodes.length - size})`;
    button.setAttribute('aria-expanded', String(open));
  };
  button.addEventListener('click', () => { if (opened.has(id)) opened.delete(id); else opened.add(id); apply(); });
  apply();
  anchor.after(button);
}

const current = MODES.length - 1; // The picture mode in use now; the earlier ones are the betas.
const version = (f) => (f.m < current ? `Beta ${f.v}` : f.v);
let betas = false;

function drawChart() {
  const list = betas ? FPS : FPS.filter((f) => f.m === current);
  const box = $('#chart');
  // Drawn at its real width, so the text keeps its size on a phone; it scrolls when the bars do not fit.
  const L = 34, R = 8, T = 34, B = 48, H = 300, top = 36;
  const room = box.clientWidth || 960;
  const W = Math.max(room - 26, L + R + list.length * (room > 700 ? 26 : 34));
  const y = (v) => T + (H - T - B) * (1 - v / top);
  const step = (W - L - R) / list.length;
  const s = svg('svg', { viewBox: `${L} 0 ${W - L} ${H}`, width: W - L, height: H, role: 'group', 'aria-label': t('fps.h') });
  // The scale is a drawing of its own, so it stays in place while the bars scroll.
  const axis = svg('svg', { viewBox: `0 0 ${L} ${H}`, width: L, height: H, class: 'axis', 'aria-hidden': 'true' });
  for (const v of [0, 10, 20, 30]) {
    s.append(svg('line', { x1: L, x2: W - R, y1: y(v), y2: y(v), class: v === 30 ? 'goal' : 'grid' }));
    axis.append(svg('text', { x: L - 8, y: y(v) + 4, 'text-anchor': 'end' }, v));
  }
  s.append(svg('text', { x: W - R, y: 14, 'text-anchor': 'end', class: 'goal-name' }, `- - ${t('fps.goal')}`));
  MODES.forEach((m, i) => {
    const first = list.findIndex((f) => f.m === i), count = list.filter((f) => f.m === i).length, x = L + first * step;
    if (!count) return;
    if (first > 0) s.append(svg('line', { x1: x, x2: x, y1: T, y2: H - 8, class: 'grid' }));
    s.append(svg('text', { x: x + (count * step) / 2, y: H - 8, 'text-anchor': 'middle' }, m[lang]));
  });
  list.forEach((f, i) => {
    const x = L + i * step, c = x + step / 2, hi = y(f.hi), h = Math.max(6, y(f.lo) - hi);
    const text = `${version(f)}: ${range(f)} FPS\n${f[lang]}`;
    const g = svg('g', { class: 'hit', tabindex: 0, role: 'img', 'aria-label': text });
    g.append(svg('rect', { class: 'area', x: x + 1, y: T, width: step - 2, height: H - T - 26, rx: 6 }),
      svg('rect', { class: 'bar', x: c - 9, y: hi, width: 18, height: h, rx: Math.min(4, h / 2) }),
      svg('text', { x: c, y: H - 30, 'text-anchor': 'middle', class: 'val' }, f.v));
    g.addEventListener('pointerenter', (e) => tip(e, text)); g.addEventListener('pointerleave', (e) => tip(e));
    g.addEventListener('focus', (e) => tip(e, text)); g.addEventListener('blur', (e) => tip(e));
    s.append(g);
  });
  const plot = el('div', 'plot'); plot.append(s);
  box.replaceChildren(axis, plot);
  plot.scrollLeft = plot.scrollWidth; // The newest versions are on the right.
  $('#betas').textContent = t(betas ? 'fps.nobetas' : 'fps.betas');
  $('#betas').setAttribute('aria-pressed', String(betas));
}

function drawFps() {
  const last = FPS[FPS.length - 1];
  const figure = el('div');
  figure.append(el('span', '', `${t('fps.latest')} · ${version(last)}`), el('strong', '', `${range(last)} FPS`));
  $('#latest').replaceChildren(figure, el('p', '', last[lang]));
  $('#fps-note').textContent = `${t('fps.cap')} ${pick(FPS_NOTE)}`;
  const head = el('tr'); for (const k of ['col.v', 'col.f', 'col.m', 'col.n']) head.append(el('th', '', t(k)));
  const rows = [...FPS].reverse().map((f) => {
    const tr = el('tr');
    [['col.v', 'n', version(f)], ['col.f', 'n', range(f)], ['col.m', '', MODES[f.m][lang]], ['col.n', '', f[lang]]].forEach(([k, cls, text]) => { const td = el('td', cls, text); td.dataset.label = t(k); tr.append(td); });
    return tr;
  });
  const body = el('tbody'); body.id = 'fps-rows';
  $('#fps-table').replaceChildren(body);
  fold(body, [head, ...rows], 7, 'fps', $('#fps-table')); // Six versions and the header.
  drawChart();
}
const total = (r) => r.assets.reduce((n, a) => n + a.n, 0);
const key = (tag) => (tag.match(/\d+/g) || []).map(Number);
const newestFirst = (a, b) => { const x = key(a.tag), z = key(b.tag); for (let i = 0; i < 6; i++) if ((x[i] ?? 0) !== (z[i] ?? 0)) return (z[i] ?? 0) - (x[i] ?? 0); return 0; };
const releaseUrl = (tag) => `${HOME}/releases/tag/${encodeURIComponent(tag)}`;

function fileRow(release, asset, what) {
  const row = el('div', 'file'), name = el('div', '', what);
  name.append(el('small', '', `${release.tag} · ${asset.name} · ${num(Math.round(asset.size / 1048576 * 10) / 10)} MB · ${num(asset.n)} ${t('rel.dl')}`));
  row.append(name, link(asset.url, t('rel.get'), 'btn'));
  if (asset.sha) row.append(el('code', '', asset.sha));
  return row;
}

function drawReleases() {
  $('#live-state').textContent = live ? '' : t(failed ? 'live.fail' : 'live.load');
  if (!live) { fold($('#rel-list'), [], 5, 'rel'); $('#files').replaceChildren(); return; }
  const sorted = [...live.releases].sort(newestFirst);
  const launchers = sorted.filter((r) => r.tag.startsWith('launcher-v'));
  const files = [];
  if (launchers[0]) {
    const v = launchers[0].tag.slice('launcher-v'.length);
    document.querySelectorAll('[data-launcher-v]').forEach((e) => { e.textContent = v; });
    $('#home-launcher').hidden = false;
    $('[data-launcher]').href = releaseUrl(launchers[0].tag);
    const exe = launchers[0].assets.find((a) => a.name.endsWith('.exe'));
    if (exe) files.push(fileRow(launchers[0], exe, t('file.exe')));
  }
  // The two releases: the recommended version, and a previous one if data.js names it; older ones are betas.
  files.push(el('p', 'file-note', pick(FILE_TEXT.note)));
  for (const [tag, what] of [[RECOMMENDED, FILE_TEXT.recommended], [PREVIOUS, FILE_TEXT.previous]]) {
    const release = sorted.find((r) => r.tag === tag);
    const zip = release?.assets.find((a) => a.name.endsWith('-x86-64-v3.zip'));
    if (zip) files.push(fileRow(release, zip, pick(what)));
  }
  $('#files').replaceChildren(...files);
  $('#t-count').textContent = num(sorted.length);
  $('#t-downloads').textContent = num(sorted.reduce((n, r) => n + total(r), 0));
  const most = Math.max(1, ...sorted.map(total));
  fold($('#rel-list'), [...sorted].sort((a, b) => b.at.localeCompare(a.at)).map((r) => {
    const row = el('div', 'rel'), bar = svg('svg', { viewBox: '0 0 100 8', preserveAspectRatio: 'none', 'aria-hidden': 'true' });
    bar.append(svg('rect', { x: 0, y: 0, height: 8, width: Math.max(1, (total(r) / most) * 100) }));
    const n = el('span', 'num', num(total(r))); n.title = t('rel.dl');
    row.append(el('b', '', r.tag), el('span', '', day(r.at)), bar, n, link(releaseUrl(r.tag), t('rel.open')));
    return row;
  }), 5, 'rel');
}

function drawLive() {
  $('#live-at').textContent = live ? t('live.at') + new Date(live.at).toLocaleTimeString(locale(), { hour: '2-digit', minute: '2-digit' }) + (failed ? ` · ${t('live.fail')}` : '') : t(failed ? 'live.fail' : 'live.load');
  $('#issues-link').textContent = live ? `${t('live.issues')}: ${num(live.issues)}` : t('live.issues');
  if (!live) return;
  $('#t-stars').textContent = num(live.stars);
  const feed = [
    ...live.commits.map((c) => ({ at: c.at, text: c.text, url: c.url, what: `${t('live.commit')} ${c.sha}` })),
    ...live.pulls.map((p) => ({ at: p.at, text: p.text, url: p.url, what: `${t('live.pr')} #${p.n}, ${t(`live.${p.state}`)}` })),
    ...live.releases.map((r) => ({ at: r.at, text: r.tag, url: releaseUrl(r.tag), what: t('live.release') })),
  ].sort((a, b) => b.at.localeCompare(a.at)).slice(0, 9);
  fold($('#feed'), feed.map((f) => { const li = el('li'); li.append(link(f.url, f.text), el('small', '', `${f.what} · ${moment(f.at)}`)); return li; }), 4, 'feed');
  // The notice is Discord's markdown: its marks go, headings and lists stay.
  const notice = (live.notice[lang] || '').split('\n').map((l) => l.trim()).filter(Boolean);
  fold($('#news'), notice.map((l, i) => el('p', /^[-•*] /.test(l) ? 'li' : i === 0 || l.startsWith('#') ? 't' : '',
    l.replace(/^#+\s*/, '').replace(/^[-*] /, '• ').replace(/\[([^\]]+)\]\(<?([^)>]+)>?\)/g, '$1').replace(/\*\*|__|`/g, '').replace(/<(https?:[^>]+)>/g, '$1'))), 4, 'news');
}

function render() {
  document.documentElement.lang = lang;
  document.querySelectorAll('[data-t]').forEach((e) => { e.textContent = t(e.dataset.t); });
  document.querySelectorAll('a[data-es]').forEach((a) => { a.href = a.dataset[lang]; });
  document.querySelectorAll('[data-lang]').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.lang === lang)));
  $('#lead').textContent = pick(LEAD);
  document.querySelectorAll('[data-latest]').forEach((e) => { e.textContent = RECOMMENDED_NAME; });
  const pair = (tag, title, text) => { const e = el(tag); e.append(el(tag === 'li' ? 'b' : 'dt', '', title), el(tag === 'li' ? 'span' : 'dd', '', text)); return e; };
  $('#highlights').replaceChildren(...HIGHLIGHTS.map((i) => pair('li', ...pick(FEATURES[i]))));
  $('#feats').replaceChildren(...FEATURES.map((f) => pair('div', ...pick(f))));
  // Newest first.
  fold($('#timeline'), [...TIMELINE].reverse().map((i) => { const li = el('li'), time = el('time', '', day(i.d)), div = el('div'); time.dateTime = i.d; div.append(el('b', '', i[lang][0]), el('p', '', i[lang][1])); li.append(time, div); return li; }), 5, 'timeline');
  $('#steps').replaceChildren(...STEPS.map((s) => el('li', '', pick(s))));
  document.querySelectorAll('[data-needs]').forEach((list) => list.replaceChildren(...NEEDS.map((s) => el('li', '', pick(s)))));
  $('#states').replaceChildren(...STATES.map(([kind, es, en, textEs, textEn]) => { const li = el('li'), mark = el('i', kind), icon = el('span', '', `${{ ok: '✓', wip: '◐', no: '○' }[kind]} `); icon.setAttribute('aria-hidden', 'true'); mark.append(icon, pick([es, en])); li.append(mark, el('span', '', pick([textEs, textEn]))); return li; }));
  const specs = (rows) => rows.map(([k, v]) => { const div = el('div'); div.append(el('dt', '', pick(k)), el('dd', '', pick(v))); return div; });
  $('#pc-parts').replaceChildren(...specs(PC_PARTS));
  $('#pc-setup').replaceChildren(...specs(PC_SETUP));
  const open = [...document.querySelectorAll('#faqs details')].map((d) => d.open);
  $('#faqs').replaceChildren(...FAQ.map((f, i) => { const d = el('details'); d.open = !!open[i]; d.append(el('summary', '', pick(f)[0]), el('p', '', pick(f)[1])); return d; }));
  drawFps(); drawReleases(); drawLive();
  title();
}

// One view at a time, each with its own address: #/downloads. The addresses of the old one-page site
// (#pc, #fps, ...) open the view that now holds that part.
const VIEWS = { home: '', downloads: 'nav.downloads', performance: 'nav.performance', help: 'nav.help', history: 'nav.history' };
const OLD = { live: 'history', fps: 'performance', releases: 'downloads', install: 'help', pc: 'performance', status: 'help', report: 'help', faq: 'help', history: 'history' };
let view = 'home';
function title() { document.title = view === 'home' ? 'VIctory Bogdy' : `${t(VIEWS[view])} · VIctory Bogdy`; }

function route(moved) {
  const hash = location.hash.slice(1);
  const name = hash.replace(/^\//, '');
  const part = Object.hasOwn(OLD, hash) ? hash : '';
  view = part ? OLD[part] : Object.hasOwn(VIEWS, name) && name ? name : 'home';
  for (const v in VIEWS) $(`#view-${v}`).hidden = v !== view;
  document.querySelectorAll('nav a[data-view]').forEach((a) => { if (a.dataset.view === view) a.setAttribute('aria-current', 'page'); else a.removeAttribute('aria-current'); });
  $('#tip').hidden = true;
  title();
  if (view === 'performance') drawChart(); // It needs the width of a view that is on screen.
  const target = part && part !== 'history' ? document.getElementById(part) : null;
  if (target) target.scrollIntoView({ behavior: 'instant' });
  else if (moved) window.scrollTo({ top: 0, behavior: 'instant' });
  if (moved) {
    const heading = target?.querySelector('h2') ?? $(`#view-${view} h1`);
    heading.tabIndex = -1; heading.focus({ preventScroll: true });
  }
}
async function ask(path) {
  const r = await fetch(`${API}${path}`, { headers: { Accept: 'application/vnd.github+json' } });
  if (!r.ok) throw new Error(String(r.status));
  return r.json();
}

async function notice(lists, which) {
  const wanted = new RegExp(`^\\d{4}\\.${which}\\.md$`);
  const newest = lists.flatMap((list, i) => list.filter((f) => wanted.test(f.name)).map((f) => `${f.name} ${BRANCHES[i]}`)).sort().pop();
  if (!newest) return '';
  const [file, branch] = newest.split(' ');
  const r = await fetch(`https://raw.githubusercontent.com/${REPO}/${branch}/docs/updates/${file}`);
  return r.ok ? (await r.text()).slice(0, 4000) : '';
}

async function refresh() {
  if (live && Date.now() - live.at < FRESH) return;
  try {
    const [repo, releases, commits, items, ...updates] = await Promise.all([ask(''), ask('/releases?per_page=100'), ask(`/commits?sha=${BRANCH}&per_page=12`), ask('/issues?state=all&per_page=60'), ...BRANCHES.map((b) => ask(`/contents/docs/updates?ref=${b}`))]);
    const [es, en] = await Promise.all([notice(updates, 'es'), notice(updates, 'en')]);
    const owner = REPO.split('/')[0];
    // Pull requests of the project's owner only, and other people's issues only as a count: what
    // anyone can write on GitHub is not repeated here.
    live = {
      at: Date.now(), stars: repo.stargazers_count, notice: { es, en },
      issues: items.filter((i) => !i.pull_request && i.state === 'open').length,
      releases: releases.filter((r) => !r.draft).map((r) => ({ tag: r.tag_name, at: r.published_at, assets: r.assets.map((a) => ({ name: a.name, size: a.size, n: a.download_count, url: a.browser_download_url, sha: a.digest || '' })) })),
      commits: commits.filter((c) => c.parents.length === 1).map((c) => ({ sha: c.sha.slice(0, 7), at: c.commit.committer.date, text: c.commit.message.split('\n')[0], url: c.html_url })),
      pulls: items.filter((i) => i.pull_request && i.user.login === owner).map((i) => ({ n: i.number, at: i.pull_request.merged_at || i.closed_at || i.created_at, text: i.title, url: i.html_url, state: i.pull_request.merged_at ? 'merged' : i.state })),
    };
    failed = false; save('live', JSON.stringify(live));
  } catch { failed = true; }
  drawReleases(); drawLive();
}

document.querySelectorAll('[data-lang]').forEach((b) => b.addEventListener('click', () => { lang = b.dataset.lang; save('lang', lang); render(); }));
$('.skip').addEventListener('click', (e) => { e.preventDefault(); $('#main').focus(); });
$('#betas').addEventListener('click', () => { betas = !betas; drawChart(); });
window.addEventListener('hashchange', () => route(true));
window.addEventListener('scroll', () => { $('#tip').hidden = true; }, { passive: true });
let width = window.innerWidth;
window.addEventListener('resize', () => { if (window.innerWidth !== width) { width = window.innerWidth; if (view === 'performance') drawChart(); } });
render();
route(false);
refresh();
setInterval(() => { if (!document.hidden) refresh(); }, 60 * 1000 * 5);
document.addEventListener('visibilitychange', () => { if (!document.hidden) refresh(); });