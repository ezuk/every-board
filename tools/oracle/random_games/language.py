"""The language table and Java's typed call trees, for families that change shipped games."""

import collections
import json
import pathlib
import re

TABLE = pathlib.Path(__file__).resolve().parents[3] / "crates/ludii-core/data/language.txt"
INTS = ("java.lang.Integer", "int", "game.functions.ints.IntConstant", "game.functions.dim.DimConstant")
BOOLS = ("java.lang.Boolean", "boolean", "game.functions.booleans.BooleanConstant")
FLOATS = ("java.lang.Float", "float", "game.functions.floats.FloatConstant")
TEXT = "java.lang.String"

Parameter = collections.namedtuple("Parameter", "name type depth flags")
# `kind` is `construct` or `new`. `limits` are the pairs of a check and the parameters it is about.
Form = collections.namedtuple("Form", "class_name kind parameters limits")
# A place in a tree that holds a value: `holder[index]`, of type `type` inside `depth` lists.
Place = collections.namedtuple("Place", "holder index type depth flags owner")


class Call:
    """One construct with a value, or None, for each parameter of its form."""

    def __init__(self, form, args):
        self.form = form
        self.args = args


class Word:
    """A plain word or number, with the class Java reads it as."""

    def __init__(self, text, class_name):
        self.text = text
        self.class_name = class_name


class Language:
    """What fits where."""

    def __init__(self, table=TABLE):
        self.names = {}
        self.words = collections.defaultdict(list)
        self.supertypes = {}
        self.hidden = set()
        self.forms = collections.defaultdict(list)
        self.subtypes = collections.defaultdict(list)
        shown = {}
        class_name = None
        for line in table.open(encoding="utf-8"):
            kind, *parts = line.rstrip("\n").split("\t")
            if kind == "symbol":
                self._add_symbol(*parts)
            elif kind == "tostring":
                shown[parts[0]] = parts[1]
            elif kind == "terminal":
                self._add_terminal(*parts)
            elif kind == "class":
                class_name, flags, supertypes = parts
                self.supertypes[class_name] = set(supertypes.split(","))
                if flags != "-":
                    self.hidden.add(class_name)
                for supertype in self.supertypes[class_name]:
                    self.subtypes[supertype].append(class_name)
            elif kind == "exec" and parts[1] != "hidden":
                self.forms[class_name].append(Form(class_name, parts[0], _parameters(parts[2]), []))
            elif kind == "check":
                self._add_check(class_name, parts[0], parts[1] if len(parts) > 1 else "")
        for constant, text in shown.items():
            for words in self.words.values():
                words[:] = [Word(text, w.class_name) if f"{w.class_name}.{w.text}" == constant else w for w in words]

    def _add_symbol(self, name, classes):
        for class_name in classes.split(","):
            # A sign such as `+` comes before the same thing as a word.
            if class_name not in self.names or not name[0].isalpha():
                self.names[class_name] = name[0].lower() + name[1:]

    def _add_terminal(self, name, constants):
        for constant in constants.split(","):
            class_name, word = constant.rsplit(".", 1)
            self.words[class_name].append(Word(word, class_name))

    def _add_check(self, class_name, kind, detail):
        if self.forms[class_name] and kind == "never":
            self.forms[class_name].pop()
        elif self.forms[class_name] and kind in ("exactly-one", "at-most-one", "at-least-one"):
            self.forms[class_name][-1].limits.append((kind, detail.split(",")))

    def fits(self, class_name, wanted):
        return class_name == wanted or wanted in self.supertypes.get(class_name, ())

    def buildable(self, wanted):
        """The classes with a name in the language that fit a type."""
        return [c for c in self.subtypes[wanted] if c not in self.hidden and c in self.names and self.forms[c]]

    def choices(self, wanted):
        """The plain words that fit a type."""
        return [word for c in self.subtypes[wanted] or [wanted] for word in self.words.get(c, ())]

    def accepts(self, value, wanted, depth):
        """Whether a value fits a type inside this many lists."""
        if isinstance(value, list):
            return depth > 0 and all(self.accepts(item, wanted, depth - 1) for item in value)
        if depth > 0:
            return False
        if isinstance(value, Call):
            return self.fits(value.form.class_name, wanted)
        if isinstance(value, Word):
            return self.fits(value.class_name, wanted)
        return value is None or wanted == TEXT

    def form_for(self, class_name, args):
        """The first form of a construct that these values fit."""
        for form in self.forms[class_name]:
            if len(form.parameters) == len(args) and all(
                set(p.flags) & set("oab") if arg is None else self.accepts(arg, p.type, p.depth)
                for p, arg in zip(form.parameters, args)
            ):
                return form
        raise ValueError(f"no form of {class_name} fits")

    def read(self, line):
        """A call tree that Java wrote."""
        tokens = re.findall(r'(?:\w+:)?(?:[(){}]|"(?:[^"\\]|\\.)*"|[^\s(){}]+)', line)
        tokens = [re.sub(r"^\w+:", "", token) for token in tokens]
        value, _ = self._read(tokens, 0)
        return value

    def _read(self, tokens, at):
        token = tokens[at]
        if token in ("(", "{"):
            items = []
            at += 1
            while tokens[at] not in (")", "}"):
                item, at = self._read(tokens, at)
                items.append(item)
            if token == "{":
                return items, at + 1
            class_name, *args = items
            return Call(self.form_for(class_name.text, args), args), at + 1
        if token == "-":
            return None, at + 1
        if token[0] == '"':
            return json.loads(token), at + 1
        class_name, sign, value = token.partition("=")
        if sign:
            return Word(value, class_name), at + 1
        class_name, _, word = token.rpartition(".")
        if class_name in self.words:
            return Word(word, class_name), at + 1
        return Word(token, ""), at + 1

    def write(self, value, depth=0):
        """The text of a value."""
        if isinstance(value, list):
            return "{" + " ".join(self.write(item, depth) for item in value) + "}"
        if isinstance(value, Word):
            return value.text
        if isinstance(value, str):
            return '"' + value.replace('"', "'") + '"'
        parts = [self.names[value.form.class_name]]
        for parameter, arg in zip(value.form.parameters, value.args):
            if arg is not None:
                label = f"{parameter.name}:" if "n" in parameter.flags else ""
                parts.append(label + self.write(arg, depth + 1))
        gap = "\n" + " " * depth if sum(map(len, parts)) > 90 else " "
        return "(" + gap.join(parts) + ")"

    def places(self, value):
        """Every place inside a value, the outer ones first."""
        if isinstance(value, Call):
            for index, parameter in enumerate(value.form.parameters):
                place = Place(value.args, index, parameter.type, parameter.depth, parameter.flags, value)
                yield from self._inside(place)

    def _inside(self, place):
        yield place
        value = place.holder[place.index]
        if isinstance(value, list):
            for index in range(len(value)):
                yield from self._inside(Place(value, index, place.type, place.depth - 1, "", place.owner))
        else:
            yield from self.places(value)


def _parameters(text):
    if text == "-":
        return []
    parameters = []
    for part in text.split("|"):
        name, class_name, flags = part.split(";")
        depth = class_name.count("[]")
        parameters.append(Parameter(name, class_name.replace("[]", ""), depth, flags.replace("-", "")))
    return parameters
