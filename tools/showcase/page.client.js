// The parts of the page that answer. No libraries and no requests.
'use strict';
const one = (selector, from = document) => from.querySelector(selector);
const all = (selector, from = document) => [...from.querySelectorAll(selector)];
const between = (low, value, high) => Math.max(low, Math.min(high, value));

// The opening table: pointing at a board says which game it is.
{
  const table = one('.table');
  const tag = one('.tag');
  const point = (event) => {
    const name = event.target.dataset?.name;
    tag.hidden = !name;
    if (!name) return;
    tag.textContent = name;
    const { left, top, width } = table.getBoundingClientRect();
    tag.style.left = `${between(6, event.clientX - left - tag.offsetWidth / 2, width - tag.offsetWidth - 6)}px`;
    tag.style.top = `${Math.max(6, event.clientY - top - 44)}px`;
  };
  table.addEventListener('pointermove', point);
  table.addEventListener('pointerdown', point);
  table.addEventListener('pointerleave', (event) => event.pointerType === 'mouse' && (tag.hidden = true));
}

// Whole games to step through.
{
  const stage = one('.stage');
  const board = one('.board', stage);
  const slider = one('input', stage);
  const go = one('.go', stage);
  const output = one('output', stage);
  const games = all('script.replay').map((script) => ({ ...JSON.parse(script.textContent), about: script.dataset.about }));
  const chosen = all('[data-game]', stage);
  let game;
  let turn = 0;
  let timer = 0;

  const drawn = (game, turn) => {
    const width = Math.ceil(Math.max(...game.frames.map((frame) => Number(frame[0]))));
    const height = Math.ceil(Math.max(...game.frames.map((frame) => Number(frame[1]))));
    return replaySvg(game, turn).replace(/width="[^"]*" height="[^"]*"/, `viewBox="0 0 ${width} ${height}"`);
  };
  const show = (next) => {
    const last = game.frames.length - 1;
    turn = between(0, next, last);
    board.innerHTML = drawn(game, turn);
    one('svg', board).setAttribute('role', 'img');
    one('svg', board).setAttribute('aria-label', `The board of ${game.title} at turn ${turn}`);
    slider.value = turn;
    slider.setAttribute('aria-valuetext', `Turn ${turn} of ${last}`);
    output.textContent = `Turn ${turn} of ${last}. ${game.frames[turn][2]}`;
    one('[data-step="-1"]', stage).disabled = turn === 0;
    one('[data-step="1"]', stage).disabled = turn === last;
  };
  const stop = () => {
    clearInterval(timer);
    timer = 0;
    go.textContent = 'Play';
  };
  const play = () => {
    if (turn === game.frames.length - 1) show(0);
    go.textContent = 'Pause';
    // A long game goes by faster, so that none takes more than a minute or so.
    const pause = between(160, 60000 / game.frames.length, 600);
    timer = setInterval(() => {
      show(turn + 1);
      if (turn === game.frames.length - 1) stop();
    }, pause);
  };
  const choose = (at) => {
    stop();
    game = games[at];
    chosen.forEach((button, i) => button.setAttribute('aria-pressed', String(i === at)));
    one('h3', stage).textContent = game.title;
    one('.about', stage).textContent = game.about;
    slider.max = game.frames.length - 1;
    // It opens in the middle of the game, where there is something to see.
    show(Math.round((game.frames.length - 1) * 0.45));
  };

  games.forEach((game, at) => {
    one('.small', chosen[at]).innerHTML = drawn(game, Math.round((game.frames.length - 1) * 0.45));
    one('svg', chosen[at]).setAttribute('aria-hidden', 'true');
    chosen[at].addEventListener('click', () => choose(at));
  });
  go.addEventListener('click', () => (timer ? stop() : play()));
  all('[data-step]', stage).forEach((button) =>
    button.addEventListener('click', () => {
      stop();
      show(turn + Number(button.dataset.step));
    }),
  );
  slider.addEventListener('input', () => {
    stop();
    show(Number(slider.value));
  });
  stage.addEventListener('keydown', (event) => {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.key === ' ' && event.target === stage) {
      event.preventDefault();
      return timer ? stop() : play();
    }
    const last = game.frames.length - 1;
    const step = { ArrowLeft: -1, ArrowRight: 1, Home: -last, End: last }[event.key];
    if (step === undefined) return;
    event.preventDefault();
    stop();
    show(turn + step);
  });
  choose(0);
}

// The wall of all games.
{
  const SIDE = 36;
  const wall = one('.wall');
  const tiles = [...wall.children];
  const games = JSON.parse(one('#games').textContent);
  const around = one('.around');
  const loupe = one('.loupe');
  const field = one('.find input');
  const says = one('.find output');
  const hint = says.textContent;
  const plain = (text) => text.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
  const words = games.map((game) => plain(game.join(' ')));
  let on = -1;

  const leave = () => {
    tiles[on]?.classList.remove('on');
    tiles[on]?.setAttribute('aria-selected', 'false');
    wall.removeAttribute('aria-activedescendant');
    loupe.hidden = true;
    on = -1;
  };
  const enter = (at) => {
    if (at === on) return;
    leave();
    on = at;
    const tile = tiles[at];
    const [name, kind, facts] = games[at];
    tile.classList.add('on');
    tile.setAttribute('aria-selected', 'true');
    wall.setAttribute('aria-activedescendant', tile.id);
    one('i', loupe).className = tile.className.split(' ')[0];
    one('i', loupe).style.cssText = tile.style.cssText;
    one('b', loupe).textContent = name;
    one('.when', loupe).textContent = facts;
    one('.kind', loupe).textContent = kind;
    loupe.hidden = false;
    const box = around.getBoundingClientRect();
    const spot = tile.getBoundingClientRect();
    const [wide, high] = [loupe.offsetWidth, loupe.offsetHeight];
    const right = spot.right + 14 + wide < Math.min(box.right, innerWidth);
    const left = right ? spot.right + 14 : spot.left - 14 - wide;
    const top = between(8, spot.top + spot.height / 2 - high / 2, innerHeight - high - 8);
    loupe.style.left = `${Math.max(6 - box.left, left - box.left)}px`;
    loupe.style.top = `${between(-20, top - box.top, box.height - high + 20)}px`;
  };

  const over = (event) => {
    const at = tiles.indexOf(event.target);
    if (at < 0 || (wall.classList.contains('some') && !tiles[at].classList.contains('hit'))) leave();
    else enter(at);
  };
  wall.addEventListener('pointerover', (event) => event.pointerType === 'mouse' && over(event));
  wall.addEventListener('pointerleave', (event) => event.pointerType === 'mouse' && leave());
  wall.addEventListener('click', over);
  wall.addEventListener('blur', leave);
  /** Where a key leads. Among found games every arrow goes to the next one that is lit. */
  const reach = (key) => {
    const some = wall.classList.contains('some');
    const lit = [...tiles.keys()].filter((at) => !some || tiles[at].classList.contains('hit'));
    const back = key === 'ArrowLeft' || key === 'ArrowUp';
    if (key === 'Home') return lit[0];
    if (key === 'End') return lit.at(-1);
    if (on < 0) return back ? lit.at(-1) : lit[0];
    if (some) return lit[lit.indexOf(on) + (back ? -1 : 1)];
    return on + (back ? -1 : 1) * (key === 'ArrowUp' || key === 'ArrowDown' ? SIDE : 1);
  };
  wall.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') return leave();
    if (!/^(Arrow\w+|Home|End)$/.test(event.key) || event.metaKey || event.ctrlKey || event.altKey) return;
    event.preventDefault();
    const at = reach(event.key);
    if (!tiles[at]) return;
    tiles[at].scrollIntoView({ block: 'nearest', inline: 'nearest' });
    enter(at);
  });

  const find = (text) => {
    leave();
    const wanted = plain(text).split(/\s+/).filter(Boolean);
    let found = 0;
    tiles.forEach((tile, at) => {
      const hit = wanted.length > 0 && wanted.every((word) => words[at].includes(word));
      tile.classList.toggle('hit', hit);
      found += hit;
    });
    wall.classList.toggle('some', wanted.length > 0);
    says.textContent = !wanted.length
      ? hint
      : found === 0
        ? 'No game says that about itself. Try another word.'
        : `${found.toLocaleString('en')} ${found === 1 ? 'game lights' : 'games light'} up.`;
  };
  field.addEventListener('input', () => find(field.value));
  all('.tries button').forEach((button) =>
    button.addEventListener('click', () => {
      field.value = field.value === button.textContent ? '' : button.textContent;
      find(field.value);
    }),
  );
}

// Every picture in full size.
{
  const large = one('.large');
  const pictures = all('.open');
  let at = 0;
  const show = (next) => {
    at = (next + pictures.length) % pictures.length;
    const button = pictures[at];
    const image = one('img', button).cloneNode();
    image.removeAttribute('loading');
    one('.picture', large).replaceChildren(image);
    one('.picture', large).classList.toggle('tray', button.matches('.game .open'));
    const beside = button.closest('.feature');
    const words = (beside ? one('.beside > div', beside) : one('figcaption', button.parentElement))?.cloneNode(true);
    const said = one('.said', large);
    said.replaceChildren(...(words ? words.childNodes : []));
    if (!words) said.append(Object.assign(document.createElement('p'), { textContent: image.alt }));
    if (button.dataset.how) said.append(Object.assign(document.createElement('p'), { className: 'when', textContent: button.dataset.how }));
  };
  pictures.forEach((button, i) =>
    button.addEventListener('click', () => {
      show(i);
      large.showModal();
    }),
  );
  all('[data-turn]', large).forEach((button) => button.addEventListener('click', () => show(at + Number(button.dataset.turn))));
  one('.close', large).addEventListener('click', () => large.close());
  one('.picture', large).addEventListener('click', () => large.close());
  large.addEventListener('close', () => pictures[at].focus());
  large.addEventListener('keydown', (event) => {
    const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (step) show(at + step);
  });
}
