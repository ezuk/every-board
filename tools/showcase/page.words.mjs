/** Everything the showcase page says, and which pictures it shows. */

/** The boards on the opening table by name, largest first. */
export const OPENING_TABLE = [
  ['Pagade Kayi Ata (Sixteen-handed)', 'xl'],
  ['Mehen', 'xl'],
  ['Chinese Checkers', 'xl'],
  ['Four-Player Chess', 'xl'],
  ['Hnefatafl', 'l'],
  ['Gyan Chaupar', 'l'],
  ['Agon', 'l'],
  ['Chaupar', 'l'],
  ['Shatranj ar-Rumiya', 'l'],
  ['Hex', 'l'],
  ['Royal Game of Ur', 'l'],
  ['Camelot', 'l'],
  ['Wellisch Chess', 'l'],
  ['Backgammon', 'l'],
  ['Surakarta', 'l'],
  ['Mini Wars', 'l'],
  ['Russian Fortress Chess', 'l'],
  ['Catapult', 'm'],
  ['Suffragetto', 'm'],
  ['Los Palos', 'm'],
  ['Gadis', 'm'],
  ['Rithmomachia', 'm'],
  ['Hoshi', 'm'],
  ['Xiangqi', 'm'],
  ['58 Holes', 'm'],
  ['Glinski Chess', 'm'],
  ['Go with the Floe', 'm'],
  ['Knossos Game', 'm'],
  ['Paintscape', 'm'],
  ['Bizingo', 'm'],
  ['Panchi', 'm'],
  ['Pentago', 'm'],
  ['Starchess', 'm'],
  ['Senet', 'm'],
  ['Triad', 'm'],
  ['Oware', 'm'],
  ['Celticator', 'm'],
  ['Los Escaques', 'm'],
  ['Kawade Kelia', 'm'],
  ['Halma', 'm'],
  ["Gioco dell'Orso", 'm'],
  ['Gygoreg', 's'],
  ['Chuka', 's'],
  ['Zonesh', 's'],
  ['Pancha Keliya', 's'],
  ['Morpharaoh', 's'],
  ['Ploy', 's'],
  ['Janggi', 's'],
  ['20 Squares', 's'],
  ['Tridoku', 's'],
  ["Let's Catch the Lion", 's'],
  ['Connect Four', 's'],
  ['Rolit', 's'],
  ['Quendo', 's'],
  ['Rascals', 's'],
  ['Jungle', 's'],
  ['Asi Keliya', 's'],
  ['Windflowers', 's'],
  ['Xiang Hex', 's'],
  ['Siryu (Race)', 's'],
  ['Barca', 's'],
  ['Shut Off His Lights', 's'],
  ['Dodgem', 's'],
  ['Castello', 's'],
  ['Sujiken', 's'],
  ['Kaooa', 's'],
  ['Slimetrail', 's'],
  ['Vertiges', 's'],
  ['Lights Out', 's'],
  ['Kensington', 's'],
  ['Mu Torere', 's'],
  ['Toads and Frogs', 'xs'],
  ['Ciri Amber', 'xs'],
  ['Press Ups', 'xs'],
  ['Diamond', 'xs'],
  ['Icebreaker', 'xs'],
  ['Hordes Realm', 'xs'],
  ['Squadro', 'xs'],
  ['Tablut', 'xs'],
  ['Salta', 'xs'],
  ['MensaSpiel', 'xs'],
  ['Veloop (Hex)', 'xs'],
  ['Lelac', 'xs'],
  ['Reversi', 'xs'],
  ['AlmaTafl', 'xs'],
  ['Rabbit Warrens', 'xs'],
  ['ConHex', 'xs'],
  ['1D Chess', 'xs'],
  ['Crusade', 'xs'],
];

/** Games whose board says nothing by itself, shown with what lies beside it. */
export const SHOWN_WHOLE = [
  'math/So Long Sucker',
  'math/hand/Morra',
  'math/hand/Rock-Paper-Scissors',
  'board/race/escape/El Mundo',
  'board/race/escape/Nama',
];

export const TITLE = 'Every Board';
export const TAGLINE = 'Five thousand years of games on one table, ready to play.';

export const INTRO = {
  big: 'Ludii is a collection of 1,296 finished board games and puzzles, from ancient Egypt to the experiments of the 2020s. Each one is written down as a small text file that a computer can play from.',
  text: [
    'Every Board reads the same files with a new engine and brings them to a website and an iPhone app. The games run on the device itself.',
    'Every picture here is a real one, and every game in the walk below was really played, most of them by the computer against itself.',
  ],
  open: 'Open any picture to see it large and to read how its position came about.',
  shot: ['iphone/library-further', 'The library on an iPhone, scrolled down to more games'],
};

/**
 * The walk through the games. The facts come from the description, dates, rules and credits in each
 * game's own file. A picture is drawn by the engine: a game that was played on the website and kept in
 * saves/ (`played`) or a turn of a game that Ludii recorded (`recorded`). `how` says how the position
 * came about.
 */
const SELF = (moves) => `The computer playing itself, ${moves} in.`;
const RECORDED = 'From one of Ludii’s own recorded games, played at random.';

export const ROOMS = [
  {
    id: 'oldest',
    title: 'Five thousand years ago',
    lead: 'No full rules have come down to us for Senet or for the game from Ur. What you can play here is what scholars have pieced together.',
    rows: [
      [
        {
          name: 'Royal Game of Ur',
          played: 'royal-game-of-ur',
          facts: 'Mesopotamia, from about 3000 BCE',
          text: 'We do not know what its players called it. The rules come from a later game, 20 Squares, fitted to this slightly different board.',
          alt: 'A pale blue board of two blocks joined by a narrow bridge, with red rosettes, black and white pieces and four dice like small pyramids',
          how: SELF('about 80 turns'),
        },
        {
          name: 'Senet',
          played: 'senet',
          facts: 'Egypt, from about 2970 BCE',
          text: 'The board stood for the journey through the afterlife. Texts and tomb paintings give hints of how it was played.',
          alt: 'A board of three rows of ten squares with black and white pieces, hieroglyphs on the last squares and four throwing sticks',
          how: SELF('about 30 turns'),
        },
      ],
      [
        {
          name: 'Mehen',
          played: 'mehen',
          facts: 'Egypt, from about 3300 BCE',
          text: 'A coiled snake, cut into spaces, for up to six players. In Cyprus people kept playing it for at least a thousand years after Egypt had lost interest.',
          alt: 'A round board shaped like a coiled snake, with a few black and white pieces on its outer ring and four throwing sticks below',
          how: SELF('about 36 turns'),
        },
        {
          name: '58 Holes',
          played: '58-holes',
          facts: 'Southwest Asia, second millennium BCE',
          text: 'Also called Hounds and Jackals. Land on a hole with a line and you slide back along it.',
          alt: 'A board shaped like a shield with two tracks of holes, some joined by curved lines, with brown and grey pegs',
          how: SELF('about 30 turns'),
        },
        {
          name: 'Knossos Game',
          recorded: { game: 'board/race/escape/Knossos Game', turn: 48, board: true },
          facts: 'Crete, from about 1700 BCE',
          text: 'One object from the Palace of Knossos looks like a game board, and four cone-shaped pieces lay nearby. The rest is a careful guess.',
          alt: 'A tall, richly decorated board in yellow, blue and brown with large medallions at the top and small round fields below',
          how: RECORDED,
        },
      ],
    ],
  },
  {
    id: 'army',
    title: 'An army leaves India',
    lead: 'Chaturanga is believed to be the earliest ancestor of chess, shogi and many other games around the world.',
    rows: [
      [
        {
          name: 'Chaturanga',
          played: 'chaturanga',
          facts: 'India, from about 600',
          text: 'The pieces are the four parts of the Indian army, infantry, horses, elephants and chariots, around their king and his counsellor.',
          alt: 'An early form of chess on a plain board with some crossed squares, with elephants among the chess pieces',
          how: SELF('about 30 moves'),
        },
        {
          name: 'Chess',
          played: 'chess',
          facts: 'Europe, from about 1475',
          text: 'The queen took the place of the vizier, and chess became the game we know. This is Paris in 1858: Paul Morphy against a duke and a count, three moves before mate.',
          alt: 'A chess position on a green and cream board, with the black queen in front of her king and the white queen and bishops aiming at it',
          how: 'Morphy against the Duke of Brunswick and Count Isouard, entered move by move.',
        },
      ],
      [
        {
          name: 'Xiangqi',
          played: 'xiangqi',
          facts: 'China, from about 779',
          text: 'The Elephant Game, popular in China for over a thousand years.',
          alt: 'A Chinese chess board with round red and white pieces marked with Chinese characters',
          how: 'A cannon opening, 14 moves, entered by touch.',
        },
        {
          name: 'Shogi',
          played: 'shogi',
          facts: 'Japan, around 1058',
          text: 'Captured pieces wait beside the board. Here each player holds the other’s bishop.',
          alt: 'A Japanese chess board with wedge-shaped pieces, and captured pieces above and below it',
          how: 'An opening with a bishop trade, entered by touch.',
        },
        {
          name: 'Wellisch Chess',
          recorded: { game: 'board/war/replacement/checkmate/chess/Wellisch Chess', turn: 40, board: true },
          facts: 'Siegmund Wellisch, 1912',
          text: 'Chess for three, on hexagons.',
          alt: 'A hexagonal chess board in red, yellow and grey with white, light blue and green armies',
          how: RECORDED,
        },
      ],
      {
        feature: {
          name: 'Taikyoku Shogi',
          played: 'taikyoku-shogi',
          size: 2200,
          quality: 78,
          facts: 'Japan, from about 1603',
          text: 'The largest Shogi known, with 804 pieces on 36 by 36 squares. That makes 1,296 squares, which happens to be exactly the number of games in this collection.',
          alt: 'A vast square board of 36 by 36 squares with rows upon rows of small wedge-shaped pieces at the top and bottom',
          how: SELF('12 moves'),
          crop: { x: 1317, y: 2261, w: 773, h: 515, alt: 'A few squares of the same picture, enlarged, so that the characters on the pieces can be read' },
        },
      },
    ],
  },
  {
    id: 'race',
    title: 'Before Ludo, before Snakes and Ladders',
    lead: 'Both come from South Asia, where the games behind them were known by other names.',
    rows: [
      [
        {
          name: 'Gyan Chaupar',
          played: 'gyan-chaupar',
          facts: 'India, from about 1735',
          text: 'The snakes stood for bad behaviour and the ladders for good. It reached England around 1890 and became Snakes and Ladders.',
          alt: 'A board of a hundred numbered squares crossed by green snakes and brown ladders, with four small pawns',
          how: SELF('about 24 turns'),
        },
        {
          name: 'Pachisi',
          played: 'pachisi',
          facts: 'South Asia',
          text: 'One of the longest-played games in South Asia. Britain and the United States made Ludo and Parcheesi out of it.',
          alt: 'A cross-shaped board with small pawns in four colours and six cowrie shells below',
          how: SELF('about 140 turns'),
        },
      ],
      [
        {
          name: 'Pagade Kayi Ata',
          recorded: {
            game: 'board/race/escape/Pagade Kayi Ata (Sixteen-handed)',
            turn: 900,
            board: true,
          },
          facts: 'Mysore, around 1858',
          text: 'What a maharaja did with Pachisi: Krishnaraja Wadiyar III of Mysore invented this version, for up to sixteen players.',
          alt: 'A board like a sun, with sixteen arms of small squares around a large orange disc, and tiny round pieces on the arms',
          how: `${RECORDED} The hands of the sixteen players are not shown.`,
        },
        {
          name: 'Backgammon',
          played: 'backgammon',
          facts: 'As we know it, from around the seventeenth century',
          text: 'Its relatives are much older. The family goes back to the early centuries CE and includes the Persian game Nard.',
          alt: 'A backgammon board with black and white pieces on its points and two dice below',
          how: SELF('about 30 turns'),
        },
      ],
    ],
  },
  {
    id: 'unequal',
    title: 'One against many',
    lead: 'Here the two sides are not alike, and they do not want the same thing.',
    rows: [
      [
        {
          name: 'Hnefatafl',
          played: 'hnefatafl',
          facts: 'Scandinavia, from about 790 to 1413',
          text: 'The king wants to reach a corner. The larger army around him wants to catch him first.',
          alt: 'A wooden board with knotwork corners, a white king and his white defenders in the middle and black attackers all around',
          how: SELF('about 30 moves'),
        },
        {
          name: 'Adugo',
          played: 'adugo',
          facts: 'Brazil',
          text: 'One jaguar against fourteen dogs. The board is usually scratched into the earth, with stones for pieces.',
          alt: 'A board of crossing lines with a triangle at the bottom, many black pieces and one white one',
          how: SELF('about 20 moves'),
        },
      ],
      [
        {
          name: 'Go with the Floe',
          recorded: { game: 'board/hunt/Go with the Floe', turn: 13 },
          facts: 'Phil Leduc, 2014',
          text: 'Polar bears hunt seals, and every step leaves a hole in the ice.',
          alt: 'A pale blue ice floe of squares with two seals, two polar bears and many round holes',
          how: RECORDED,
        },
        {
          name: 'Gioco dell’Orso',
          recorded: { game: "board/hunt/Gioco dell'Orso", turn: 500, board: true },
          facts: 'Piedmont, Italy, from about 1910',
          text: 'A bear hunt. Graffiti in the region suggests that it could be much older than the first reports.',
          alt: 'A round board of circles and arcs with a black bear and three running hunters',
          how: RECORDED,
        },
        {
          name: 'Fox and Geese',
          played: 'fox-and-geese',
          facts: 'Medieval Europe',
          text: 'The fox eats geese by hopping over them. The geese win by leaving it nowhere to go.',
          alt: 'A cross-shaped board of lines with a black fox and white geese',
          how: SELF('about 20 moves'),
        },
      ],
    ],
  },
  {
    id: 'fights',
    title: 'Suffragettes, spies and small wars',
    rows: [
      [
        {
          name: 'Suffragetto',
          recorded: { game: 'board/race/fill/Suffragetto', turn: 446 },
          facts: '1909',
          text: 'The Suffragettes try to get past the police into the House of Commons, while the police try to break up their meeting in the Albert Hall. HC and AH mark the two buildings. Whoever first gets six members inside wins.',
          alt: 'A board with a pink arena between strips marked Prison and Hospital, two white buildings marked HC and AH, and green and dark blue pieces everywhere',
          how: RECORDED,
        },
        {
          name: 'L’attaque',
          played: 'lattaque',
          facts: 'Hermance Edan, France, 1908',
          text: 'An early forerunner of Stratego. You know your own ranks. The enemy’s are a row of question marks until you attack.',
          alt: 'A board with a red army whose soldiers can be seen and a blue army that shows only question marks',
          how: `${SELF('about 120 moves')} Seen by the first player.`,
        },
      ],
      [
        {
          name: 'Mini Wars',
          recorded: { game: 'board/war/replacement/eliminate/target/Mini Wars', turn: 737 },
          facts: 'Matthew Stephenson',
          text: 'A tabletop war with forests, mountains, seas and cities, and with everything from foot soldiers to helicopters.',
          alt: 'A hexagonal landscape of forest, mountains, sea and cities with red and yellow soldiers, armoured cars, missiles and ships, and both players’ helicopters and other units below',
          how: RECORDED,
        },
        {
          name: 'Zonesh',
          recorded: { game: 'board/race/reach/Zonesh', turn: 32 },
          facts: '2001',
          text: 'Ants and grasshoppers race for the opposite corner. “An insect carnage!” says its file.',
          alt: 'A yellow board of six by six squares with white ants and dark grasshoppers',
          how: RECORDED,
        },
      ],
    ],
  },
  {
    id: 'everyday',
    title: 'Counting, sowing, lining up',
    rows: [
      [
        {
          name: 'Rithmomachia',
          played: 'rithmomachia',
          facts: 'Medieval and early modern Europe',
          text: 'A battle of numbers. The rules are so mathematical that it was probably played only in learned circles.',
          alt: 'A long narrow board with black and white circles, triangles and squares, each with a number on it',
          how: SELF('about 30 moves'),
        },
        {
          name: 'Nine Men’s Morris',
          played: 'nine-mens-morris',
          facts: 'Popular since at least the Roman Empire',
          text: 'Get three in a line. Roman authors such as Ovid wrote about it, and it is still played.',
          alt: 'Three squares inside each other, joined by lines, with black and white pieces on the corners and crossings',
          how: SELF('about 26 moves'),
        },
        {
          name: 'English Draughts',
          played: 'english-draughts',
          facts: 'France, around 1534',
          text: 'You must capture when you can, so its first name was Forçat. Britain took it up, and it went on to America.',
          alt: 'A draughts board with black and white pieces, some already captured',
          how: SELF('about 30 moves'),
        },
      ],
      [
        {
          name: 'Oware',
          played: 'oware',
          size: 2400,
          facts: 'West Africa',
          text: 'Lift all the seeds from one hole and sow them, one by one, around the board. It is also called Ayò, Awalé, Wari, Ouri and many other names.',
          alt: 'A long wooden board with two rows of six holes and a store at each end, with seeds and their numbers in the holes',
          how: SELF('about 18 turns'),
        },
      ],
    ],
  },
  {
    id: 'names',
    title: 'Not from where they say',
    rows: [
      [
        {
          name: 'Chinese Checkers',
          played: 'chinese-checkers',
          facts: 'Germany, 1892',
          text: 'Neither Chinese nor checkers. It was invented in Germany as Sternhalma, and got its new name in the United States in 1928 to help it sell.',
          alt: 'A six-pointed star of hexagons with pieces of six colours crossing from point to point',
          how: SELF('about 40 moves'),
        },
        {
          name: 'Surakarta',
          recorded: { game: 'board/war/replacement/eliminate/all/Surakarta', turn: 33 },
          facts: 'Germany, 1971',
          text: 'It is said to come from Java. That may have been a sales trick too, from the publisher who first brought it out in Germany.',
          alt: 'A board whose lines run out into large red and green loops at the four corners, with black and white pieces',
          how: RECORDED,
        },
        {
          name: 'Shatranj ar-Rumiya',
          recorded: { game: 'board/war/replacement/checkmate/chaturanga/Shatranj ar-Rumiya', turn: 36 },
          facts: 'Medieval Islamic manuscripts',
          text: 'Chess in the round. The name means Byzantine Chess, but there is no evidence that the Byzantines played it.',
          alt: 'A round chess board of four rings around an empty middle, with chess pieces spread over it',
          how: RECORDED,
        },
      ],
    ],
  },
  {
    id: 'connect',
    title: 'Surround it or join it up',
    rows: [
      [
        {
          name: 'Go',
          played: 'go',
          facts: 'China',
          text: 'One of the oldest games in the world that people never stopped playing. Whoever controls more of the board wins.',
          alt: 'A wooden Go board of 19 by 19 lines with black and white stones in the corners and along the sides',
          how: 'An opening of 38 moves, entered by touch.',
        },
        {
          stack: [
            {
              name: 'Hex',
              played: 'hex',
              facts: '1942',
              text: 'Invented by Piet Hein and described again by John Nash in 1944. Join your two sides with a chain.',
              alt: 'A diamond of hexagons with red and blue edges, where red and blue stones push through each other',
              how: SELF('about 40 moves'),
            },
            {
              name: 'Havannah',
              played: 'havannah',
              facts: 'Christian Freeling, 1981',
              text: 'Three ways to win: join three edges, join two corners or close a loop.',
              alt: 'A large board of hexagons with black and white stones',
              how: SELF('about 40 moves'),
            },
          ],
        },
      ],
      [
        {
          name: 'Omega',
          played: 'omega',
          facts: 'Néstor Romeral Andrés, 2010',
          text: 'Described as a cross between Hex and Go. On every turn you place a stone of each colour.',
          alt: 'A hexagonal board with groups of black and white stones of many sizes',
          how: SELF('about 30 moves'),
        },
        {
          name: 'Trax',
          played: 'trax',
          facts: 'David L. Smith, 1980',
          text: 'No board at all, only tiles. Get a loop or a long line in your colour.',
          alt: 'Black tiles with red and white tracks, laid on a faint grid. One red track closes a loop.',
          how: 'The computer playing itself, to the end. Red has won with a loop.',
        },
        {
          name: 'Yavalath',
          played: 'yavalath',
          facts: 'Ludi and Cameron Browne, 2007',
          text: 'Four in a row wins, unless you make three in a row first. Then you lose.',
          alt: 'A hexagonal board with a line of black and white pieces down the middle',
          how: SELF('about 16 moves'),
        },
      ],
    ],
  },
  {
    id: 'new',
    title: 'People are still inventing',
    lead: 'In 1842 a board made of hexagons was something new. These days authors play on Cairo tilings and Celtic ones.',
    rows: [
      [
        {
          name: 'Agon',
          recorded: { game: 'board/race/fill/Agon', turn: 43 },
          facts: 'Anthony Peacock, 1842',
          text: 'One of the first games on hexagons. Bring your queen to the star in the middle, with her guards around her.',
          alt: 'A hexagonal board with yellow and red rings around a star, with queens and guards on the way to the middle',
          how: RECORDED,
        },
        {
          name: 'Morpharaoh',
          played: 'morpharaoh',
          facts: 'Dale W. Walton, 2021',
          text: 'Named after the Cairo tiling that its board is cut from. Every cell inside has five neighbours.',
          alt: 'A board of five-sided cells with a jagged edge, with orange and white pieces',
          how: SELF('about 24 moves'),
        },
        {
          name: 'Windflowers',
          played: 'windflowers',
          facts: 'Dale W. Walton, 2021',
          text: 'For two to four players, and still experimental by its author’s own account.',
          alt: 'A round green board with a net of triangles and squares, and glossy cream and brown pieces',
          how: SELF('about 20 moves'),
        },
      ],
      [
        {
          name: 'Paintscape',
          played: 'paintscape',
          facts: 'Michael Amundsen, 2022',
          text: 'Black and white stones fight for territory on a chessboard full of coloured tiles.',
          alt: 'A board of bright pink, red, yellow, cyan and brown tiles with black and white stones on the lower half',
          how: SELF('about 30 moves'),
        },
        {
          name: 'Kensington',
          recorded: { game: 'board/space/pattern/Kensington', turn: 60, board: true },
          facts: 'Brian Taylor and Peter Forbes, 1979',
          text: 'Named after Kensington Gardens in London, where the board is a mosaic. Hold all six corners of a hexagon, in white or in your own colour, and you win.',
          alt: 'A black board of hexagons, squares and triangles with red, blue and white-rimmed hexagons and red and blue discs on the corners',
          how: RECORDED,
        },
        {
          name: 'Quoridor',
          played: 'quoridor',
          facts: 'Mirko Marchesi, 1997',
          text: 'Walk to the far side, or spend your turn on a wall in front of the other player.',
          alt: 'A board of dark red squares with two pawns and many short yellow walls between the squares',
          how: SELF('about 20 moves'),
        },
        {
          name: 'Pylos',
          played: 'pylos',
          facts: 'David G. Royffe, 1993',
          text: 'Four balls in a square make room for one on top, and a pyramid grows.',
          alt: 'A wooden board with black and white balls, some of them stacked on top of others',
          how: SELF('about 20 moves'),
        },
      ],
      [
        {
          name: 'Celticator',
          recorded: { game: 'board/race/reach/Celticator', turn: 25, board: true },
          facts: 'Eric Piette, 2024',
          text: 'Quoridor again, on a Celtic tiling. The crosses are walls.',
          alt: 'A board of rounded, woven cells with two pawns and many red crosses',
          how: RECORDED,
        },
        {
          name: 'Triad',
          played: 'triad',
          facts: 'Cameron Browne, 2002',
          text: 'For three players, who settle the order of play as they go along.',
          alt: 'A hexagonal board in light green, blue and pink with red, green and blue pieces',
          how: SELF('about 24 moves'),
        },
        {
          name: 'Branching Coral',
          played: 'branching-coral',
          facts: 'Dale W. Walton, 2021',
          text: 'Every empty cell must keep a way out to the edge, so the stones grow in thin branches.',
          alt: 'A round blue-grey board of hexagons where brown and cream pieces form thin branches',
          how: SELF('about 30 moves'),
        },
        {
          name: 'Tennessee Waltz',
          played: 'tennessee-waltz',
          facts: 'Dale W. Walton, 2022',
          text: 'A game of making and breaking couples. A new pair must dance one step and push whatever is in its way.',
          alt: 'A small cream board of crossing lines with green and lilac pieces, many in pairs',
          how: 'The computer playing itself, to the end. Green has won after 17 turns.',
        },
      ],
    ],
  },
  {
    id: 'alone',
    title: 'For one player, or for none',
    rows: [
      [
        {
          name: 'Sudoku',
          played: 'sudoku',
          facts: 'French newspapers, nineteenth century',
          text: 'It was in the papers long before it had this name. The black digits were given, the blue ones filled in.',
          alt: 'A Sudoku partly filled in, with given digits in black and added digits in blue',
          how: 'Filled in by touch, with help from a solver.',
        },
        {
          name: 'Kakuro',
          played: 'kakuro',
          facts: 'Also known as Cross Sums',
          text: 'Each run of white cells must add up to the number written before it, and no digit may come twice.',
          alt: 'A crossword-like grid with sums in dark cells and blue digits in many of the white cells',
          how: 'Filled in by touch, with help from a solver.',
        },
        {
          name: 'Slitherlink',
          played: 'slitherlink',
          facts: 'Also known as Loop the Loop',
          text: 'Draw a single loop from dot to dot. A number says how many of the four sides around it belong to the loop.',
          alt: 'A grid of dots with numbers between them and parts of a thick black loop',
          how: 'Drawn by touch, with help from a solver.',
        },
      ],
      [
        {
          name: 'N Queens',
          played: 'n-queens',
          facts: '1848',
          text: 'Eight queens, none of which can take another. Six are in place. Where do the other two go?',
          alt: 'A chessboard with six white queens, none of them on the same row, column or diagonal',
          how: 'Six queens placed by touch.',
        },
        {
          name: 'Knight’s Tour',
          played: 'knights-tour',
          facts: 'India, from about 1500',
          text: 'Visit every square once with a single knight. A knight marks each square it has been to. This tour is 44 leaps long and not finished.',
          alt: 'A chessboard with a knight on each of the squares visited so far and some squares still empty',
          how: '44 leaps, made by touch.',
        },
        {
          name: 'Game of Life',
          played: 'game-of-life',
          facts: 'John Horton Conway, 1970',
          text: 'A game with no players. Cells live or die by their neighbours, and this small shape travels across the board.',
          alt: 'A large green grid with a small cluster of white discs in its lower half',
          how: 'After seven ticks of the clock.',
        },
      ],
    ],
  },
];

export const REPLAYS = {
  title: 'Eight whole games, from the first move to the last',
  lead: 'The original Ludii program recorded these while it picked its moves at random, so do not look for good ones. Our engine played them again and drew every turn.',
  games: [
    ['gyan-chaupar', 'Four players throw a die, climb the ladders and slide down the snakes, on their way to square 100.'],
    ['reversi', 'Every disc caught in a straight line between two others turns over. Watch the colours swing back and forth.'],
    ['oware', 'The seeds travel from hole to hole until one player has captured 25 of them.'],
    ['trax', 'The tiles must match their neighbours, so one tile can force the next. The game ends with a loop or a long line.'],
    ['bashni', 'Russian draughts from the nineteenth century. Captured pieces are not taken off. They go under the piece that took them, and towers grow.'],
    ['hex', 'Red and blue each try to join their own two sides of the board.'],
    ['baghchal', 'A game from Nepal, popular with Buddhist monks: four tigers against twenty goats. The goats come one by one, and these tigers eat all of them.'],
    ['plakoto', 'A relative of Backgammon from the eastern Mediterranean. Each player starts with all fifteen pieces on one point.'],
  ],
};

export const PHONE = {
  title: 'On the iPhone',
  lead: 'The iPhone app is written for the phone, with no web page inside, and the games run on the phone itself. These screens come from Apple’s iPhone simulator.',
  stories: [
    {
      title: 'Find something to play',
      text: 'All the games are in the library, each with a picture of its board. Search by name, read the rules, choose a board size and press Play.',
      shots: [
        ['library', 'The library with pictures of the first games, a search field and a button that says Try a game'],
        ['search', 'Search results for the word shogi, six boards large and small'],
        ['game-page-hex', 'The page of Hex with its board, a short history, the rules and a menu for the board size'],
      ],
    },
    {
      title: 'The board shows what you can do',
      text: 'Blue rings mark the pieces that can move. Touch a knight and dots show where it can go. When the game is over, the app says who won.',
      shots: [
        ['chess-knight-picked', 'A chess game with a knight picked up and blue dots on the squares it can reach'],
        ['backgammon', 'A backgammon game with a double four on the dice'],
        ['trax-won', 'The end of a game of Trax, won by the second player with a red loop'],
      ],
    },
    {
      title: 'It keeps secrets',
      text: 'In L’attaque you must not see the other army. The app covers the board and asks you to hand over the phone. Then it shows the next player only what they are allowed to know.',
      shots: [
        ['lattaque-pass', 'An empty screen that says Player 2’s turn, with a button that says I am Player 2'],
        ['lattaque-secrets', 'The second player’s view of L’attaque: a blue army with its ranks and red pieces marked with question marks'],
      ],
    },
    {
      title: 'Large boards, large letters, dark rooms',
      text: 'Pinch to look closer at the 804 pieces of Taikyoku Shogi, turn the phone on its side, switch to the dark look or make all the text bigger.',
      shots: [
        ['taikyoku-zoomed', 'Taikyoku Shogi zoomed in, so that the characters on the pieces can be read'],
        ['dark-table-chess', 'A chess game in the dark look'],
        ['largest-text-library', 'The library with very large text'],
        ['xiangqi-sideways', 'A game of Xiangqi with the phone on its side', 'wide'],
      ],
    },
  ],
};

export const WEBSITE = {
  title: 'In the browser',
  lead: 'The website has the same engine, the same games and the same boards. Nothing has to be installed.',
  shots: [
    ['screen-library', 'The library of the website, with rows of chess boards, a search field, buttons for the kinds of games and a menu for the number of players', 'All the games are in the library. Here it shows the chess family, 123 of them'],
    ['screen-game-page', 'The library with the page of Acedrex de los Cuatros Tiempos open beside it: a board with four small armies, its history and its rules', 'Every game has a page with its story and its rules. This is a chess for the four seasons, from the book of games of Alfonso X of Castile'],
    ['screen-table-moves', 'A chess game in which the white queen is picked up and the squares she can reach are marked', 'Touch the queen to see where she can go'],
    ['screen-table-dark', 'A game of Chinese Checkers for six in the dark look', 'The dark look, with the computer in all six seats'],
    ['screen-result', 'The last position of Morphy’s game, with the words Player 1 wins', 'Checkmate, Paris 1858'],
  ],
};

export const OWN = {
  title: 'Write your own game',
  lead: 'A game is a text file, and anybody can write one. This is a whole one, made up for this page and opened from a file on the computer. It is not in the collection. The app drew the board from it, worked out the moves and played the other side.',
  file: 'pinch-four.lud',
  parts: [
    ['(game "Pinch Four"', 'A name, and two players.'],
    ['    (equipment {', 'A hexagon with four cells to a side, and one kind of disc for each player.'],
    ['    (rules', 'On your turn, put a disc on any empty cell. A lone enemy disc that is now caught between two of yours comes off.'],
    ['        (end', 'Four in a line and you have won.'],
    ['(metadata', 'What the app tells people about the game.'],
  ],
  shots: [
    ['screen-own-file-played', 'The hexagonal board of Pinch Four with three white and five black discs, and blue dots on every cell where a disc can go', 'Some moves later. The computer has the black discs and has already taken some of ours.'],
    ['screen-own-file-page', 'The library with the page of Pinch Four open, showing its empty board, its description and its rules', 'Just opened from the file'],
  ],
};

export const WALL_WORDS = {
  title: 'All of them',
  lead: 'Here are all 1,296 games, each as it starts. They fill a square of 36 by 36, the same as the board of Taikyoku Shogi. Relatives sit next to each other.',
  hint: 'Point at a board or touch it to see it larger, or type a place, a person or a name to light up the games that match.',
  tries: ['India', 'tiger', 'Mongolia', 'Egypt', 'Conway', 'Chess', '1980'],
};

export const RIGHT = {
  title: 'How we know that it plays right',
  text: [
    'Ludii comes with recorded games. For 19 puzzles it has none, so there the original Java program made some for us. We play all of them again and compare every move. In our last full count all 1,296 games matched exactly. As this is written, another count is running with the newest fixes.',
    'We also let the original Java program write down 5,266 games in full: every position, every legal move, every throw of the dice and every ending. Ours agrees with 5,261 of them. Four of the others belong to Mini Wars, where the Java program draws the map by the clock, so it is never the same twice. In the last one, a Latin square of 31 by 31, the Java program itself crashes.',
    'Noughts and crosses can be played in 255,168 ways. We played every one of them, and the wins and draws came to the published numbers.',
    'The engine’s own test has played all 1,296 games to the end by touch, the way a finger would. 691 automatic tests pass.',
  ],
  openTitle: 'What is not finished',
  open: [
    'Nothing is released, and nothing has run on a real iPhone yet.',
    '786 of the games have been played in the iPhone app, in simulators, and all of them passed. The other 510 are still to come.',
    'An automatic check looks at how the games are drawn. By a reviewer’s count it finds nothing wrong in 1,106 of them. More fixes are under review.',
    'For 191 games the recordings do not show every way in which the game can end. We are still collecting extra games for those.',
    'The website draws the ends of lines square instead of round. Some boards there have a notch in a corner, and small dots and discs are missing from some pictures in its library. The iPhone app draws them as they should be.',
    'Some very large games are slow.',
    'The website’s own test of all games is still being reviewed.',
  ],
  close: 'Work on Every Board started on 22 December 2026. This page shows where it stood two days later, on the evening of 24 December. The name is a working title.',
};

export const CREDITS = {
  title: 'Thanks to Ludii',
  text: [
    'None of this would exist without <a href="https://ludii.games">Ludii</a>. The game files, the language they are written in and the recordings are its work, and this page takes its facts about the games from those files.',
    'Ludii is an initiative by Cameron Browne 2017-2023 (<a href="https://ludii.games">ludii.games</a>, <a href="https://github.com/Ludeme/Ludii">github.com/Ludeme/Ludii</a>), developed as part of the <a href="http://ludeme.eu">Digital Ludeme Project</a>, which was funded by the European Research Council (ERC Consolidator Grant #771292) and run by Cameron Browne at Maastricht University’s Department of Advanced Computing Sciences.',
    'Ludii is shared under the <a href="https://creativecommons.org/licenses/by-nc-nd/4.0/">Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International licence</a> (CC BY-NC-ND 4.0). Cameron Browne has allowed this version. It is not made by the authors of Ludii. The engine and both apps were written anew in Rust, TypeScript and Swift. The games belong to their own authors and publishers.',
  ],
  made: (recorded) =>
    `About the pictures: the screens were taken from the running website and from the iPhone app in Apple’s simulator. The boards were drawn by our engine. In the walk they are games that were played on the website for this page, except for ${recorded}, which are shown in the middle of one of Ludii’s recorded games. The small boards show how each game starts. Both come without the marks for possible moves. The typefaces are Rubik and Literata, both under the SIL Open Font License 1.1.`,
};
