import { board, font, ico, phone, shoot } from './kit.mjs';
const BONE = '#F4E3D3', ROSE = '#FF9B85';
const look = (c, p, piece, g) => {
  if (piece) {
    if (p === 'f') { const f = { fbf9f3: 'url(#ivory)', ffffff: 'url(#ivory)', '33353b': 'url(#ebony)', '000000': 'url(#ebony)', ff0000: 'url(#garnet)', fff500: 'url(#brass)', '007fff': 'url(#sapph)', f4ecd4: 'url(#ivory)', '9c3fa6': 'url(#ameth)', '2f5fb3': 'url(#sapph)', c23a32: 'url(#garnet)', '3c9150': 'url(#jade)' }[c]; if (f) return f; }
    const glyph = ['chess', 'shogi', 'senet', 'tafl'].includes(g);
    return { '1b1c1f': glyph ? '#5B3A2A' : 'transparent', '8f929b': glyph ? '#A98A86' : 'transparent', c3c2be: '#CDB79C', '66686c': '#5E4650', '404040': 'transparent', c6c6c7: 'transparent', '409fff': 'transparent', ff4040: 'transparent' }[c];
  }
  return { '98a886': '#6E3A26', e0e3d3: '#DDB283', '6f7f62': g === 'hex' ? '#5A3140' : '#4A2417', c6cfb6: '#D9AE7E', f2f1e6: '#8A4C31', c9cfc0: '#8A4C31', e4c48a: '#D7A469', a98d61: '#B9824A', '604a2e': '#5B3216',
    '3d5a73': '#27466B', e9eee6: '#160A14', '349e34': '#1F5D50', '000000': g === 'reversi' ? '#143F37' : '#2A1210', e6e6e6: '#7A4552', '820f11': '#B23A3A', '0f4984': '#3E6FB0', ff0000: '#C9484A', '007fff': '#4C83CC',
    d2e6ff: g === 'ur' ? '#E3D2B8' : '#7B4A5C', '78bef0': g === 'ur' ? '#6E4030' : '#9A6578', '823232': '#1F5A78', '7a4a2b': '#4B2318', d9be92: '#1F4B45', '8c4a33': '#B5533F', f1e2c2: '#E9CFA6',
    '6e5536': '#6A351F', c89a62: '#8E4C2B', '947249': '#5A2A19', '745939': '#4A2013', c0aa81: '#7A4527', '8b6b3c': '#5A2F19', ebddba: '#D9AE7E', '654321': '#5A2F19', '3f7d50': '#7FB8A0', b4532f: '#E7A08A', '3f4937': '#5B3216',
    '00c800': '#2E8068', ff00ff: '#B4588F', ffffff: '#EBDCC8' }[c];
};
const ball = (id, a, b, c) => `<radialGradient id="${id}" cx=".36" cy=".26" r=".85"><stop offset="0" stop-color="${a}"/><stop offset=".5" stop-color="${b}"/><stop offset="1" stop-color="${c}"/></radialGradient>`;
const defs = ball('ivory', '#FFFDF6', '#F3E4CF', '#C6A98A') + ball('ebony', '#6B5560', '#2B1B24', '#0E070C') + ball('garnet', '#FF8D7C', '#C9384A', '#7C1530') + ball('brass', '#FFF0BC', '#E8B65C', '#9C6A22') + ball('sapph', '#9CC4FF', '#3C6CC0', '#1B3772') + ball('ameth', '#D8A8E8', '#8C4AA6', '#502463') + ball('jade', '#A6E8C8', '#3A9A78', '#175540')
 + `<filter id="wood" x="-6%" y="-6%" width="112%" height="112%"><feTurbulence type="fractalNoise" baseFrequency=".03 .95" numOctaves="4" seed="4"/><feColorMatrix values="0 0 0 0 .2  0 0 0 0 .07  0 0 0 0 .02  0 0 0 1.500 -.56" result="n"/><feComposite in="n" in2="SourceAlpha" operator="in" result="g"/><feBlend in="g" in2="SourceGraphic" mode="multiply"/></filter>`;
const css = font('G', '@fontsource/gloock/files/gloock-latin-400-normal.woff2') + font('F', '@fontsource-variable/figtree/files/figtree-latin-wght-normal.woff2', 'font-weight:300 900') + `
body{font:500 16px/1.45 F,sans-serif;color:${BONE};background:#120810}
:root{--rim:transparent;--role-recent:#FF9B8566;--role-selected:transparent;--role-target:${ROSE};--role-edge:#2a1210;--role-taken:${ROSE}}
.phone,.desk{background:radial-gradient(120% 60% at 50% 18%,#6B2A48 0,#421A33 38%,#260F20 74%,#1C0A18 100%);box-shadow:0 0 0 1px #ffffff14,0 50px 90px -30px #000}
h1,h2,.g{font-family:G,serif;font-weight:400;letter-spacing:-.01em;line-height:1.02}
.q{color:#F4E3D3a8}.bd{position:relative}.bd .b{filter:drop-shadow(0 1px 0 #ffffff38) drop-shadow(0 2px 0 #2d120c) drop-shadow(0 2px 0 #2d120c) drop-shadow(0 2px 0 #1d0a07) drop-shadow(0 22px 20px #0a0208cc)}
.lit:before{content:'';position:absolute;inset:-22%;background:radial-gradient(closest-side,#FFB79A5c,#FF9B8522 55%,transparent);z-index:-1}.lit{z-index:0}
g[data-piece]{filter:drop-shadow(0 1.100px .9px #0a0206cc)}
.btn{display:inline-flex;align-items:center;justify-content:center;gap:9px;height:56px;border-radius:28px;background:linear-gradient(#FFB5A0,#FF8F78);color:#2B0E1C;font-weight:700;font-size:17px;padding:0 28px;box-shadow:inset 0 1px 0 #ffffff80,0 12px 30px -10px #FF8F7888}
.round{width:44px;height:44px;border-radius:50%;display:grid;place-items:center;background:#ffffff12;box-shadow:inset 0 0 0 1px #ffffff14}
.nav{display:flex;align-items:center;gap:10px}
.li{display:flex;align-items:center;gap:18px;padding:13px 0}.li+.li{border-top:1px solid #ffffff14}
.dock{position:absolute;left:0;right:0;bottom:26px;display:flex;justify-content:space-around;padding:0 14px}.dock span{display:grid;justify-items:center;gap:7px;font-size:13px;font-weight:600;color:#F4E3D3cc}
.plat{display:flex;align-items:center;gap:14px}.disc{width:34px;height:34px;border-radius:50%;box-shadow:0 5px 8px #0008}
.seg{display:flex;gap:26px;font-weight:600}.seg span{padding-bottom:8px;color:#F4E3D3a0}.seg .on{color:${BONE};box-shadow:0 2px 0 ${ROSE}}`;
const bd = (g, st, cls = 'wood', style = '') => `<div class="bd ${cls}" style="${style}">${board(g, st, look, '', cls.includes('wood'))}</div>`;
const row = (g, st, name, sub, cls) => `<div class="li"><div style="width:92px;display:grid;place-items:center">${bd(g, st, cls, 'width:86px')}</div><div><div class="g" style="font-size:25px">${name}</div><div class="q" style="font-size:14px;margin-top:4px">${sub}</div></div></div>`;
const EB = 'radial-gradient(circle at 36% 26%,#6B5560,#2B1B24 50%,#0E070C)', IV = 'radial-gradient(circle at 36% 26%,#FFFDF6,#F3E4CF 50%,#C6A98A)';
const library = phone('', `<div style="padding:60px 24px 0"><div class="nav" style="justify-content:space-between"><span class="g" style="font-size:23px">Every Board</span><span class="nav"><span class="round">${ico('search')}</span><span class="round">${ico('gear')}</span></span></div>
 <div style="width:270px;margin:34px auto 0">${bd('go', 'mid', 'wood lit')}</div>
 <div style="display:flex;justify-content:space-between;align-items:center;margin-top:34px"><div><div class="q" style="font-size:14px">Your move in</div><h1 style="font-size:46px">Go</h1></div><span class="btn" style="height:50px">Resume</span></div>
 <div style="margin-top:26px">${row('backgammon', '', 'Backgammon', 'Race for two', 'wood')}${row('mehen', '', 'Mehen', 'Egypt, around 3300 BCE', 'wood')}${row('chess', '', 'Chess', 'Europe, around 1475', 'wood')}</div></div>`);
const game = phone('', `<div style="padding:56px 24px 0"><div class="nav" style="justify-content:space-between"><span class="round">${ico('back')}</span><span class="round">${ico('book')}</span></div>
 <div style="width:318px;margin:22px auto 0">${bd('chess', '', 'wood lit')}</div>
 <h1 style="font-size:64px;margin-top:40px;text-align:center">Chess</h1><p class="q" style="text-align:center;margin-top:8px">Europe, around 1475. Two players</p>
 <div class="seg" style="justify-content:center;margin-top:24px"><span class="on">Computer</span><span>A friend</span><span>Watch</span></div>
 <span class="btn" style="width:100%;margin-top:22px;height:60px;font-size:19px">Play</span>
 <p style="margin-top:22px;color:#F4E3D3cc;line-height:1.55">Ultimately originates from Indian Chaturanga, arrived in Western Europe during the Middle Ages as Shatranj.</p></div>`);
const play = phone('', `<div style="padding:56px 16px 0"><div class="nav" style="justify-content:space-between;padding:0 6px"><span class="round">${ico('back')}</span><span class="g" style="font-size:22px">Chess</span><span class="round">${ico('book')}</span></div>
 <div class="plat" style="margin:44px 8px 24px"><i class="disc" style="background:${EB}"></i><b>Computer</b></div>
 ${bd('chess', 'pick', 'wood lit')}
 <div class="plat" style="margin:34px 8px 0"><i class="disc" style="background:${IV}"></i><b>You</b><span class="g" style="font-size:30px;margin-left:auto">Your move</span></div></div>
 <div class="dock"><span>${ico('undo')}Undo</span><span style="opacity:.4">${ico('redo')}Redo</span><span>${ico('book')}Rules</span><span>${ico('more')}More</span></div>`);
const cell = (g, st, name, sub, cls = 'wood', w = 176) => `<div style="display:grid;justify-items:center;align-content:end;text-align:center"><div style="height:190px;width:${w}px;display:grid;align-items:center">${bd(g, st, cls)}</div><div class="g" style="font-size:24px;margin-top:20px">${name}</div><div class="q" style="font-size:14px;margin-top:3px">${sub}</div></div>`;
const desk = `<div class="desk" style="background:radial-gradient(58% 70% at 72% 20%,#7A3150 0,#4A1D38 42%,#260F20 80%,#1C0A18 100%);padding:34px 56px"><div class="nav" style="justify-content:space-between"><span class="g" style="font-size:28px">Every Board</span><span class="nav" style="gap:34px;font-weight:600"><span>Well known</span><span class="q">Families</span><span class="q">Places</span><span class="q">Saved</span></span><span class="nav"><span class="round">${ico('search')}</span><span class="round">${ico('plus')}</span><span class="round">${ico('gear')}</span></span></div>
 <div style="display:grid;grid-template-columns:1fr 1.05fr;height:420px;align-items:center;margin-top:10px"><div><div class="q" style="font-size:18px">Your move in</div><h1 style="font-size:128px;margin:2px 0 14px -5px">Go</h1><p style="max-width:330px;color:#F4E3D3cc">14 stones on the board, against the computer.</p><span class="btn" style="margin-top:26px">${ico('play', 'style="width:18px"')}Resume</span></div>
 <div style="perspective:1500px"><div style="width:470px;margin:0 auto;transform:rotateX(38deg) translateY(-10px)">${bd('go', 'mid', 'wood lit')}</div></div></div>
 <div style="display:grid;grid-template-columns:repeat(5,1fr);gap:26px;margin-top:22px">${cell('chess', '', 'Chess', 'Europe, around 1475')}${cell('backgammon', '', 'Backgammon', 'Race for two', 'wood', 200)}${cell('oware', '', 'Oware', 'West Africa, sowing', 'wood', 216)}${cell('mehen', '', 'Mehen', 'Egypt, around 3300 BCE', 'wood')}${cell('ur', 'mid', 'Royal Game of Ur', 'Mesopotamia, around 3000 BCE', 'wood', 216)}</div></div>`;
await shoot('lamplight', css, defs, [library, game, play], desk);
