// Renders the README screenshots with demo data into docs/screenshots/{en,de}/.
// Starts the vite dev server and headless Chrome (CDP, no npm packages). The Tauri API is replaced
// by a mock that returns the demo data below, so no Home Assistant and no real data is involved.
// Usage: node tools/make-screenshots.mjs   (CHROME=<path> if Chrome is not in a standard place)
import fs from 'node:fs';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import zlib from 'node:zlib';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const PORT = 1420; // vite.config.js uses a fixed port
const BROWSERS = [process.env.CHROME, '/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser',
  'C:/Program Files/Google/Chrome/Application/chrome.exe', '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'];
const browser = BROWSERS.find((b) => b && fs.existsSync(b));
if (!browser) { console.error('No Chrome found (set CHROME).'); process.exit(1); }

const now = Math.floor(Date.now() / 1000);
const ids = ['cpu_usage', 'memory_usage', 'last_boot', 'disk_usage', 'cpu_temperature', 'gpu_temperature', 'gpu_load', 'battery_level',
  'battery_charging', 'local_ip', 'network_received', 'network_sent', 'idle_time', 'user_active', 'camera_in_use', 'microphone_in_use',
  'session_locked', 'active_window', 'volume_level', 'volume_muted', 'now_playing'];
const groupOf = (id) => /^(battery)/.test(id) ? 'power' : /^(local_ip|network)/.test(id) ? 'network'
  : /^(idle|user|camera|micro|session|active|now)/.test(id) ? 'home_office' : 'system';
const on = new Set(['cpu_usage', 'memory_usage', 'last_boot', 'disk_usage', 'cpu_temperature', 'local_ip', 'idle_time', 'volume_level']);
const demoValues = { cpu_usage: [12, '%'], memory_usage: [48, '%'], last_boot: [new Date((now - 5 * 3600) * 1000).toISOString(), null, 'timestamp'],
  disk_usage: [63, '%'], cpu_temperature: [54, '°C'], local_ip: ['192.0.2.20'], idle_time: [42, 's'], volume_level: [35, '%'] };
const ENT = [['light.living_room', 'Living room', 'on'], ['light.desk', 'Desk lamp', 'off'], ['switch.coffee', 'Coffee machine', 'off'],
  ['cover.blinds', 'Blinds', 'open'], ['scene.movie_night', 'Movie night', 'scening'], ['fan.office', 'Office fan', 'on']];
const DEMO = {
  get_status: { ha_url: 'http://homeassistant.local:8123', device_name: 'Desktop-PC', notification_style: 'system', autostart: true,
    check_updates_on_start: true, allow_external_images: false, dashboard_enabled: true, tray_click: 'panel', tray_icon: 'color',
    configured: true, status: { sensors: { state: 'ok' }, push: { state: 'ok' } } },
  get_sensors: { sent_at: now - 20, sensors: Object.entries(demoValues).map(([unique_id, [state, unit_of_measurement, device_class]]) =>
    ({ unique_id, name: unique_id, state, unit_of_measurement, device_class })) },
  get_sensor_config: ids.map((id) => ({ id, group: groupOf(id), enabled: on.has(id), available: !/^battery/.test(id) })),
  get_commands_config: { enabled: { lock: true, volume: true }, custom: [] },
  get_favorites: ['light.living_room', 'light.desk', 'switch.coffee', 'cover.blinds', 'scene.movie_night', 'fan.office'],
  get_entities: ENT.map(([entity_id, name, state]) => ({ entity_id, domain: entity_id.split('.')[0], name, state })),
  get_search_entities: [...ENT, ['automation.night_mode', 'Night mode', 'on'], ['script.goodnight', 'Good night', 'off'], ['light.kitchen', 'Kitchen light', 'on'],
    ['media_player.tv', 'Living room TV', 'off']].map(([entity_id, name, state]) => ({ entity_id, domain: entity_id.split('.')[0], name, state })),
  get_notifications: [['Doorbell', 'Someone is at the door', 'door', 120], ['Washing machine', 'The cycle has finished', 'laundry', 900],
    ['Reminder', 'Water the plants', null, 7200]].map(([title, message, tag, age]) => ({ title, message, tag, time: now - age })),
};

// Injected before the page scripts: answers invoke() from DEMO and makes listen() a no-op.
const mock = (lang) => `
  Object.defineProperty(navigator, 'language', { get: () => '${lang}' });
  const demo = ${JSON.stringify(DEMO)};
  const cbs = {}, subs = {};
  window.__emit = (event, payload) => (subs[event] || []).forEach((id) => cbs[id]({ event, id, payload }));
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main', windowLabel: 'main' } },
    transformCallback: (cb) => { const id = Object.keys(cbs).length + 1; cbs[id] = cb; return id; },
    invoke: async (cmd, args) => cmd === 'plugin:event|listen' ? ((subs[args.event] ||= []).push(args.handler), 1) : cmd === 'plugin:app|version' ? '0.1.0'
      : cmd in demo ? demo[cmd] : cmd.startsWith('get_') ? null : undefined,
  };`;

const dashboardHtml = (lang) => {
  const de = lang === 'de';
  const tile = (n, s, on) => `<div class="t ${on ? 'on' : ''}"><b>${n}</b><span>${s}</span></div>`;
  return `<!doctype html><meta charset=utf-8><style>
  body{margin:0;font:14px "Noto Sans","DejaVu Sans",sans-serif;background:#111418;color:#e1e3e6}
  header{height:56px;background:#03a9f4;color:#fff;display:flex;align-items:center;padding:0 20px;font-size:20px}
  main{padding:20px;display:grid;grid-template-columns:repeat(3,1fr);gap:16px}
  .c{background:#1c1f24;border-radius:12px;padding:16px}.c h3{margin:0 0 12px;font-size:16px;font-weight:500}
  .t{display:flex;justify-content:space-between;padding:10px 12px;border-radius:8px;background:#262a30;margin-top:8px}
  .t.on{background:#4a3d12;color:#ffd75e}.t span{opacity:.75}.big{font-size:40px;margin:8px 0}
  .w{grid-column:span 2}.bar{height:8px;border-radius:4px;background:#262a30}.bar i{display:block;height:8px;width:62%;border-radius:4px;background:#03a9f4}
  </style><header>${de ? 'Zuhause' : 'Home'}</header><main>
  <div class="c"><h3>${de ? 'Wohnzimmer' : 'Living room'}</h3>${tile(de ? 'Deckenlicht' : 'Ceiling light', de ? 'An' : 'On', 1)}${tile(de ? 'Stehlampe' : 'Floor lamp', de ? 'Aus' : 'Off')}${tile(de ? 'Rollo' : 'Blinds', de ? 'Offen' : 'Open')}</div>
  <div class="c"><h3>${de ? 'Klima' : 'Climate'}</h3><div class="big">21.5 °C</div><span>${de ? 'Luftfeuchtigkeit' : 'Humidity'} 48 %</span></div>
  <div class="c"><h3>${de ? 'Energie' : 'Energy'}</h3><div class="big">1.2 kW</div><div class="bar"><i></i></div></div>
  <div class="c w"><h3>${de ? 'Büro' : 'Office'}</h3>${tile('Desktop-PC CPU', '12 %', 0)}${tile('Desktop-PC ' + (de ? 'Speicher' : 'Memory'), '48 %', 0)}${tile(de ? 'Schreibtischlampe' : 'Desk lamp', de ? 'Aus' : 'Off')}</div>
  <div class="c"><h3>${de ? 'Szenen' : 'Scenes'}</h3>${tile(de ? 'Filmabend' : 'Movie night', '', 0)}${tile(de ? 'Gute Nacht' : 'Good night', '', 0)}</div>
  </main>`;
};

// Packs PNG frames (Buffers of equal size) into an animated PNG; no encoder needed, PNG data is reused as is.
function apng(frames, delaysMs) {
  const crcT = Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
  const crc = (b) => { let c = 0xffffffff; for (const x of b) c = crcT[(c ^ x) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
  const chunk = (type, data) => { const h = Buffer.alloc(8); h.writeUInt32BE(data.length); h.write(type, 4);
    const t = Buffer.concat([h.subarray(4), data]); const e = Buffer.alloc(4); e.writeUInt32BE(crc(t)); return Buffer.concat([h, data, e]); };
  const chunks = (png) => { const out = []; for (let i = 8; i < png.length;) { const n = png.readUInt32BE(i); out.push([png.toString('latin1', i + 4, i + 8), png.subarray(i + 8, i + 8 + n)]); i += n + 12; } return out; };
  const parts = [Buffer.from([137, 80, 78, 71, 13, 10, 26, 10])];
  let seq = 0;
  frames.forEach((png, i) => {
    const cs = chunks(png);
    if (i === 0) { parts.push(chunk('IHDR', cs[0][1])); const a = Buffer.alloc(8); a.writeUInt32BE(frames.length); parts.push(chunk('acTL', a)); }
    const fc = Buffer.alloc(26); fc.writeUInt32BE(seq++); fc.writeUInt32BE(cs[0][1].readUInt32BE(0), 4); fc.writeUInt32BE(cs[0][1].readUInt32BE(4), 8);
    fc.writeUInt16BE(delaysMs[i], 20); fc.writeUInt16BE(1000, 22);
    parts.push(chunk('fcTL', fc));
    const idat = Buffer.concat(cs.filter(([t]) => t === 'IDAT').map(([, d]) => d));
    if (i === 0) parts.push(chunk('IDAT', idat));
    else { const f = Buffer.alloc(4); f.writeUInt32BE(seq++); parts.push(chunk('fdAT', Buffer.concat([f, idat]))); }
  });
  parts.push(chunk('IEND', Buffer.alloc(0)));
  return Buffer.concat(parts);
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const vite = spawn('npx', ['vite', 'dev'], { cwd: ROOT, stdio: 'ignore' });
const profile = path.join(ROOT, '.tools', 'chrome-shots');
fs.mkdirSync(profile, { recursive: true });
const dbg = 9600 + Math.floor(Math.random() * 300);
const chrome = spawn(browser, ['--headless=new', `--remote-debugging-port=${dbg}`, `--user-data-dir=${profile}`,
  '--no-first-run', '--disable-gpu', '--hide-scrollbars', 'about:blank'], { stdio: 'ignore' });
process.on('exit', () => { chrome.kill(); vite.kill(); });

try {
  for (let i = 0; i < 100; i++) { try { if ((await fetch(`http://127.0.0.1:${PORT}/`)).ok) break; } catch { await sleep(300); } }
  let targets;
  for (let i = 0; i < 50 && !targets; i++) { try { targets = await (await fetch(`http://127.0.0.1:${dbg}/json`)).json(); } catch { await sleep(200); } }
  const ws = new WebSocket(targets.find((t) => t.type === 'page').webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener('open', r));
  let id = 0; const pending = new Map();
  ws.addEventListener('message', (m) => { const d = JSON.parse(m.data);
    if (d.id && pending.has(d.id)) { const [res, rej] = pending.get(d.id); pending.delete(d.id); d.error ? rej(new Error(d.error.message)) : res(d.result); } });
  const cdp = (method, params = {}) => new Promise((res, rej) => { const n = ++id; pending.set(n, [res, rej]); ws.send(JSON.stringify({ id: n, method, params })); });
  const evalJs = (expression) => cdp('Runtime.evaluate', { expression, awaitPromise: true });
  await cdp('Page.enable');
  await cdp('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: 'dark' }] });

  const shot = async (lang, name, w, h, url, { html, click, run } = {}) => {
    await cdp('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
    const { identifier } = await cdp('Page.addScriptToEvaluateOnNewDocument', { source: mock(lang) });
    if (html) {
      const { frameTree } = await cdp('Page.getFrameTree');
      await cdp('Page.setDocumentContent', { frameId: frameTree.frame.id, html });
    } else {
      await cdp('Page.navigate', { url });
    }
    await sleep(2500);
    if (click) { await evalJs(`[...document.querySelectorAll('nav .item')].find((b) => b.textContent.trim() === ${JSON.stringify(click)})?.click()`); await sleep(600); }
    if (run) { await run(); await sleep(500); }
    const { data } = await cdp('Page.captureScreenshot', { format: 'png' });
    await cdp('Page.removeScriptToEvaluateOnNewDocument', { identifier });
    const out = path.join(ROOT, 'docs', 'screenshots', lang, `${name}.png`);
    fs.mkdirSync(path.dirname(out), { recursive: true });
    fs.writeFileSync(out, Buffer.from(data, 'base64'));
    console.log(`${path.relative(ROOT, out)} ${Math.round(fs.statSync(out).size / 1024)} KB`);
  };

  const base = `http://127.0.0.1:${PORT}`;
  for (const p of ['/flyout', '/']) { await cdp('Page.navigate', { url: base + p }); await sleep(6000); } // first requests make vite compile the pages
  for (const [lang, sensors] of [['en', 'Sensors'], ['de', 'Sensoren']]) {
    await shot(lang, 'panel', 400, 560, `${base}/flyout`);
    await shot(lang, 'settings', 1000, 760, `${base}/`, { click: sensors });
    await shot(lang, 'overlay', 640, 420, `${base}/overlay`, { run: () => evalJs(`document.querySelector('input')?.focus()`) });
    await shot(lang, 'dashboard', 800, 600, null, { html: dashboardHtml(lang) });
  }
  // Toast animation: empty, notification appears, second one stacks.
  const toast = (id, title, message, actions) => ({ id, title, message, tag: 't' + id, image_data: null, actions });
  const frames = [];
  const snap = async () => frames.push(Buffer.from((await cdp('Page.captureScreenshot', { format: 'png' })).data, 'base64'));
  await cdp('Emulation.setDeviceMetricsOverride', { width: 380, height: 250, deviceScaleFactor: 1, mobile: false });
  await cdp('Emulation.setDefaultBackgroundColorOverride', { color: { r: 27, g: 29, b: 33, a: 1 } });
  const { identifier } = await cdp('Page.addScriptToEvaluateOnNewDocument', { source: mock('en') });
  await cdp('Page.navigate', { url: `${base}/toast` });
  await sleep(2500);
  await snap();
  const emit = (t) => evalJs(`window.__emit('toast-show', ${JSON.stringify(t)})`);
  await emit(toast(1, 'Doorbell', 'Someone is at the door', [{ action: 'OPEN', title: 'Open door' }, { action: 'IGNORE', title: 'Ignore' }]));
  await sleep(500); await snap();
  await emit(toast(2, 'Washing machine', 'The cycle has finished', []));
  await sleep(500); await snap();
  const out = path.join(ROOT, 'docs', 'screenshots', 'en', 'toast.png');
  fs.writeFileSync(out, apng(frames, [700, 1800, 2200]));
  console.log(`${path.relative(ROOT, out)} ${Math.round(fs.statSync(out).size / 1024)} KB`);
  await cdp('Page.removeScriptToEvaluateOnNewDocument', { identifier });
} catch (e) {
  console.error(e);
  process.exitCode = 1;
}
process.exit();
