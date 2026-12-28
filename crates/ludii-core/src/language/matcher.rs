//! Which class and constructor each bracket means, found as Java's `ArgClass.compile` finds it.
//!
//! Java tries classes, constructors and placements of the arguments in a fixed order and compiles
//! each argument again every time. Here the answer for one node and one wanted type is remembered,
//! which gives the same first success without the repeated work.

use crate::budget::Budget;

use super::checks::{self, Given};
use super::literal::{self, Meaning, capital};
use super::tokens::{Kind, Tree};
use super::{Arg, Call, Check, Class, Constructor, Parameter, table};

const AI: &str = "metadata.ai.Ai";

/// What an argument has to be.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Wanted {
    /// Full Java name of its class.
    pub class: &'static str,
    /// How many lists it is nested in.
    pub depth: usize,
}

impl Wanted {
    /// What the items have to be when this is a list.
    pub(super) fn item(self) -> Option<Self> {
        Some(Self { depth: self.depth.checked_sub(1)?, ..self })
    }
}

impl Parameter {
    pub(super) fn wanted(&self) -> Wanted {
        Wanted { class: self.class, depth: self.depth }
    }

    /// Whether an argument with this label, or without one, may go here.
    pub(super) fn takes_label(&self, label: Option<&str>) -> bool {
        match label {
            Some(label) => self.labelled && self.is_written(label),
            None => !self.labelled,
        }
    }

    /// Whether `label` is how an author writes the name, which may start with a capital.
    pub(super) fn is_written(&self, label: &str) -> bool {
        let (mut label, mut name) = (label.chars(), self.name.chars());
        let first = name.next().map(|c| c.to_ascii_lowercase());
        label.next() == first && label.as_str() == name.as_str()
    }
}

/// How a node is built for one wanted type.
pub(super) enum Choice {
    Call {
        class: &'static Class,
        /// The first placement that works. In a record as Java makes it, one for each constructor.
        placements: Vec<Placement>,
    },
    List,
    Skipped,
}

/// The arguments of a call put into the parameters of a constructor.
pub(super) struct Placement {
    pub constructor: &'static Constructor,
    /// The node given for each parameter.
    pub slots: Vec<Option<u32>>,
}

struct Answer {
    wanted: Wanted,
    choice: Option<Choice>,
}

pub(super) struct Matcher<'a> {
    pub tree: &'a Tree<'a>,
    pub budget: &'a Budget,
    /// What each bare word stands for. Other nodes have [`Meaning::Nothing`].
    pub meanings: Vec<Meaning>,
    /// The answers found so far for each node.
    answers: Vec<Vec<Answer>>,
    /// The nodes that something is known to be wrong with. They pass for anything, so that the
    /// search for the next problem can go on.
    excused: Vec<bool>,
    /// Whether to repeat list items the way Java's record of a compile does.
    as_java_records: bool,
}

/// The classes that `(name ...)` can mean where `class` is wanted, in the order to try.
pub(super) fn candidates(name: &str, class: &str) -> impl Iterator<Item = &'static Class> {
    table().constructs(&capital(name)).filter(move |c| c.fits(class) && !c.hidden)
}

/// The constructors of a class that an author can reach, in the order to try: that of the source.
/// Java's own order changes from run to run where several take the same arguments.
pub(super) fn constructors(class: &'static Class) -> Vec<&'static Constructor> {
    let usable = |c: &&Constructor| !c.hidden && !c.checks.contains(&Check::Never);
    class.constructors.iter().filter(usable).collect()
}

impl<'a> Matcher<'a> {
    pub(super) fn new(tree: &'a Tree<'a>, budget: &'a Budget, as_java_records: bool) -> Self {
        let meanings = tree.nodes.iter().map(|node| match node.kind {
            Kind::Word(word) => literal::meaning(word),
            _ => Meaning::Nothing,
        });
        let answers = tree.nodes.iter().map(|_| vec![]).collect();
        let excused = vec![false; tree.nodes.len()];
        Self { tree, budget, meanings: meanings.collect(), answers, excused, as_java_records }
    }

    /// Lets a node pass for anything from now on. Says whether it did not do so before.
    pub(super) fn excuse(&mut self, node: u32) -> bool {
        self.answers.iter_mut().for_each(Vec::clear);
        !std::mem::replace(&mut self.excused[node as usize], true)
    }

    /// Lets a node pass only for what it is again.
    pub(super) fn readmit(&mut self, node: u32) {
        self.answers.iter_mut().for_each(Vec::clear);
        self.excused[node as usize] = false;
    }

    /// Whether a bare word stands for nothing at all.
    pub(super) fn is_unknown_word(&self, node: u32) -> bool {
        matches!(self.tree.node(node).kind, Kind::Word(_))
            && matches!(self.meanings[node as usize], Meaning::Nothing)
    }

    /// How many of some arguments need a parameter. Those that are excused can do without.
    fn count_needing(&self, arguments: &[u32]) -> usize {
        arguments.iter().filter(|&&node| !self.excused[node as usize]).count()
    }

    /// Whether the node can be what is wanted.
    pub(super) fn matches(&mut self, node: u32, wanted: Wanted) -> bool {
        if !self.budget.spend(1) {
            return false;
        }
        let Wanted { class, depth } = wanted;
        if self.excused[node as usize] {
            return true;
        }
        match self.tree.node(node).kind {
            Kind::Word(_) => depth == 0 && self.meanings[node as usize].as_class(class).is_some(),
            Kind::Quoted(_) => depth == 0 && literal::takes_text(class),
            Kind::Call(_) | Kind::List => {
                if let Some(answer) = self.answer(node, wanted) {
                    return answer.choice.is_some();
                }
                let choice = self.choose(node, wanted);
                let found = choice.is_some();
                self.answers[node as usize].push(Answer { wanted, choice });
                found
            }
        }
    }

    fn answer(&self, node: u32, wanted: Wanted) -> Option<&Answer> {
        self.answers[node as usize].iter().find(|answer| answer.wanted == wanted)
    }

    /// How a call or list that [`matches`](Self::matches) accepted is built.
    pub(super) fn choice(&self, node: u32, wanted: Wanted) -> Option<&Choice> {
        self.answer(node, wanted)?.choice.as_ref()
    }

    fn choose(&mut self, node: u32, wanted: Wanted) -> Option<Choice> {
        let tree = self.tree;
        let Kind::Call(name) = tree.node(node).kind else {
            let item = wanted.item()?;
            let all = tree.children(node).iter().all(|&child| self.matches(child, item));
            return all.then_some(Choice::List);
        };
        if wanted.depth > 0 {
            return None;
        }
        for class in candidates(name, wanted.class) {
            if class.name == AI {
                return Some(Choice::Skipped);
            }
            let mut placements = vec![];
            for constructor in constructors(class) {
                let accepts = |given: &Given| checks::check(class, given).is_ok();
                placements.extend(self.place(node, constructor, accepts));
                if !placements.is_empty() && !self.as_java_records {
                    break;
                }
            }
            if !placements.is_empty() {
                return Some(Choice::Call { class, placements });
            }
        }
        None
    }

    /// The first way to put the arguments of `node` into the parameters that `accepts` allows.
    ///
    /// The arguments keep their order. Each parameter takes the next one if it can, and is left empty
    /// only after that has failed.
    pub(super) fn place(
        &mut self,
        node: u32,
        constructor: &'static Constructor,
        accepts: impl Fn(&Given) -> bool,
    ) -> Option<Placement> {
        let arguments = self.tree.children(node);
        let parameters = &constructor.parameters;
        let needed = parameters.iter().filter(|p| !p.optional).count();
        if arguments.len() < needed || self.count_needing(arguments) > parameters.len() {
            return None;
        }
        let mut placement = Placement { constructor, slots: Vec::with_capacity(parameters.len()) };
        let mut unplaced = arguments;
        loop {
            if !self.budget.spend(1) {
                return None;
            }
            let slots = &mut placement.slots;
            if let Some(parameter) = parameters.get(slots.len()) {
                if self.count_needing(unplaced) <= parameters.len() - slots.len() {
                    if let [next, rest @ ..] = unplaced
                        && self.fits(*next, parameter)
                    {
                        slots.push(Some(*next));
                        unplaced = rest;
                        continue;
                    }
                    if parameter.optional {
                        slots.push(None);
                        continue;
                    }
                }
            } else if self.count_needing(unplaced) == 0 && accepts(&Given::new(self, &placement)) {
                return Some(placement);
            }
            // Take arguments back up to the last one that a later parameter may have instead.
            let slots = &mut placement.slots;
            loop {
                if slots.pop()?.is_some() {
                    unplaced = &arguments[arguments.len() - unplaced.len() - 1..];
                    if parameters[slots.len()].optional {
                        slots.push(None);
                        break;
                    }
                }
            }
        }
    }

    /// Whether the node, with its label, can be the argument for `parameter`.
    pub(super) fn fits(&mut self, node: u32, parameter: &Parameter) -> bool {
        let label = self.tree.node(node).label;
        (parameter.takes_label(label) || self.excused[node as usize])
            && self.matches(node, parameter.wanted())
    }

    /// Writes out the match of a node that [`matches`](Self::matches) accepted.
    pub(super) fn build(&self, node: u32, wanted: Wanted) -> Option<Arg> {
        if !self.budget.spend(1) {
            return None;
        }
        match &self.tree.node(node).kind {
            Kind::Word(_) => self.meanings[node as usize].as_class(wanted.class),
            Kind::Quoted(text) => literal::text_as(text, wanted.class),
            Kind::Call(_) | Kind::List => match self.choice(node, wanted)? {
                Choice::Skipped => Some(Arg::Skipped),
                Choice::Call { class, placements } => {
                    self.call(node, class, placements.first()?).map(Arg::Call)
                }
                Choice::List => {
                    let item = wanted.item()?;
                    let mut items = vec![];
                    for &child in self.tree.children(node) {
                        if let Some(Choice::Call { class, placements }) = self.choice(child, item) {
                            for placement in placements {
                                items.push(Arg::Call(self.call(child, class, placement)?));
                            }
                        } else {
                            items.push(self.build(child, item)?);
                        }
                    }
                    Some(Arg::List(items))
                }
            },
        }
    }

    fn call(&self, node: u32, class: &'static Class, placement: &Placement) -> Option<Call> {
        let constructor = placement.constructor;
        let parameters = constructor.parameters.iter().zip(&placement.slots);
        // A loop takes less of the stack at each level than `collect` does.
        let mut args = Vec::with_capacity(constructor.parameters.len());
        for (parameter, slot) in parameters {
            args.push(match *slot {
                Some(given) => self.build(given, parameter.wanted())?,
                None => Arg::Missing,
            });
        }
        Some(Call::new(class, constructor, args, self.tree.node(node).span))
    }
}
