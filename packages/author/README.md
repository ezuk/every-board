# The checker for authors of games

Checks a game written in the Ludii language: whether it reads, what it means, how it plays, and whether two files play the same game. It needs Node 18 or later and nothing else.

```
node cli.mjs read game.lud                  every mistake, with its place and what to write instead
node cli.mjs try game.lud                   what the file means, many games, rules that never came into effect
node cli.mjs test game.lud game.scenario    whether positions and moves go as you say
node cli.mjs compare a.lud b.lud            whether two files play the same game
node cli.mjs picture game.lud game.png      the opening
node cli.mjs help                           all commands
```

`node cli.mjs help test` explains how scenarios are written. `--json` gives the answers as JSON. As a module, `index.mjs` exports `run(args, files)` and `ask(args, files)`, which take the texts of the files instead of reading them.

docs/AUTHOR-TOOL.md in the repository of Every Board describes everything. `LICENSE.md` names the licence and the source of the ready-made definitions in `engine`, which are part of Ludii.
