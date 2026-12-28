"""Which file of the reference each rule is in."""
import re

# File, title, and patterns for the class and word of its rules. The first file that fits has it.
TOPICS = [
    ("matches", "Matches of several games", [r"game\.match\.", r".*MatchScore", r".*count\.Count Trials"]),
    ("game", "The parts of a game", [
        r"game\.Game", r"game\.equipment\.Equipment", r"game\.players\.", r"game\.mode\.",
        r"game\.rules\.Rules", r"game\.rules\.play\.Play", r"metadata\.Metadata"]),
    ("puzzles", "Puzzles", [
        r".*deductionPuzzle", r".*Satisfy", r".*\.Hints?$", r".*effect\.set\.Set Value$^",
        r".*sites\.Sites Hint", r".*is\.Is (Solved|Unique|Count|Sum)"]),
    ("hidden", "Hidden information", [r".* Hidden$(?<!graphics.board.Board Hidden)(?<!graphics.piece.Piece Hidden)"]),
    ("stacks", "Stacks and large pieces", [
        r".*TopLevel", r".* (Stack|Level|LevelTo|LevelFrom|LargePiece)$", r".*iterator\.Level",
        r".*foreach\.ForEachLevel", r".*PathExtent", r".*\.tile\.", r".*equipment\.other\.Dominoes",
        r".*Take Domino", r".* (PipsMatch|SidesMatch|Path)$", r".*NoStackOn", r".*Is Flat",
        r".*SitesPlatformBelow", r".* (Support|PyramidCorners)$", r".*state\.Rotations?$", r".* Rotation$"]),
    ("board-shapes", "Shapes of boards", [r".*graph\.generators\.", r"game\.util\.graph\.(Graph|Poly)"]),
    ("board-changes", "Changing and joining boards", [r".*graph\.operators\."]),
    ("board", "Boards, tracks, regions and maps", [
        r"game\.equipment\.container\.board\.", r"game\.equipment\.other\.(Map|Regions)",
        r"game\.util\.(math\.Pair|equipment\.(Region|Values))", r".*functions\.dim\."]),
    ("pieces", "Pieces, hands, dice and cards", [
        r"game\.equipment\.(component|container\.other)\.", r".*component\.Component", r"game\.util\.equipment\.Card",
        r".*dice\.Face", r".* (DiceEqual|DiceUsed|AnyDie|Pips|Die)$", r".*Pips$", r".*Roll", r".*card\.Card", r".*Deal",
        r".*PlayCard", r".*TrumpSuit"]),
    ("start", "Setting up", [r"game\.rules\.start\.", r"game\.util\.math\.Count"]),
    ("directions", "Directions", [r".*functions\.directions\."]),
    ("moves", "What a player does: (move ...)", [r".*decision\.Move"]),
    ("moves-parts", "The parts of a move", [
        r"game\.util\.moves\.", r".*effect\.(Then|Apply)$"]),
    ("moves-choice", "Which moves are allowed", [
        r".*operators\.logical\.", r".*operators\.foreach\.", r".*effect\.requirement\.", r".*effect\.Random"]),
    ("sowing", "Sowing", [r".*effect\.Sow"]),
    ("captures", "Capturing and changing pieces", [
        r".*effect\.(Remove|Custodial|Enclose|Intervene|Surround|Directional|Attract|Push|Flip|Promote)$",
        r".*effect\.take\."]),
    ("effects-moving", "Moving and placing as an effect", [
        r".*effect\.(Step|Slide|Hop|Leap|Shoot|FromTo|Add|Claim|Select|Pass)$"]),
    ("effects-state", "What a move changes besides pieces", [r".*nonDecision\.effect\."]),
    ("conditions-is", "Conditions: is", [r".*functions\.booleans\.is\."]),
    ("conditions", "Conditions: all, no, can, was and logic", [r".*functions\.booleans\."]),
    ("sites", "Sets of places", [r".*functions\.region\."]),
    ("counting", "Numbers: counting and measuring", [
        r".*ints\.(count|size)\.", r".*intArray\.sizes", r".*functions\.intArray\.players"]),
    ("numbers", "Numbers: arithmetic, lists and ranges", [
        r".*ints\.math\.", r".*floats\.", r".*functions\.intArray\.", r".*functions\.range\.", r".*ints\.ToInt"]),
    ("values", "Numbers: places, players and what is remembered", [r".*functions\.ints\."]),
    ("turns", "Phases, turns and repetition", [r"game\.rules\.(phase|meta)\."]),
    ("end", "Endings and scores", [r"game\.rules\.end\.", r"game\.util\.end\."]),
    ("looks-pieces", "How pieces look", [
        r"metadata\.graphics\.(piece|others)\.", r"metadata\.graphics\.show\.Show Piece"]),
    ("looks", "How a game looks", [r"metadata\.graphics\."]),
    ("about", "What a file says about its game", [r"metadata\.info\."]),
]  # fmt: skip


def topic_of(entry):
    for file, _, patterns in TOPICS:
        if any(re.match(rf"(?:{p})", entry.key) for p in patterns):
            return file
    raise KeyError(f"no topic for {entry.key}")
