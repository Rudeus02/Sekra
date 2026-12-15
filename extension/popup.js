const $ = s => document.querySelector(s);
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const cap = s => s ? s[0].toUpperCase() + s.slice(1) : s;
const COPY = '<svg viewBox="0 0 24 24"><rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15V5a1 1 0 0 1 1-1h9"/></svg>';
const USER = '<svg viewBox="0 0 24 24"><circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/></svg>';

async function call(cmd, args = {}) {
  const r = await chrome.runtime.sendMessage({ type: 'call', cmd, args });
  if (!r?.ok) throw new Error(cap(r?.error || 'No answer from Sekra'));
  return r.data;
}

let tab = null, gen = { length: 20, avoidLookalikes: false, symbols: '' }, genPw = '';
let tT;
function toast(t) { const el = $('#toast'); el.textContent = t; el.classList.remove('hide'); clearTimeout(tT); tT = setTimeout(() => el.classList.add('hide'), 2200) }
function show(id) { for (const v of ['#vNoApp', '#vNoVault', '#vLocked', '#vOpen']) $(v).classList.toggle('hide', v !== id); $('#lockBtn').classList.toggle('hide', id !== '#vOpen') }
const pageHost = () => { try { return new URL(tab.url).hostname.replace(/^www\./, '') } catch { return '' } };
const isWeb = () => /^https?:/.test(tab?.url || '');

/* ---- filling the page ---- */
function fillPage(user, pass) {
  const visible = e => { const r = e.getBoundingClientRect(), s = getComputedStyle(e); return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none' && !e.disabled && !e.readOnly };
  const set = (el, v) => {
    el.focus();
    const setter = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(el), 'value')?.set;
    setter ? setter.call(el, v) : (el.value = v);
    el.dispatchEvent(new Event('input', { bubbles: true }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
  };
  const all = [...document.querySelectorAll('input')];
  const pw = all.filter(e => e.type === 'password' && visible(e));
  const texts = all.filter(e => /^(text|email|tel|)$/.test(e.type) && visible(e));
  let n = 0;
  if (pass && pw.length) {
    set(pw[0], pass); n++;
    if (pw[1] && /new|confirm|repeat|again/i.test(pw[1].name + pw[1].id + pw[1].autocomplete)) set(pw[1], pass);
  }
  if (user) {
    let u = null;
    if (pw[0]) for (let i = all.indexOf(pw[0]) - 1; i >= 0; i--) if (texts.includes(all[i])) { u = all[i]; break }
    if (!u) u = texts.find(e => /user|email|login|account|name/i.test(e.name + e.id + e.autocomplete + e.placeholder)) || (pw.length ? null : texts[0]);
    if (u) { set(u, user); n++ }
  }
  return n;
}

async function fill(user, pass) {
  if (!isWeb()) return toast('Open a website to fill');
  const res = await chrome.scripting.executeScript({ target: { tabId: tab.id, allFrames: true }, func: fillPage, args: [user, pass] });
  const n = res.reduce((s, r) => s + (r.result || 0), 0);
  if (n) window.close(); else toast('No login form found on this page');
}

/* ---- lists ---- */
function rows(list, empty) {
  return list.length ? list.map(e => `
    <div class="item" data-id="${esc(e.id)}">
      <div class="av">${esc((e.title || '?')[0].toUpperCase())}</div>
      <div><b>${esc(e.title)}</b><small>${esc(e.username || e.url)}</small></div>
      <div class="acts">
        <button class="icon" data-a="u" title="Copy username" aria-label="Copy username">${USER}</button>
        <button class="icon" data-a="p" title="Copy password" aria-label="Copy password">${COPY}</button>
        <button class="fill" data-a="fill">Fill</button>
      </div>
    </div>`).join('') : `<div class="none">${empty}</div>`;
}
async function onList(e) {
  const b = e.target.closest('[data-a]'), it = e.target.closest('.item');
  if (!b || !it) return;
  try {
    if (b.dataset.a === 'fill') { const d = await call('fill', { id: it.dataset.id }); await fill(d.username, d.password) }
    else { const r = await call('copy', { id: it.dataset.id, field: b.dataset.a === 'u' ? 'username' : 'password' }); toast(r.seconds ? `Copied · clears in ${r.seconds}s` : 'Copied') }
  } catch (x) { toast(x.message) }
}
$('#siteList').addEventListener('click', onList);
$('#allList').addEventListener('click', onList);

async function loadSite() {
  if (!isWeb()) { $('#siteList').innerHTML = '<div class="none">Not a website</div>'; $('#addBtn').classList.add('hide'); return }
  const list = await call('forSite', { url: tab.url });
  $('#siteList').innerHTML = rows(list, `No logins saved for ${esc(pageHost())}`);
}
let qT;
async function loadAll() { $('#allList').innerHTML = rows(await call('search', { query: $('#q').value }), 'Nothing found') }
$('#q').addEventListener('input', () => { clearTimeout(qT); qT = setTimeout(() => loadAll().catch(e => toast(e.message)), 120) });

/* ---- generator ---- */
async function regen() {
  genPw = (await call('generate', { options: gen })).password;
  $('#genOut').innerHTML = [...genPw].map(c => /\d/.test(c) ? `<span class="d">${esc(c)}</span>` : /[A-Za-z]/.test(c) ? esc(c) : `<span class="s">${esc(c)}</span>`).join('');
  $('#len').value = gen.length; $('#lenN').textContent = gen.length;
  chrome.storage.local.set({ gen });
}
$('#len').addEventListener('input', e => { gen.length = +e.target.value; regen() });
$('#regen').onclick = () => regen();
$('#genCopy').onclick = async () => { const r = await call('copyText', { text: genPw }); toast(`Copied · clears in ${r.seconds}s`) };
$('#genFill').onclick = () => fill('', genPw);

/* ---- tabs ---- */
document.querySelector('.tabs').addEventListener('click', e => {
  const b = e.target.closest('[data-tab]'); if (!b) return;
  document.querySelectorAll('.tabs button').forEach(x => x.classList.toggle('on', x === b));
  $('#tSite').classList.toggle('hide', b.dataset.tab !== 'site');
  $('#tAll').classList.toggle('hide', b.dataset.tab !== 'all');
  $('#tGen').classList.toggle('hide', b.dataset.tab !== 'gen');
  $('#tAdd').classList.add('hide');
  if (b.dataset.tab === 'all') { loadAll().catch(x => toast(x.message)); $('#q').focus() }
  if (b.dataset.tab === 'gen') regen().catch(x => toast(x.message));
});

/* ---- save a new login ---- */
$('#addBtn').onclick = async () => {
  $('#tAdd').classList.remove('hide'); $('#addBtn').classList.add('hide');
  $('#aPass').value = (await call('generate', { options: gen })).password;
  $('#aUser').focus();
};
$('#aGen').onclick = async () => { $('#aPass').value = (await call('generate', { options: gen })).password };
$('#aCancel').onclick = () => { $('#tAdd').classList.add('hide'); $('#addBtn').classList.remove('hide') };
$('#tAdd').addEventListener('submit', async e => {
  e.preventDefault();
  try {
    await call('save', { entry: { title: '', username: $('#aUser').value.trim(), password: $('#aPass').value, url: tab.url } });
    $('#tAdd').reset(); $('#aCancel').onclick(); await loadSite(); toast('Saved to Sekra');
  } catch (x) { toast(x.message) }
});

/* ---- unlock / lock ---- */
$('#vLocked').addEventListener('submit', async e => {
  e.preventDefault();
  const b = $('#unlockBtn'); b.disabled = true; b.textContent = 'Unlocking…'; $('#unlockErr').textContent = '';
  try { await call('unlock', { master: $('#master').value }); $('#master').value = ''; await openVault() }
  catch (x) { $('#unlockErr').textContent = x.message; $('#master').select() }
  finally { b.disabled = false; b.textContent = 'Unlock' }
});
$('#lockBtn').onclick = async () => { await call('lock').catch(() => {}); show('#vLocked'); $('#master').focus() };

async function openVault() { show('#vOpen'); await loadSite() }

(async () => {
  [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  $('#site').textContent = isWeb() ? pageHost() : 'Sekra';
  const saved = await chrome.storage.local.get('gen');
  if (saved.gen) gen = { ...gen, ...saved.gen };
  try {
    const st = await call('status');
    if (!st.exists) return show('#vNoVault');
    if (!st.unlocked) { show('#vLocked'); return $('#master').focus() }
    await openVault();
  } catch (e) {
    show('#vNoApp');
    $('#noAppDetail').textContent = e.message;
  }
})();
