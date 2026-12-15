// Keeps one connection to the Sekra desktop app (native messaging) and relays
// the popup's requests. The vault stays unlocked in the app's host process only
// while this connection is open; an alarm locks it after inactivity.

const HOST = 'io.github.rudeus02.sekra';
let port = null, seq = 0, lockMinutes = 5;
const pending = new Map();

function connect() {
  if (port) return port;
  port = chrome.runtime.connectNative(HOST);
  port.onMessage.addListener(m => {
    const p = pending.get(m.rid);
    if (!p) return;
    pending.delete(m.rid);
    m.ok ? p.resolve(m.data) : p.reject(new Error(m.error));
  });
  port.onDisconnect.addListener(() => {
    const reason = chrome.runtime.lastError?.message || 'Sekra closed the connection';
    for (const p of pending.values()) p.reject(new Error(reason));
    pending.clear();
    port = null;
  });
  return port;
}

function send(cmd, args = {}) {
  return new Promise((resolve, reject) => {
    let p;
    try { p = connect() } catch (e) { return reject(e) }
    const rid = ++seq;
    pending.set(rid, { resolve, reject });
    try { p.postMessage({ rid, cmd, ...args }) } catch (e) { pending.delete(rid); return reject(e) }
    setTimeout(() => { if (pending.delete(rid)) reject(new Error('Sekra did not answer')) }, 60000);
  });
}

function armLock() {
  chrome.alarms.clear('lock');
  if (lockMinutes > 0) chrome.alarms.create('lock', { delayInMinutes: lockMinutes });
}

chrome.alarms.onAlarm.addListener(a => {
  if (a.name === 'lock' && port) send('lock').catch(() => {});
});

chrome.runtime.onMessage.addListener((msg, sender, reply) => {
  if (sender.id !== chrome.runtime.id || msg?.type !== 'call') return;
  send(msg.cmd, msg.args)
    .then(data => {
      if (data && typeof data.autoLockMinutes === 'number') lockMinutes = data.autoLockMinutes;
      if (msg.cmd === 'lock') chrome.alarms.clear('lock'); else armLock();
      reply({ ok: true, data });
    })
    .catch(e => reply({ ok: false, error: String(e.message || e) }));
  return true;
});
