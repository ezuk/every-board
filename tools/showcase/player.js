// Steps through a game packed by replays.py. No libraries.

// The SVG text of a turn, as `ludii draw` wrote it.
function replaySvg(game, turn) {
  const [width, height, , ids] = game.frames[turn];
  const body = [...game.start, ...ids, ...game.end].map((id) => game.parts[id]).join("");
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">${body}</svg>`;
}

// Fills an element with a board, a play button and a slider.
function replayPlayer(host, game) {
  const last = game.frames.length - 1;
  // All turns share one view box in whole units, so that the board does not move.
  const width = Math.ceil(Math.max(...game.frames.map((frame) => Number(frame[0]))));
  const height = Math.ceil(Math.max(...game.frames.map((frame) => Number(frame[1]))));
  host.classList.add("player");
  host.tabIndex = 0;
  host.innerHTML = `<h2></h2><div class="board"></div>
    <div class="bar"><button type="button">Play</button>
    <input type="range" min="0" max="${last}" value="0" aria-label="Turn"></div><output></output>`;
  host.querySelector("h2").textContent = game.title;
  const board = host.querySelector(".board");
  const button = host.querySelector("button");
  const slider = host.querySelector("input");
  const output = host.querySelector("output");
  let turn = 0;
  let timer = 0;

  function show(next) {
    turn = Math.min(last, Math.max(0, next));
    board.innerHTML = replaySvg(game, turn).replace(
      /width="[^"]*" height="[^"]*"/,
      `viewBox="0 0 ${width} ${height}" role="img"`,
    );
    slider.value = turn;
    output.textContent = `Turn ${turn} of ${last}. ${game.frames[turn][2]}`;
  }

  function stop() {
    clearInterval(timer);
    timer = 0;
    button.textContent = "Play";
  }

  function play() {
    if (turn === last) show(0);
    button.textContent = "Pause";
    timer = setInterval(() => {
      show(turn + 1);
      if (turn === last) stop();
    }, 600);
  }

  button.addEventListener("click", () => (timer ? stop() : play()));
  slider.addEventListener("input", () => {
    stop();
    show(Number(slider.value));
  });
  host.addEventListener("keydown", (event) => {
    const step = { ArrowLeft: -1, ArrowRight: 1, Home: -last, End: last }[event.key];
    if (step === undefined) return;
    event.preventDefault();
    stop();
    show(turn + step);
  });
  show(0);
}
