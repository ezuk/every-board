import { board, font, ico, phone, shoot } from './kit.mjs';
// Every game has a world of one hue: ground, board and pieces belong together.
const W = {
  chess: { bg: ['#FFB59A', '#F98F75'], light: '#FFF4EA', dark: '#E8765C', side: '#B9482F', line: '#E8765C' },
  draughts: { bg: ['#F6C6DC', '#EE9DC0'], light: '#FFF3F8', dark: '#D96A9A', side: '#A23B6B', line: '#D96A9A' },
  go: { bg: ['#CFE6D8', '#A3D0BA'], wood: '#F4D7A1', rim: '#EBC98B', side: '#C99B55', line: '#8F6A35' },
  backgammon: { bg: ['#FFD98A', '#F9BE4E'], side: '#A8432C' },
  checkers: { bg: ['#D9CFF8', '#B7A6EF'], side: '#8E7AD6' },
  hex: { bg: ['#BFE0F8', '#8CC3EE'], side: '#7FA5C9' },
  oware: { bg: ['#F7C3A0', '#EE9F70'], side: '#8A4B26' },
  four: { bg: ['#FFE07A', '#FFCB3D'], side: '#1F3FA8' },
  reversi: { bg: ['#B9E8DA', '#84D3BD'], side: '#0C6B57' },
  ur: { bg: ['#C4D2FB', '#97AEF4'], side: '#2E4596' },
  morris: { bg: ['#E3E0F2', '#C3BDE4'], paper: '#FFFFFF', side: '#A79FD0', line: '#6D62AE' },
  surakarta: { bg: ['#FAD0B8', '#F3AC88'], paper: '#FFF9F3', side: '#D38C66', line: '#B08A74' },
  tafl: { bg: ['#C9DDE6', '#9CC0D1'], wood: '#F1DDB9', rim: '#E2C797', side: '#B08C55', line: '#A5834E' },
  shogi: { bg: ['#F9D3C9', '#F2ACA0'], wood: '#F5D9A6', rim: '#EBC98B', side: '#C99B55', line: '#A07A41' },
  mehen: { bg: ['#F8E3A9', '#EFCB6C'], side: '#B58A33' },
  senet: { bg: ['#CDE9E4', '#9BD2CA'], cell: '#FFF6E2', side: '#C79A55', line: '#D9B77C' },
};
const INK = '#2B2140';
const look = (c, p, piece, g) => {
  const w = W[g];
  if (piece) {
    if (p === 'f') { const f = { fbf9f3: 'url(#w)', ffffff: 'url(#w)', '33353b': 'url(#k)', '000000': 'url(#k)', ff0000: 'url(#r)', fff500: 'url(#y)', '007fff': 'url(#bl)', f4ecd4: 'url(#w)', '9c3fa6': 'url(#v)', '2f5fb3': 'url(#bl)', c23a32: 'url(#r)', '3c9150': 'url(#gr)' }[c]; if (f) return f; }
    return { '1b1c1f': g === 'chess' || g === 'shogi' || g === 'senet' || g === 'tafl' ? '#7C5A6E' : 'transparent', '8f929b': g === 'chess' || g === 'tafl' || g === 'senet' ? '#8D7FB0' : 'transparent', c3c2be: '#D9CFE0', '66686c': '#5B4E7E', '404040': 'transparent', c6c6c7: 'transparent', '409fff': 'transparent', ff4040: 'transparent' }[c];
  }
  return { '98a886': w.dark, e0e3d3: w.light, '6f7f62': w.line ?? '#C9D6E4', c6cfb6: w.cell ?? '#fff', f2f1e6: w.paper, c9cfc0: w.paper, e4c48a: w.wood, a98d61: w.rim, '604a2e': w.line,
    '3d5a73': 'url(#blue)', e9eee6: W.four.bg[1], '349e34': '#1FA68A', '000000': g === 'reversi' ? '#17907A' : g === 'ur' ? '#2E4596' : INK, e6e6e6: '#FFFFFF', '820f11': '#F0563F', '0f4984': '#2F6FE4', ff0000: '#F0563F', '007fff': '#2F6FE4',
    d2e6ff: g === 'ur' ? '#F7F5FF' : '#FFFFFF', '78bef0': g === 'ur' ? '#B9C5F2' : '#D8D0F3', '823232': '#4B66C9', '7a4a2b': 'url(#bg)', d9be92: '#FFF3DC', '8c4a33': '#E8664A', f1e2c2: '#F7C97B',
    '6e5536': '#A65A2E', c89a62: 'url(#ow)', '947249': '#9C5429', '745939': '#8A4722', c0aa81: '#D9AC4E', '8b6b3c': '#C2923A', ebddba: '#FFF3D2', '654321': '#C08A3E', '3f7d50': '#22A287', b4532f: '#EF6A48', '3f4937': '#C09A5E',
    '00c800': '#2BB58A', ff00ff: '#EE6FA9', ffffff: '#FFFFFF' }[c];
};
const ball = (id, a, b, c) => `<radialGradient id="${id}" cx=".36" cy=".28" r=".85"><stop offset="0" stop-color="${a}"/><stop offset=".55" stop-color="${b}"/><stop offset="1" stop-color="${c}"/></radialGradient>`;
const defs = ball('w', '#FFFFFF', '#FBF6F4', '#DCCFD6') + ball('k', '#5A4B80', '#33284F', '#1E1633') + ball('r', '#FF8A70', '#F0563F', '#C93A26') + ball('y', '#FFF0A0', '#FFD338', '#EBAE12') + ball('bl', '#74A4FF', '#2F6FE4', '#1B4DB4') + ball('v', '#C99BF5', '#9A5FE0', '#7440B8') + ball('gr', '#74DDB4', '#2BB58A', '#168863')
  + `<linearGradient id="blue" x2="0" y2="1"><stop stop-color="#4672F2"/><stop offset="1" stop-color="#2B53D6"/></linearGradient><linearGradient id="bg" x2="0" y2="1"><stop stop-color="#D65B3E"/><stop offset="1" stop-color="#C24A2F"/></linearGradient><linearGradient id="ow" x2="0" y2="1"><stop stop-color="#E08B52"/><stop offset="1" stop-color="#CC733B"/></linearGradient>`;
const css = font('IS', '@fontsource-variable/instrument-sans/files/instrument-sans-latin-standard-normal.woff2', 'font-weight:400 700;font-stretch:75% 100%') + `
body{font:500 16px/1.4 IS,sans-serif;color:${INK};background:#E9E6EC;letter-spacing:-.005em}
:root{--rim:transparent;--role-recent:#FFD66Bcc;--role-selected:transparent;--role-target:${INK};--role-edge:#fff;--role-taken:#F0563F}
.phone,.desk{background:#fff;box-shadow:0 40px 80px -30px #2b214055,0 0 0 1px #2b21400d}
.w{background:linear-gradient(160deg,var(--a),var(--z))}
.b{filter:drop-shadow(0 1px 0 var(--s)) drop-shadow(0 1px 0 var(--s)) drop-shadow(0 1px 0 var(--s)) drop-shadow(0 14px 14px color-mix(in srgb,var(--s) 45%,transparent))}
.big .b{filter:drop-shadow(0 2px 0 var(--s)) drop-shadow(0 2px 0 var(--s)) drop-shadow(0 2px 0 var(--s)) drop-shadow(0 2px 0 var(--s)) drop-shadow(0 26px 26px color-mix(in srgb,var(--s) 55%,transparent))}
g[data-piece]{filter:drop-shadow(0 .9px .7px #2b214059)}
.b-go g[data-piece],.b-hex g[data-piece]{filter:drop-shadow(0 .6px .5px #2b214066)}
h1{font-weight:700;letter-spacing:-.035em;line-height:1.02}h2{font-weight:650;letter-spacing:-.025em;font-size:21px}
.q{color:#2b2140a6;font-weight:500}
.tile{border-radius:26px;overflow:hidden;position:relative;display:flex;align-items:center;justify-content:center}
.name{font-weight:650;letter-spacing:-.015em;margin-top:10px}.sub{font-size:13.500px;color:#2b214099}
.btn{display:inline-flex;align-items:center;justify-content:center;gap:9px;height:56px;border-radius:28px;background:${INK};color:#fff;font-weight:650;font-size:17px;padding:0 28px}
.round{width:44px;height:44px;border-radius:50%;display:grid;place-items:center;background:#2b21400d}
.chip{height:40px;border-radius:20px;padding:0 16px;display:inline-flex;align-items:center;background:#2b21400d;font-weight:600;font-size:15px;white-space:nowrap}.chip.on{background:${INK};color:#fff}
.iso{position:absolute}
.pill{display:flex;align-items:center;gap:11px;background:#ffffffe0;border-radius:30px;padding:8px 20px 8px 8px;font-weight:650}
.disc{width:40px;height:40px;border-radius:50%;box-shadow:0 3px 5px #2b214040}
.dock{position:absolute;left:20px;right:20px;bottom:30px;height:74px;border-radius:37px;background:#fff;box-shadow:0 18px 40px -12px #7a2b1888;display:flex;justify-content:space-around;align-items:center}
.dock span{display:grid;justify-items:center;gap:3px;font-size:12.500px;font-weight:600;width:70px}
.seg{display:flex;background:#2b21400d;border-radius:18px;padding:5px}.seg span{flex:1;text-align:center;padding:11px 0;border-radius:14px;font-weight:600;font-size:15px}.seg .on{background:#fff;box-shadow:0 2px 8px #2b214022}
.nav{display:flex;align-items:center;gap:10px}`;
const v = (g) => `--a:${W[g].bg[0]};--z:${W[g].bg[1]};--s:${W[g].side}`;
const tile = (g, st, h, pad, name, sub) => `<div><div class="tile w" style="${v(g)};height:${h}px;padding:${pad}">${board(g, st, look)}</div><div class="name">${name}</div><div class="sub">${sub}</div></div>`;
const iso = (g, st, look, w, left, top) => `<div class="iso" style="width:${w}px;left:${left}px;top:${top}px"><div style="transform:perspective(1700px) rotateX(52deg) rotateZ(-32deg);box-shadow:${Array.from({ length: 16 }, (_, i) => `${-(i + 1) * .75}px ${i + 1}px 0 ${W[g].side}`).join(',')},-60px 70px 70px -10px color-mix(in srgb,${W[g].side} 60%,transparent);border-radius:8px;background:${W[g].rim ?? W[g].line}">${board(g, st, look, 'style="filter:none"')}</div></div>`;
const library = phone('', `<div style="padding:62px 20px 0">
 <div class="nav" style="justify-content:space-between"><h1 style="font-size:34px">Every Board</h1><span class="nav"><span class="round">${ico('search')}</span><span class="round">${ico('gear')}</span></span></div>
 <div class="tile w" style="${v('go')};height:290px;margin-top:20px;display:block">${iso('go', 'mid', look, 350, 62, -58)}
  <div style="position:absolute;left:22px;bottom:20px"><div style="font-weight:600;font-size:14px;opacity:.75">Continue</div><div style="font-size:30px;font-weight:700;letter-spacing:-.03em">Go</div></div><span class="btn" style="position:absolute;right:16px;bottom:16px;height:48px;padding:0 20px;font-size:16px">${ico('play', 'style="width:18px"')}Resume</span></div>
 <h2 style="margin:26px 0 14px">Well known</h2>
 <div style="display:grid;grid-template-columns:1fr 1fr;gap:18px 14px">${tile('chess', '', 167, '22px', 'Chess', '2 players')}${tile('checkers', '', 167, '16px', 'Chinese Checkers', '6 players')}${tile('backgammon', '', 167, '14px', 'Backgammon', '2 players')}${tile('reversi', 'mid', 167, '22px', 'Reversi', '2 players')}</div></div>`);
const game = phone('', `<div class="w" style="${v('chess')};height:430px;position:relative;overflow:hidden">${iso('chess', '', look, 360, 14, 44)}<span class="round" style="position:absolute;left:18px;top:56px;background:#ffffffd9">${ico('back')}</span></div>
 <div style="position:absolute;left:0;right:0;top:396px;bottom:0;background:#fff;border-radius:34px 34px 0 0;padding:28px 24px">
 <h1 style="font-size:42px">Chess</h1><p class="q" style="margin-top:6px">Europe, around 1475. 2 players</p>
 <div class="seg" style="margin-top:22px"><span class="on">Computer</span><span>A friend</span><span>Watch</span></div>
 <span class="btn" style="width:100%;margin-top:14px;height:60px;font-size:19px">Play</span>
 <p style="margin-top:20px;line-height:1.5">Ultimately originates from Indian Chaturanga, arrived in Western Europe during the Middle Ages as Shatranj.</p>
 <div style="display:flex;gap:8px;margin-top:18px"><span class="chip">Rules</span><span class="chip">Variants</span><span class="chip">History</span></div></div>`);
const play = phone('w', `<div style="padding:56px 18px 0;${v('chess')}"><div class="nav" style="justify-content:space-between"><span class="round" style="background:#ffffff80">${ico('back')}</span><b style="font-size:18px">Chess</b><span class="round" style="background:#ffffff80">${ico('book')}</span></div>
 <div class="nav" style="margin:36px 0 22px"><div class="pill"><i class="disc" style="background:radial-gradient(circle at 36% 28%,#5A4B80,#33284F 55%,#1E1633)"></i>Computer</div></div>
 <div class="big">${board('chess', 'pick', look)}</div>
 <div class="nav" style="margin-top:34px;justify-content:space-between"><div class="pill" style="background:#fff"><i class="disc" style="background:radial-gradient(circle at 36% 28%,#fff,#FBF6F4 55%,#DCCFD6)"></i>You</div><b style="font-size:21px;letter-spacing:-.02em">Your move</b></div></div>
 <div class="dock"><span>${ico('undo')}Undo</span><span style="opacity:.35">${ico('redo')}Redo</span><span>${ico('book')}Rules</span><span>${ico('more')}More</span></div>`).replace('phone w"', `phone w" style="${v('chess')}"`);
const desk = `<div class="desk" style="padding:34px 44px"><div class="nav" style="justify-content:space-between"><h1 style="font-size:30px">Every Board</h1><span class="chip" style="width:430px;height:48px;border-radius:24px;gap:10px;color:#2b214099">${ico('search')}Search 1,296 games</span><span class="nav"><span class="chip" style="height:48px;border-radius:24px;gap:8px">${ico('plus')}Open your own</span><span class="round" style="width:48px;height:48px">${ico('gear')}</span></span></div>
 <div style="display:grid;grid-template-columns:1.75fr 1fr;gap:20px;margin-top:26px"><div class="tile w" style="${v('go')};height:336px;display:block">${iso('go', 'mid', look, 560, 262, -118)}<div style="position:absolute;left:34px;top:34px"><div style="font-weight:600;opacity:.7">Continue</div><h1 style="font-size:66px;margin-top:4px">Go</h1><p style="margin-top:8px">Your move against<br>the computer</p></div><span class="btn" style="position:absolute;left:34px;bottom:32px">${ico('play', 'style="width:18px"')}Resume</span></div>
 <div class="tile w" style="${v('mehen')};height:336px;display:block"><div style="position:absolute;width:350px;right:-70px;top:34px">${board('mehen', '', look)}</div><div style="position:absolute;left:26px;bottom:24px"><div style="font-weight:600;opacity:.7">Try something new</div><h1 style="font-size:42px;margin-top:2px">Mehen</h1></div></div></div>
 <div class="nav" style="margin:26px 0 18px;gap:8px"><span class="chip on">Well known</span><span class="chip">Chess family</span><span class="chip">Race</span><span class="chip">Line</span><span class="chip">Sowing</span><span class="chip">Territory</span><span class="chip">Hunt</span><span class="chip">Connection</span><span class="chip">Puzzles</span><span class="chip">1 player</span><span class="chip">3 or more</span></div>
 <div style="display:grid;grid-template-columns:repeat(6,1fr);gap:18px">${tile('chess', '', 196, '26px', 'Chess', '2 players')}${tile('backgammon', '', 196, '16px', 'Backgammon', '2 players')}${tile('four', 'mid', 196, '20px', 'Connect Four', '2 players')}${tile('checkers', '', 196, '18px', 'Chinese Checkers', '6 players')}${tile('ur', 'mid', 196, '16px', 'Royal Game of Ur', '2 players')}${tile('draughts', '', 196, '26px', 'English Draughts', '2 players')}</div></div>`;
await shoot('studio', css, defs, [library, game, play], desk);
