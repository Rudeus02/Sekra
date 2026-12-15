// Stand-in for the Rust backend so the interface can be previewed in a plain
// browser. The desktop app never uses it: there window.__TAURI__ exists.
(() => {
  if (window.__TAURI__) return;
  const LOWER = 'abcdefghijklmnopqrstuvwxyz', UPPER = LOWER.toUpperCase(), DIGITS = '0123456789', DEF = '!@#$%^&*()-_=+[]{};:,.?/~', LOOK = 'lIO0o1|';
  const rnd = n => { const lim = Math.floor(4294967296 / n) * n, a = new Uint32Array(1); let x; do { crypto.getRandomValues(a); x = a[0] } while (x >= lim); return x % n };
  const shuffle = a => { for (let i = a.length - 1; i > 0; i--) { const j = rnd(i + 1);[a[i], a[j]] = [a[j], a[i]] } return a };
  const pools = o => {
    const f = s => [...s].filter(c => !o.avoidLookalikes || !LOOK.includes(c)).join('');
    let sym = f([...new Set(o.symbols || '')].filter(c => c.trim() && !/[A-Za-z0-9]/.test(c)).join(''));
    return [f(LOWER), f(UPPER), f(DIGITS), sym || f(DEF)];
  };
  const gen = o => {
    const len = Math.max(4, Math.min(128, o.length | 0)), P = pools(o), g = [];
    for (let i = 0; i < Math.floor(len / 4); i++) g.push(0, 1, 2, 3);
    g.push(...shuffle([0, 1, 2, 3]).slice(0, len % 4));
    return shuffle(g.map(c => P[c][rnd(P[c].length)])).join('');
  };
  const lf = n => { let s = 0; for (let i = 2; i <= n; i++) s += Math.log2(i); return s };
  const genBits = o => {
    const len = Math.max(4, Math.min(128, o.length | 0)), P = pools(o), n = Array(4).fill(Math.floor(len / 4));
    for (let i = 0; i < len % 4; i++) n[i]++;
    let b = lf(len); n.forEach((k, i) => b += k * Math.log2(P[i].length) - lf(k));
    return b + (len % 4 ? Math.log2([1, 4, 6, 4][len % 4]) : 0);
  };
  const COMMON = ['password', 'passw', 'qwerty', 'summer', 'winter', 'spring', 'autumn', 'admin', 'welcome', 'letmein', 'dragon', 'monkey', 'football', 'iloveyou', 'sunshine', 'master', 'login', 'hello', 'test', 'love', 'user'];
  const est = p => {
    if (!p) return 0;
    let pool = 0; if (/[a-z]/.test(p)) pool += 26; if (/[A-Z]/.test(p)) pool += 26; if (/\d/.test(p)) pool += 10; if (/[^A-Za-z0-9]/.test(p)) pool += 32;
    let len = [...p].length; const low = p.toLowerCase();
    for (const w of COMMON) if (low.includes(w)) len -= w.length - 1;
    if (/(19|20)\d\d/.test(p)) len -= 3; if (/(.)\1\1/.test(p)) len -= 2;
    if (/(abc|bcd|cde|123|234|345|456|567|678|789|qwe|wer|asd|zxc)/i.test(p)) len -= 2;
    len = Math.max(1, Math.min(len, new Set(p).size * 2));
    return Math.log2(pool) * len;
  };
  const grade = b => b < 40 ? 'Weak' : b < 60 ? 'Fair' : b < 80 ? 'Good' : b < 100 ? 'Strong' : 'Very strong';

  const day = 864e5, now = Date.now();
  const mk = (title, username, url, password, tags = [], favorite = false, age = 10, notes = '') =>
    ({ id: Math.random().toString(16).slice(2), title, username, url, password, tags, favorite, notes, created: now - age * day * 3, updated: now - age * day, history: [] });
  const O = { length: 16, avoidLookalikes: false, symbols: DEF };
  let master = 'demo', unlocked = false, deleted = null, exists = true;
  let settings = { autoLockMinutes: 5, clipboardSeconds: 30 };
  let E = [
    mk('GitHub', 'alex.dev', 'github.com', gen(O), ['work', 'code'], true, 3, 'Recovery codes are printed and kept in the desk drawer.'),
    mk('Google', 'alex@example.com', 'accounts.google.com', gen({ ...O, length: 20 }), ['personal'], true, 40),
    mk('Online banking', 'alex.k', 'bank.example.com', gen({ ...O, length: 24 }), ['finance'], false, 12),
    mk('Streaming', 'alex@example.com', 'stream.example.com', 'Summer2024!', ['home'], false, 200),
    mk('Old forum', 'alex_k', 'forum.example.org', 'Summer2024!', [], false, 700),
    mk('Home Wi-Fi', 'Home-5G', '', gen({ ...O, length: 12 }), ['home'], false, 90),
    mk('Work VPN', 'a.koval', 'vpn.example.com', 'qwerty123', ['work'], false, 365),
    mk('Figma', 'alex@example.com', 'figma.com', gen(O), ['work'], false, 22),
    mk('Notion', 'alex@example.com', 'notion.so', gen(O), ['work'], false, 8)
  ];
  E[2].history = [{ password: gen(O), changed: now - 60 * day }];

  const view = () => {
    const count = {}; E.forEach(e => e.password && (count[e.password] = (count[e.password] || 0) + 1));
    return {
      settings: { ...settings }, path: '~/.local/share/Sekra/vault.sekra (preview)',
      entries: E.map(e => {
        const bits = Math.round(est(e.password));
        return { ...e, password: undefined, hasPassword: !!e.password, history: e.history.map(h => h.changed), weak: !!e.password && bits < 60, reused: !!e.password && count[e.password] > 1, bits };
      })
    };
  };
  const need = () => { if (!unlocked) throw 'The vault is locked' };
  const find = id => { const e = E.find(x => x.id === id); if (!e) throw 'Entry not found'; return e };
  const clip = async text => { try { await navigator.clipboard.writeText(text) } catch { throw 'The browser blocked copying in this preview' } };
  const wait = ms => new Promise(r => setTimeout(r, ms));

  const api = {
    status: () => ({ exists, unlocked, path: '' }),
    async create_vault({ master: m }) { await wait(300); master = m; E = []; exists = true; unlocked = true; return view() },
    async unlock({ master: m }) { await wait(350); if (m !== master) throw 'Wrong master password'; unlocked = true; return view() },
    lock: () => { unlocked = false },
    list: () => (need(), view()),
    get_secret: ({ id }) => (need(), find(id).password),
    save_entry({ input }) {
      need(); const t = Date.now();
      if (input.id) {
        const e = find(input.id);
        if (e.password && e.password !== input.password) e.history.unshift({ password: e.password, changed: t });
        Object.assign(e, input, { updated: t }); return [e.id, view()];
      }
      const e = { ...input, id: Math.random().toString(16).slice(2), created: t, updated: t, history: [] }; E.push(e); return [e.id, view()];
    },
    delete_entry({ id }) { need(); const i = E.findIndex(e => e.id === id); deleted = [i, E[i]]; E.splice(i, 1); return view() },
    restore_entry() { need(); if (!deleted) throw 'Nothing to restore'; E.splice(deleted[0], 0, deleted[1]); deleted = null; return view() },
    set_favorite({ id, favorite }) { need(); find(id).favorite = favorite; return view() },
    async copy_field({ id, field }) {
      need(); const e = find(id);
      const v = field === 'username' ? e.username : field === 'password' ? e.password : e.history[+field.split(':')[1]].password;
      await clip(v); return field === 'username' ? 0 : settings.clipboardSeconds;
    },
    async copy_text({ text }) { await clip(text); return settings.clipboardSeconds },
    generate({ options }) {
      const password = gen(options), counts = [0, 0, 0, 0], b = genBits(options);
      for (const c of password) counts[/[a-z]/.test(c) ? 0 : /[A-Z]/.test(c) ? 1 : /\d/.test(c) ? 2 : 3]++;
      return { password, bits: Math.round(b), grade: grade(b), counts };
    },
    estimate: ({ password }) => { const b = est(password); return { bits: Math.round(b), grade: grade(b) } },
    update_settings({ settings: s }) { need(); settings = { ...s }; return view() },
    change_master({ current, new: n }) { need(); if (current !== master) throw 'Wrong master password'; master = n },
    delete_vault() { E = []; exists = false; unlocked = false },
    browsers: () => [{ name: 'Google Chrome', installed: true, connected: false }, { name: 'Firefox', installed: true, connected: false }],
    connect_browsers() { throw 'Connecting browsers works in the desktop app' }
  };
  window.SekraMock = {
    async invoke(cmd, args) {
      if (!api[cmd]) throw `Unknown command ${cmd}`;
      return structuredClone(await api[cmd](args || {}));
    }
  };
})();
