{
const $ = s => document.querySelector(s);
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const T = window.__TAURI__;
const call = (cmd, args = {}) => T ? T.core.invoke(cmd, args) : window.SekraMock.invoke(cmd, args);

const I = {
  all: '<rect x="4" y="4" width="16" height="16" rx="3"/><path d="M4 10h16M10 10v10"/>',
  star: '<path d="m12 3.5 2.6 5.3 5.8.8-4.2 4.1 1 5.8L12 16.8l-5.2 2.7 1-5.8-4.2-4.1 5.8-.8z"/>',
  weak: '<path d="M12 3 3 19h18z"/><path d="M12 10v4M12 17h.01"/>',
  reused: '<path d="M4 12a8 8 0 0 1 14-5.3M20 4v4h-4M20 12a8 8 0 0 1-14 5.3M4 20v-4h4"/>',
  tag: '<path d="M3 12V4h8l9 9-8 8z"/><circle cx="7.5" cy="8.5" r="1"/>',
  gen: '<rect x="4" y="4" width="16" height="16" rx="3"/><circle cx="9" cy="9" r=".8"/><circle cx="15" cy="15" r=".8"/><circle cx="15" cy="9" r=".8"/><circle cx="9" cy="15" r=".8"/>',
  settings: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/>',
  lock: '<rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  copy: '<rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15V5a1 1 0 0 1 1-1h9"/>',
  eye: '<path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>',
  open: '<path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/>',
  dice: '<path d="M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7"/>',
  back: '<path d="M15 18l-6-6 6-6"/>'
};
const ico = n => `<svg viewBox="0 0 24 24" aria-hidden="true">${I[n]}</svg>`;
const DEF_SYM = '!@#$%^&*()-_=+[]{};:,.?/~';
const fmtDate = t => new Date(t).toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' });
const host = u => { try { return new URL(/^[a-z]+:\/\//i.test(u) ? u : 'https://' + u).hostname.replace(/^www\./, '') } catch { return u } };
const avatar = t => esc((t || '?').trim().charAt(0).toUpperCase());

let V = null;               // vault view from Rust: entries, settings, path
const S = { view: 'all', tag: null, q: '', sel: null, edit: null, reveal: null, recent: [], gen: null, cur: null };
try { S.gen = JSON.parse(localStorage.getItem('sekra.gen')) } catch {}
S.gen = Object.assign({ length: 16, avoidLookalikes: false, symbols: DEF_SYM }, S.gen || {});

/* ---------- toast + dialog ---------- */
let tT;
function toast(msg, act, fn) {
  const t = $('#toast'), b = $('#toastB');
  $('#toastT').textContent = msg;
  b.classList.toggle('hide', !act);
  if (act) { b.textContent = act; b.onclick = () => { fn(); hideToast() } }
  t.classList.remove('hide');
  try { if (t.showPopover) { if (t.matches(':popover-open')) t.hidePopover(); t.showPopover() } } catch {}
  clearTimeout(tT); tT = setTimeout(hideToast, act ? 7000 : 2600);
}
function hideToast() { const t = $('#toast'); try { t.hidePopover?.() } catch {} t.classList.add('hide') }
const fail = e => toast(String(e?.message ?? e));

function confirmBox(title, text, okLabel, bad) {
  return new Promise(res => {
    const d = $('#dlg');
    $('#dlgT').textContent = title;
    $('#dlgB').innerHTML = `<p>${esc(text)}</p>`;
    $('#dlgA').innerHTML = `<button class="btn" data-r="0">Cancel</button><button class="btn ${bad ? 'pri bad' : 'pri'}" data-r="1">${esc(okLabel)}</button>`;
    $('#dlgA').onclick = e => { const b = e.target.closest('[data-r]'); if (b) { d.close(); res(b.dataset.r === '1') } };
    d.onclose = () => res(false);
    d.showModal();
  });
}
function askPassword(title, text) {
  return new Promise(res => {
    const d = $('#dlg');
    $('#dlgT').textContent = title;
    $('#dlgB').innerHTML = `<p>${esc(text)}</p><input type="password" id="dlgPw" placeholder="Master password of the backup" aria-label="Password">`;
    $('#dlgA').innerHTML = `<button class="btn" data-r="0">Cancel</button><button class="btn pri" data-r="1">Import</button>`;
    let done = false;
    const finish = ok => { if (done) return; done = true; const v = $('#dlgPw').value; d.close(); res(ok ? v : null) };
    $('#dlgA').onclick = e => { const b = e.target.closest('[data-r]'); if (b) finish(b.dataset.r === '1') };
    $('#dlgPw').onkeydown = e => { if (e.key === 'Enter') finish(true) };
    d.onclose = () => finish(false);
    d.showModal(); $('#dlgPw').focus();
  });
}

async function copyField(id, field, label) {
  try {
    const secs = await call('copy_field', { id, field });
    toast(secs ? `${label} copied · clears in ${secs}s` : `${label} copied`);
  } catch (e) { fail(e) }
}
async function copyText(text) {
  try { const secs = await call('copy_text', { text }); toast(`Copied · clears in ${secs}s`) } catch (e) { fail(e) }
}

/* ---------- lock screen ---------- */
let gateMode = 'unlock';
async function showGate() {
  const st = await call('status');
  gateMode = st.exists ? 'unlock' : 'create';
  $('#app').classList.add('hide'); $('#gate').classList.remove('hide');
  $('#gateTitle').textContent = st.exists ? 'Sekra' : 'Create your vault';
  $('#gateSub').textContent = st.exists ? 'Enter your master password' : 'Choose a master password. It can’t be recovered, so keep it safe.';
  $('#m2').classList.toggle('hide', st.exists);
  $('#m1Meter').classList.toggle('hide', st.exists);
  $('#m1').autocomplete = st.exists ? 'current-password' : 'new-password';
  $('#gateBtn').textContent = st.exists ? 'Unlock' : 'Create vault';
  $('#previewNote').classList.toggle('hide', !!T);
  $('#gateErr').textContent = '';
  $('#m1').value = $('#m2').value = '';
  setTimeout(() => $('#m1').focus(), 30);
}
$('#m1').addEventListener('input', async () => {
  if (gateMode !== 'create') return;
  const v = $('#m1').value, r = v ? await call('estimate', { password: v }) : { bits: 0 };
  const i = $('#m1Meter i'); i.style.width = Math.min(100, r.bits / 1.2) + '%'; i.classList.toggle('weak', r.bits < 60);
});
$('#gateForm').addEventListener('submit', async e => {
  e.preventDefault();
  const a = $('#m1').value, b = $('#m2').value, btn = $('#gateBtn'), err = $('#gateErr');
  if (gateMode === 'create') {
    if (a.length < 8) { err.textContent = 'Use at least 8 characters'; return }
    if (a !== b) { err.textContent = 'The passwords don’t match'; return }
  }
  const label = btn.textContent; btn.disabled = true; btn.textContent = gateMode === 'create' ? 'Creating…' : 'Unlocking…'; err.textContent = '';
  try {
    V = await call(gateMode === 'create' ? 'create_vault' : 'unlock', { master: a });
    $('#m1').value = $('#m2').value = '';
    Object.assign(S, { view: 'all', tag: null, q: '', sel: null, edit: null, reveal: null });
    $('#q').value = '';
    $('#gate').classList.add('hide'); $('#app').classList.remove('hide');
    touch(); render();
  } catch (e) { err.textContent = String(e?.message ?? e); $('#m1').select() }
  finally { btn.disabled = false; btn.textContent = label }
});

async function lock(msg) {
  await call('lock'); V = null; S.reveal = null; S.edit = null;
  $('#dlg').open && $('#dlg').close();
  await showGate(); if (msg) toast(msg);
}

/* ---------- auto-lock ---------- */
let lastActive = Date.now();
const touch = () => { lastActive = Date.now() };
['pointerdown', 'keydown'].forEach(t => addEventListener(t, touch, { capture: true, passive: true }));
setInterval(() => {
  const m = V?.settings?.autoLockMinutes;
  if (V && m > 0 && Date.now() - lastActive > m * 60000) lock('Locked after inactivity');
}, 5000);
// pick up entries the browser extension saved
addEventListener('focus', async () => { if (V && !S.edit) { try { V = await call('list'); render() } catch (e) { lock(String(e)) } } });

/* ---------- sidebar ---------- */
function filtered() {
  const q = S.q.trim().toLowerCase();
  return V.entries.filter(e =>
    (S.view === 'all' || (S.view === 'fav' && e.favorite) || (S.view === 'weak' && e.weak) || (S.view === 'reused' && e.reused) || (S.view === 'tag' && e.tags.includes(S.tag))) &&
    (!q || [e.title, e.username, e.url, e.tags.join(' ')].join(' ').toLowerCase().includes(q))
  ).sort((a, b) => a.title.localeCompare(b.title, undefined, { sensitivity: 'base' }));
}
function renderSide() {
  const E = V.entries, n = f => E.filter(f).length;
  const items = [
    ['all', 'all', 'All items', E.length, ''],
    ['fav', 'star', 'Favorites', n(e => e.favorite), ''],
    ['weak', 'weak', 'Weak', n(e => e.weak), 'bad'],
    ['reused', 'reused', 'Reused', n(e => e.reused), 'bad']
  ];
  $('#nav').innerHTML = items.map(([v, i, l, c, cls]) =>
    `<button class="nav${S.view === v ? ' on' : ''}" data-view="${v}">${ico(i)}${l}<span class="n ${c && cls}">${c || ''}</span></button>`).join('');
  const tags = [...new Set(E.flatMap(e => e.tags))].sort();
  $('#tags').innerHTML = tags.length ? `<div class="side-h">Tags</div>` + tags.map(t =>
    `<button class="nav${S.view === 'tag' && S.tag === t ? ' on' : ''}" data-view="tag" data-tag="${esc(t)}">${ico('tag')}${esc(t)}</button>`).join('') : '';
  $('#navBottom').innerHTML = [['gen', 'gen', 'Generator'], ['settings', 'settings', 'Settings']].map(([v, i, l]) =>
    `<button class="nav${S.view === v ? ' on' : ''}" data-view="${v}">${ico(i)}${l}</button>`).join('') +
    `<button class="nav" id="lockBtn" title="Lock (Ctrl+L)">${ico('lock')}Lock</button>`;
}
document.querySelector('aside').addEventListener('click', e => {
  if (e.target.closest('#lockBtn')) return lock();
  const b = e.target.closest('[data-view]'); if (!b) return;
  S.view = b.dataset.view; S.tag = b.dataset.tag || null; S.edit = null; S.reveal = null;
  if (S.view !== 'gen' && S.view !== 'settings') { const l = filtered(); if (!l.some(x => x.id === S.sel)) S.sel = l[0]?.id ?? null }
  $('#app').classList.remove('showing');
  render();
});

/* ---------- list ---------- */
function renderList() {
  const L = filtered();
  $('#list').innerHTML = L.length ? L.map(e => `
    <div class="row${e.id === S.sel ? ' on' : ''}" data-id="${esc(e.id)}" tabindex="0">
      <div class="av">${avatar(e.title)}</div>
      <div><b>${esc(e.title)}</b><small>${esc(e.username || host(e.url) || '—')}</small></div>
      ${e.weak || e.reused ? `<span class="dot" title="${e.weak ? 'Weak' : 'Reused'} password"></span>` : '<span></span>'}
    </div>`).join('')
    : `<div class="empty">${V.entries.length ? 'Nothing here' : 'No items yet'}</div>`;
}
$('#list').addEventListener('click', e => {
  const r = e.target.closest('.row'); if (!r) return;
  S.sel = r.dataset.id; S.edit = null; S.reveal = null;
  $('#app').classList.add('showing');
  renderList(); renderDetail();
});
$('#list').addEventListener('keydown', e => {
  const rows = [...document.querySelectorAll('.row')], i = rows.indexOf(e.target);
  if (e.key === 'Enter' && i >= 0) e.target.click();
  if ((e.key === 'ArrowDown' || e.key === 'ArrowUp') && i >= 0) { e.preventDefault(); const n = rows[i + (e.key === 'ArrowDown' ? 1 : -1)]; if (n) { n.focus(); n.click() } }
});
$('#q').addEventListener('input', e => { S.q = e.target.value; renderList() });
$('#newBtn').innerHTML = ico('plus');
$('#newBtn').addEventListener('click', () => newItem());
function newItem(pre = {}) {
  if (!V) return;
  if (S.view === 'gen' || S.view === 'settings') S.view = 'all';
  S.sel = null; S.edit = { id: null, title: '', username: '', password: pre.password || '', url: '', notes: '', tags: [], favorite: false };
  $('#app').classList.add('showing');
  render();
  setTimeout(() => $('#eTitle')?.focus(), 30);
}

/* ---------- detail ---------- */
function renderDetail() {
  const d = $('#detail');
  if (S.edit) return renderEdit();
  const e = V.entries.find(x => x.id === S.sel);
  if (!e) { d.innerHTML = `<div class="empty" style="padding-top:30vh">${V.entries.length ? 'Select an item' : 'Press + to add your first login'}</div>`; return }
  const pw = S.reveal?.id === e.id ? `<span class="pw">${colorize(S.reveal.pw)}</span>` : (e.hasPassword ? '<span class="pw mute">••••••••••••</span>' : '<span class="mute">—</span>');
  const h = host(e.url);
  d.innerHTML = `<div class="pane">
    <div class="dh">
      <button class="icon back" data-a="back" aria-label="Back">${ico('back')}</button>
      <div class="av">${avatar(e.title)}</div><h2>${esc(e.title)}</h2>
      <div class="acts">
        <button class="icon${e.favorite ? ' on' : ''}" data-a="fav" aria-label="Favorite" title="Favorite">${ico('star')}</button>
        <button class="btn" data-a="edit">Edit</button>
      </div>
    </div>
    <div class="f"><span>Username</span><span class="v">${esc(e.username) || '<span class="mute">—</span>'}</span>
      <span class="tools">${e.username ? `<button class="icon" data-a="cu" title="Copy username" aria-label="Copy username">${ico('copy')}</button>` : ''}</span></div>
    <div class="f"><span>Password</span><span class="v">${pw}</span>
      <span class="tools">${e.hasPassword ? `<button class="icon${S.reveal?.id === e.id ? ' on' : ''}" data-a="reveal" title="Show" aria-label="Show password">${ico('eye')}</button><button class="icon" data-a="cp" title="Copy password" aria-label="Copy password">${ico('copy')}</button>` : ''}</span></div>
    ${e.hasPassword ? `<div class="strength"><span></span><div class="meter"><i class="${e.weak ? 'weak' : ''}" style="width:${Math.min(100, e.bits / 1.2)}%"></i></div><small>${e.weak ? 'Weak' : e.bits >= 100 ? 'Very strong' : e.bits >= 80 ? 'Strong' : 'Good'}${e.reused ? ' · reused' : ''}</small></div>` : ''}
    ${e.url ? `<div class="f"><span>Website</span><span class="v"><a href="#" data-a="open">${esc(h)}</a></span><span class="tools"><button class="icon" data-a="open" title="Open" aria-label="Open website">${ico('open')}</button></span></div>` : ''}
    ${e.tags.length ? `<div class="f"><span>Tags</span><span class="v">${e.tags.map(t => `<span class="chip">${esc(t)}</span>`).join('')}</span><span></span></div>` : ''}
    ${e.notes ? `<div class="f top"><span>Notes</span><span class="v notes">${esc(e.notes)}</span><span></span></div>` : ''}
    ${e.history.length ? `<details class="f-hist" style="margin-top:12px"><summary>${e.history.length} previous password${e.history.length > 1 ? 's' : ''}</summary>
      <ul class="hist">${e.history.map((t, i) => `<li><span>Changed ${esc(fmtDate(t))}</span><button class="icon" data-a="ch" data-i="${i}" title="Copy" aria-label="Copy previous password">${ico('copy')}</button></li>`).join('')}</ul></details>` : ''}
    <div class="meta">Edited ${esc(fmtDate(e.updated))} · created ${esc(fmtDate(e.created))}</div>
  </div>`;
}
function colorize(p) { return [...p].map(c => /\d/.test(c) ? `<span class="d">${esc(c)}</span>` : /[A-Za-z]/.test(c) ? esc(c) : `<span class="s">${esc(c)}</span>`).join('') }

$('#detail').addEventListener('click', async ev => {
  const b = ev.target.closest('[data-a]'); if (!b) return;
  ev.preventDefault();
  const e = V.entries.find(x => x.id === S.sel);
  const a = b.dataset.a;
  try {
    if (a === 'back') { $('#app').classList.remove('showing'); S.edit = null; return render() }
    if (!S.edit && !e) return;
    if (a === 'fav') { V = await call('set_favorite', { id: e.id, favorite: !e.favorite }); return render() }
    if (a === 'edit') { $('#app').classList.add('showing'); const pw = e.hasPassword ? await call('get_secret', { id: e.id }) : ''; S.edit = { ...e, password: pw }; return renderDetail() }
    if (a === 'cu') return copyField(e.id, 'username', 'Username');
    if (a === 'cp') return copyField(e.id, 'password', 'Password');
    if (a === 'ch') return copyField(e.id, 'history:' + b.dataset.i, 'Previous password');
    if (a === 'reveal') { S.reveal = S.reveal?.id === e.id ? null : { id: e.id, pw: await call('get_secret', { id: e.id }) }; return renderDetail() }
    if (a === 'open') return openUrl(e.url);
  } catch (err) { fail(err) }
});

async function openUrl(u) {
  const url = /^[a-z]+:\/\//i.test(u) ? u : 'https://' + u;
  if (!/^https?:\/\//i.test(url)) return;
  if (T) { try { await T.core.invoke('plugin:opener|open_url', { url }) } catch (e) { fail(e) } }
  else window.open(url, '_blank', 'noopener');
}

/* ---------- edit ---------- */
function renderEdit() {
  const e = S.edit;
  $('#detail').innerHTML = `<form class="pane" id="editForm" novalidate>
    <div class="dh">
      <button type="button" class="icon back" data-a="back" aria-label="Back">${ico('back')}</button>
      <div class="av">${avatar(e.title)}</div>
      <input type="text" id="eTitle" value="${esc(e.title)}" placeholder="Title" aria-label="Title" style="font-size:18px;font-weight:600;height:40px">
    </div>
    <div class="f"><span>Username</span><input type="text" id="eUser" value="${esc(e.username)}" autocomplete="off" spellcheck="false" aria-label="Username"><span></span></div>
    <div class="f"><span>Password</span><input type="text" id="ePass" class="pw" value="${esc(e.password)}" autocomplete="off" spellcheck="false" aria-label="Password">
      <span class="tools"><button type="button" class="icon" id="eGen" title="Generate" aria-label="Generate password">${ico('dice')}</button></span></div>
    <div class="strength"><span></span><div class="meter"><i id="eBar"></i></div><small id="eGrade"></small></div>
    <div class="f"><span>Website</span><input type="text" id="eUrl" value="${esc(e.url)}" placeholder="example.com" autocomplete="off" spellcheck="false" aria-label="Website"><span></span></div>
    <div class="f"><span>Tags</span><input type="text" id="eTags" value="${esc(e.tags.join(', '))}" placeholder="work, finance" autocomplete="off" aria-label="Tags"><span></span></div>
    <div class="f top"><span>Notes</span><textarea id="eNotes" aria-label="Notes">${esc(e.notes)}</textarea><span></span></div>
    <div class="foot">
      ${e.id ? '<button type="button" class="btn text bad sp" id="eDel">Delete</button>' : '<span class="sp"></span>'}
      <button type="button" class="btn" id="eCancel">Cancel</button>
      <button class="btn pri">Save</button>
    </div>
  </form>`;
  const meter = async () => {
    const v = $('#ePass').value, r = v ? await call('estimate', { password: v }) : { bits: 0, grade: '' };
    $('#eBar').style.width = Math.min(100, r.bits / 1.2) + '%'; $('#eBar').classList.toggle('weak', !!v && r.bits < 60);
    $('#eGrade').textContent = v ? r.grade : '';
  };
  meter();
  $('#ePass').addEventListener('input', meter);
  $('#eGen').onclick = async () => { $('#ePass').value = (await call('generate', { options: S.gen })).password; meter() };
  $('#eCancel').onclick = () => { S.edit = null; if (!S.sel) $('#app').classList.remove('showing'); render() };
  $('#eDel')?.addEventListener('click', async () => {
    if (!await confirmBox('Delete this item?', `“${e.title}” will be removed from the vault.`, 'Delete', true)) return;
    try {
      V = await call('delete_entry', { id: e.id }); S.edit = null; S.sel = null; $('#app').classList.remove('showing'); render();
      toast('Item deleted', 'Undo', async () => { try { V = await call('restore_entry'); S.sel = e.id; render() } catch (x) { fail(x) } });
    } catch (x) { fail(x) }
  });
  $('#editForm').addEventListener('submit', async ev => {
    ev.preventDefault();
    const input = {
      id: e.id || null, title: $('#eTitle').value.trim(), username: $('#eUser').value, password: $('#ePass').value,
      url: $('#eUrl').value, notes: $('#eNotes').value, tags: $('#eTags').value.split(',').map(s => s.trim()).filter(Boolean), favorite: !!e.favorite
    };
    if (!input.title) { $('#eTitle').focus(); return toast('Give the item a title') }
    try { const [id, view] = await call('save_entry', { input }); V = view; S.sel = id; S.edit = null; S.reveal = null; render(); toast('Saved') } catch (x) { fail(x) }
  });
}

/* ---------- generator ---------- */
function setFs(p) {
  const out = $('#genOut'); if (!out) return;
  const w = out.clientWidth || 560, n = p.length;
  out.style.setProperty('--fs', Math.max(16, Math.min(34, (2 * w) / (n * 0.62))).toFixed(1) + 'px');
}
async function regen(keep) {
  S.gen.length = Math.max(4, Math.min(128, Math.round(+S.gen.length) || 16));
  if (keep && S.cur) { S.recent.unshift(S.cur.password); S.recent = S.recent.slice(0, 5) }
  S.cur = await call('generate', { options: S.gen });
  try { localStorage.setItem('sekra.gen', JSON.stringify(S.gen)) } catch {}
  drawGen();
}
function crack(bits) {
  const s = 2 ** (bits - 1) / 1e11, Y = 31557600;
  if (s < 1) return 'instantly';
  if (s > Y * 1e12) return 'trillions of years';
  for (const [k, n] of [[Y * 1e9, 'billion years'], [Y * 1e6, 'million years'], [Y * 1e3, 'thousand years'], [Y, 'years'], [86400, 'days'], [3600, 'hours'], [60, 'minutes'], [1, 'seconds']])
    if (s >= k) return '~' + Math.round(s / k) + ' ' + n;
}
function renderGen() {
  $('#page').innerHTML = `<div class="pane">
    <h1>Generator</h1>
    <div class="gen-out" id="genOut" aria-live="polite"></div>
    <div class="gen-actions">
      <button class="btn pri" id="gRegen">${ico('dice')}Regenerate</button>
      <button class="btn" id="gCopy">${ico('copy')}Copy</button>
      <button class="btn" id="gSave">${ico('plus')}Save as item</button>
    </div>
    <div class="gen-strength"><span id="gGrade"></span><span id="gBits"></span></div>
    <div class="meter"><i id="gBar"></i></div>
    <div style="margin-top:28px">
      <div class="gen-len"><input type="range" id="gLen" min="4" max="64" aria-label="Length"><input type="number" id="gLenN" min="4" max="128" aria-label="Length"></div>
      <div class="presets" id="gPresets"></div>
    </div>
    <div class="gen-more">
      <details><summary>Options</summary><div class="in">
        <label class="check"><input type="checkbox" id="gLook"> Avoid look-alike characters (l I 1 O 0 o |)</label>
        <div><div class="mute" style="font-size:13px;margin-bottom:6px">Symbols</div><input type="text" id="gSym" class="mono" spellcheck="false" autocomplete="off" aria-label="Symbols"></div>
      </div></details>
      <details><summary>How it’s built</summary><div class="in" id="gHow"></div></details>
      <details id="gRecentD"><summary>Recent</summary><div class="in"><ul class="recent" id="gRecent"></ul></div></details>
    </div>
  </div>`;
  $('#gRegen').onclick = () => regen(true);
  $('#gCopy').onclick = () => copyText(S.cur.password);
  $('#gSave').onclick = () => newItem({ password: S.cur.password });
  $('#gLen').oninput = e => { S.gen.length = +e.target.value; regen(false) };
  $('#gLenN').onchange = e => { S.gen.length = +e.target.value; regen(false) };
  $('#gPresets').onclick = e => { const b = e.target.closest('[data-n]'); if (b) { S.gen.length = +b.dataset.n; regen(false) } };
  $('#gLook').onchange = e => { S.gen.avoidLookalikes = e.target.checked; regen(false) };
  $('#gSym').oninput = e => { S.gen.symbols = e.target.value; regen(false) };
  $('#gSym').onblur = e => { if (!e.target.value.trim()) { S.gen.symbols = DEF_SYM; regen(false) } };
  $('#gRecent').onclick = e => { const b = e.target.closest('[data-r]'); if (b) copyText(S.recent[+b.dataset.r]) };
  regen(false);
}
function drawGen() {
  const g = S.gen, c = S.cur, full = Math.floor(g.length / 4), rem = g.length % 4;
  const out = $('#genOut'); if (!out) return;
  out.innerHTML = colorize(c.password); setFs(c.password);
  $('#gGrade').textContent = c.grade; $('#gBits').textContent = `${c.bits} bits`;
  $('#gBar').style.width = Math.min(100, c.bits / 1.28) + '%'; $('#gBar').classList.toggle('weak', c.bits < 60);
  $('#gLen').value = Math.min(g.length, 64);
  if (document.activeElement !== $('#gLenN')) $('#gLenN').value = g.length;
  $('#gPresets').innerHTML = [8, 12, 16, 20, 24, 32, 64].map(n => `<button class="preset${g.length === n ? ' on' : ''}" data-n="${n}">${n}</button>`).join('');
  $('#gLook').checked = !!g.avoidLookalikes;
  if (document.activeElement !== $('#gSym')) $('#gSym').value = g.symbols;
  $('#gHow').innerHTML = `<div class="comp"><b>${full} ×</b><span class="k">a</span><span class="k">A</span><span class="k" style="color:var(--dig)">1</span><span class="k" style="color:var(--sym)">#</span>${rem ? `<span class="mute">+ ${rem}</span>` : ''}<span class="mute">→ shuffled</span></div>
    <div class="mute">${c.counts[0]} lowercase · ${c.counts[1]} uppercase · ${c.counts[2]} digits · ${c.counts[3]} symbols. About ${esc(crack(c.bits))} to crack at 100 billion guesses a second.</div>`;
  $('#gRecentD').classList.toggle('hide', !S.recent.length);
  $('#gRecent').innerHTML = S.recent.map((p, i) => `<li><span>${esc(p)}</span><button class="icon" data-r="${i}" aria-label="Copy">${ico('copy')}</button></li>`).join('');
}
addEventListener('resize', () => S.cur && setFs(S.cur.password));

/* ---------- settings ---------- */
async function renderSettings() {
  const st = V.settings;
  const opt = (list, val) => list.map(([v, l]) => `<option value="${v}"${+val === v ? ' selected' : ''}>${l}</option>`).join('');
  $('#page').innerHTML = `<div class="pane">
    <h1>Settings</h1>
    <div class="sec"><h3>Security</h3>
      <div class="set"><span>Lock after inactivity</span><select id="sLock" aria-label="Lock after inactivity">${opt([[1, '1 minute'], [5, '5 minutes'], [15, '15 minutes'], [30, '30 minutes'], [60, '1 hour'], [0, 'Never']], st.autoLockMinutes)}</select></div>
      <div class="set"><span>Clear copied passwords</span><select id="sClip" aria-label="Clear copied passwords">${opt([[10, 'After 10 seconds'], [30, 'After 30 seconds'], [60, 'After 1 minute'], [0, 'Never']], st.clipboardSeconds)}</select></div>
      <div class="set"><span>Master password</span><button class="btn" id="sMaster">Change</button></div>
      <form class="inline-form hide" id="sMasterForm" novalidate>
        <input type="password" id="cOld" placeholder="Current master password" autocomplete="current-password" aria-label="Current master password">
        <input type="password" id="cNew" placeholder="New master password" autocomplete="new-password" aria-label="New master password">
        <input type="password" id="cNew2" placeholder="Repeat new master password" autocomplete="new-password" aria-label="Repeat new master password">
        <p class="err" id="cErr"></p>
        <div><button class="btn pri" id="cBtn">Change master password</button></div>
      </form>
    </div>
    <div class="sec"><h3>Browser extension</h3>
      <div id="sBrowsers" class="mute" style="padding:8px 0">Checking…</div>
      <div class="set"><span><span>Connect browsers</span><small>Lets the Sekra extension use this vault. Run again after installing a new browser.</small></span><button class="btn" id="sConnect">Connect</button></div>
    </div>
    <div class="sec"><h3>Backup</h3>
      <div class="set"><span><span>Export</span><small>A copy of the encrypted vault file.</small></span><button class="btn" id="sExport">Export…</button></div>
      <div class="set"><span><span>Import</span><small>Adds items from a Sekra or KeyKeeper backup.</small></span><button class="btn" id="sImport">Import…</button></div>
      <div class="set"><span><span>Vault file</span><small class="mono">${esc(V.path)}</small></span></div>
    </div>
    <div class="sec"><h3>Danger zone</h3>
      <div class="set"><span><span>Delete vault</span><small>Removes the vault file from this computer.</small></span><button class="btn bad" id="sWipe">Delete…</button></div>
    </div>
    <div class="meta">Sekra 1.0.0 · MIT License</div>
  </div>`;
  const saveSettings = async () => {
    try { V = await call('update_settings', { settings: { autoLockMinutes: +$('#sLock').value, clipboardSeconds: +$('#sClip').value } }); toast('Saved') } catch (e) { fail(e) }
  };
  $('#sLock').onchange = saveSettings; $('#sClip').onchange = saveSettings;
  $('#sMaster').onclick = () => { $('#sMasterForm').classList.toggle('hide'); $('#cOld').focus() };
  $('#sMasterForm').onsubmit = async e => {
    e.preventDefault();
    const n = $('#cNew').value, er = $('#cErr');
    if (n.length < 8) return er.textContent = 'Use at least 8 characters';
    if (n !== $('#cNew2').value) return er.textContent = 'The new passwords don’t match';
    $('#cBtn').disabled = true;
    try { await call('change_master', { current: $('#cOld').value, new: n }); $('#sMasterForm').reset(); $('#sMasterForm').classList.add('hide'); er.textContent = ''; toast('Master password changed') }
    catch (x) { er.textContent = String(x?.message ?? x) }
    finally { $('#cBtn').disabled = false }
  };
  const drawBrowsers = list => {
    const shown = list.filter(b => b.installed || b.connected);
    $('#sBrowsers').innerHTML = shown.length ? shown.map(b => `<div class="browser"><i class="${b.connected ? 'ok' : ''}"></i><span>${esc(b.name)}</span><span class="mute" style="margin-left:auto">${b.connected ? 'Connected' : 'Not connected'}</span></div>`).join('') : 'No supported browser found';
  };
  call('browsers').then(drawBrowsers, fail);
  $('#sConnect').onclick = async () => { try { drawBrowsers(await call('connect_browsers')); toast('Browsers connected. Restart the browser if the extension was open.') } catch (e) { fail(e) } };
  $('#sExport').onclick = async () => {
    if (!T) return toast('Export works in the desktop app');
    const d = new Date(), z = n => String(n).padStart(2, '0');
    try {
      const dest = await T.core.invoke('plugin:dialog|save', { options: { defaultPath: `sekra-backup-${d.getFullYear()}-${z(d.getMonth() + 1)}-${z(d.getDate())}.sekra`, filters: [{ name: 'Sekra backup', extensions: ['sekra'] }] } });
      if (dest) { await call('export_backup', { dest }); toast('Backup saved') }
    } catch (e) { fail(e) }
  };
  $('#sImport').onclick = async () => {
    if (!T) return toast('Import works in the desktop app');
    try {
      const src = await T.core.invoke('plugin:dialog|open', { options: { multiple: false, directory: false, filters: [{ name: 'Backups', extensions: ['sekra', 'json'] }] } });
      if (!src) return;
      const master = await askPassword('Import backup', 'Enter the master password the backup was made with.');
      if (master == null) return;
      const n = await call('import_backup', { src, master }); V = await call('list'); render(); toast(`Imported ${n} item${n === 1 ? '' : 's'}`);
    } catch (e) { fail(e) }
  };
  $('#sWipe').onclick = async () => {
    if (!await confirmBox('Delete the vault?', 'All items are permanently removed from this computer. Export a backup first if you might need them. This can’t be undone.', 'Delete vault', true)) return;
    try { await call('delete_vault'); V = null; await showGate(); toast('Vault deleted') } catch (e) { fail(e) }
  };
}

/* ---------- render ---------- */
function render() {
  if (!V) return;
  renderSide();
  const page = S.view === 'gen' || S.view === 'settings';
  $('#app').classList.toggle('wide', page);
  $('#listcol').classList.toggle('hide', page);
  $('#detail').classList.toggle('hide', page);
  $('#page').classList.toggle('hide', !page);
  if (S.view === 'gen') return renderGen();
  if (S.view === 'settings') return renderSettings();
  if (!S.sel && !S.edit) S.sel = filtered()[0]?.id ?? null;
  renderList(); renderDetail();
}

addEventListener('keydown', e => {
  const mod = e.ctrlKey || e.metaKey;
  if (!V) return;
  if (mod && e.key.toLowerCase() === 'l') { e.preventDefault(); lock() }
  else if (mod && e.key.toLowerCase() === 'n') { e.preventDefault(); newItem() }
  else if ((mod && e.key.toLowerCase() === 'f') || (e.key === '/' && !e.target.closest('input,textarea,select'))) {
    e.preventDefault(); if (S.view === 'gen' || S.view === 'settings') { S.view = 'all'; render() } $('#q').focus()
  } else if (e.key === 'Escape' && S.edit && !$('#dlg').open) { S.edit = null; render() }
});

showGate().catch(fail);
}
