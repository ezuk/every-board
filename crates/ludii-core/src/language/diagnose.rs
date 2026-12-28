//! Finds the most specific reason why a node that had to match did not.
//!
//! Every constructor of every class the node could mean is tried. The ones that took the most
//! arguments say what was expected of the first argument that did not fit.

use super::checks::{self, Given};
use super::instead::{Instead, instead};
use super::literal::capital;
use super::matcher::{Matcher, Wanted, candidates, constructors};
use super::names::{describe, in_brackets, keyword, shorten};
use super::tokens::Kind;
use super::{Class, Constructor, Parameter, Problem, table};
use crate::spelling::nearest;

/// A problem, and the node that a further search has to leave out to find the next one.
pub(super) struct Found {
    pub(super) problem: Problem,
    pub(super) node: u32,
}

impl Found {
    fn new(message: String, matcher: &Matcher, node: u32) -> Self {
        Self { problem: Problem::invalid(message, matcher.tree.node(node).span), node }
    }

    /// Adds the forms that the call around it could have had, unless a smaller call is known.
    fn in_call(mut self, attempts: &[Attempt]) -> Self {
        if self.problem.forms.is_empty() {
            let forms = attempts.iter().map(|attempt| (attempt.class, attempt.constructor));
            self.problem.forms = forms.collect();
        }
        self
    }
}

/// Why `node` is none of the `wanted` things. `role` says what it was for, such as " for 'dim'".
pub(super) fn explain(matcher: &mut Matcher, node: u32, wanted: &[Wanted], role: &str) -> Found {
    let tree = matcher.tree;
    let found = match &tree.node(node).kind {
        Kind::Word(word) => format!("'{}'", shorten(word)),
        Kind::Quoted(text) => format!("\"{}\"", shorten(text).escape_debug()),
        Kind::List => return explain_list(matcher, node, wanted, role),
        Kind::Call(name) => {
            let mut classes: Vec<&'static Class> = vec![];
            for wanted in wanted.iter().filter(|wanted| wanted.depth == 0) {
                for class in candidates(name, wanted.class) {
                    if !classes.contains(&class) {
                        classes.push(class);
                    }
                }
            }
            if !classes.is_empty() {
                return explain_call(matcher, node, name, &classes);
            }
            format!("({name} ...)")
        }
    };
    let mut message = format!("Expected {}{role}, but found {found}", expected(wanted));
    if matcher.is_unknown_word(node)
        && let Kind::Word(word) = tree.node(node).kind
    {
        let meant = meant_word(word, wanted).map(str::to_owned);
        message.push_str(", which is not a word of the language");
        match (&meant, instead(word)) {
            (Some(meant), _) => message.push_str(&format!(". Did you mean '{meant}'?")),
            (None, Some(Instead { advice, example, .. })) => {
                message.push_str(&format!(". {advice}: {example}"));
            }
            (None, None) => {}
        }
        let mut found = Found::new(message, matcher, node);
        found.problem.meant = meant;
        return found;
    }
    let mut items = wanted.iter().filter_map(|wanted| wanted.item());
    let mut meant = None;
    if items.any(|item| matcher.matches(node, item)) {
        message.push_str(BRACES);
    } else if let Kind::Call(name) = tree.node(node).kind {
        let hint;
        (hint, meant) = misplaced(matcher, node, name, wanted);
        message.push_str(&hint);
    }
    let mut found = Found::new(message, matcher, node);
    found.problem.meant = meant;
    found
}

/// How a call that cannot be written here can be, or the similar name that was meant.
fn misplaced(
    matcher: &mut Matcher,
    node: u32,
    name: &str,
    wanted: &[Wanted],
) -> (String, Option<String>) {
    /// The most rules that are listed.
    const MOST: usize = 5;
    let directly: Vec<Wanted> = wanted.iter().copied().filter(|wanted| wanted.depth == 0).collect();
    let wanted: Vec<Wanted> = wanted.iter().map(|&wanted| Wanted { depth: 0, ..wanted }).collect();
    let fits =
        |name: &&str| wanted.iter().any(|wanted| candidates(name, wanted.class).next().is_some());
    let names: Vec<String> = table().names().map(keyword).collect();
    // Such as the singular of a name that the language has only as a plural.
    let is_form = |near: &&str| near.len() >= 4 && near.starts_with(name) || name.starts_with(near);
    let near = nearest(name, names.iter().map(String::as_str).filter(fits).filter(is_form));
    if let Some(near) = near {
        return (format!(". Did you mean '({near} ...)'?"), Some(near.to_owned()));
    }
    // Such as an effect that needs (then ...) around it. A list needs braces too, so it is left out.
    let around = directly.iter().filter(|wanted| wanted.class.contains('.')).find(|wanted| {
        let class = table().class(wanted.class);
        class.is_some_and(|class| {
            constructors(class).into_iter().any(|constructor| {
                let attempt = attempt(matcher, &[node], class, constructor);
                let rest =
                    |&slot: &usize| constructor.parameters[slot..].iter().all(|p| p.optional);
                attempt.taken == 1 && attempt.reached.iter().any(rest)
            })
        })
    });
    if let Some(around) = around {
        let around = in_brackets(around.class).trim_end_matches(" ...)").to_owned();
        return (format!(". Write '{around} ({name} ...))'"), None);
    }
    let shown = table().classes().iter().filter(|class| !class.hidden);
    let takes = |class: &&'static Class| {
        let mut parameters = constructors(class).into_iter().flat_map(|c| &c.parameters);
        parameters.any(|parameter| candidates(name, parameter.class).next().is_some())
    };
    let mut around: Vec<String> =
        shown.filter(takes).map(|class| in_brackets(class.name)).collect();
    around.sort_unstable();
    around.dedup();
    if around.is_empty() || around.len() > MOST {
        return (String::new(), None);
    }
    (format!(". It belongs in {}", around.join(" or ")), None)
}

/// The word that was probably meant, among those that can be written here.
fn meant_word(word: &str, wanted: &[Wanted]) -> Option<&'static str> {
    let fits = |class: &'static str| {
        let class = table().class(class);
        class.is_some_and(|class| wanted.iter().any(|wanted| class.fits(wanted.class)))
    };
    let words = table().all_words().filter(|(_, meaning)| fits(meaning.class));
    let words: Vec<&'static str> = words.map(|(name, _)| name).collect();
    nearest(word, words.iter().copied()).or_else(|| {
        // People also write longer or shorter forms, such as Winner for Win.
        let is_form = |name: &&&str| {
            let (short, long) =
                if name.len() < word.len() { (**name, word) } else { (word, **name) };
            let start = long.get(..short.len());
            short.len() >= 3 && start.is_some_and(|start| start.eq_ignore_ascii_case(short))
        };
        words.iter().filter(is_form).min_by_key(|name| (name.len(), **name)).copied()
    })
}

/// Lists the first few things that would do.
fn expected(wanted: &[Wanted]) -> String {
    let mut kinds: Vec<String> = vec![];
    // Several sets of words are listed as one.
    let is_words = |wanted: &Wanted| {
        wanted.depth == 0
            && table().class(wanted.class).is_some_and(|class| class.kind == super::Kind::Words)
    };
    let sets: Vec<&Wanted> = wanted.iter().filter(|wanted| is_words(wanted)).collect();
    let mut words: Vec<&str> =
        sets.iter().flat_map(|wanted| table().words_of(wanted.class)).collect();
    words.sort_unstable();
    words.dedup();
    let is_merged = sets.len() > 1 && words.len() <= 30;
    if is_merged {
        kinds.push(format!("one of {}", words.join(", ")));
    }
    for &wanted in wanted.iter().filter(|wanted| !(is_merged && is_words(wanted))) {
        let kind = describe(wanted);
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    if kinds.len() > 4 {
        kinds.truncate(4);
        kinds.push("something else".to_owned());
    }
    // Some descriptions have an "or" of their own.
    let is_long = kinds.iter().any(|kind| kind.contains(" or "));
    kinds.join(if is_long { ", or " } else { " or " })
}

fn explain_list(matcher: &mut Matcher, node: u32, wanted: &[Wanted], role: &str) -> Found {
    let tree = matcher.tree;
    let items: Vec<Wanted> = wanted.iter().filter_map(|wanted| wanted.item()).collect();
    if items.is_empty() {
        let message = format!("Expected {}{role}, not a list in braces", expected(wanted));
        return Found::new(message, matcher, node);
    }
    for &child in tree.children(node) {
        if !items.iter().any(|&item| matcher.matches(child, item)) {
            return explain(matcher, child, &items, role);
        }
    }
    let message = format!(
        "The items of this list are not all of one kind: expected {}{role}",
        expected(wanted)
    );
    Found::new(message, matcher, node)
}

/// How far one constructor got with the arguments.
struct Attempt {
    class: &'static Class,
    constructor: &'static Constructor,
    /// The most arguments it could take.
    taken: usize,
    /// The parameters reached once that many were taken.
    reached: Vec<usize>,
}

fn attempt(
    matcher: &mut Matcher,
    arguments: &[u32],
    class: &'static Class,
    constructor: &'static Constructor,
) -> Attempt {
    let parameters = &constructor.parameters;
    let (mut taken, mut reached) = (0, with_skipped(parameters, &[0]));
    while let Some(&argument) = arguments.get(taken) {
        let mut next = vec![];
        for &slot in &reached {
            if parameters.get(slot).is_some_and(|parameter| matcher.fits(argument, parameter)) {
                next.push(slot + 1);
            }
        }
        if next.is_empty() {
            break;
        }
        (taken, reached) = (taken + 1, with_skipped(parameters, &next));
    }
    Attempt { class, constructor, taken, reached }
}

/// The places in `slots`, and those that can be reached from them by leaving out arguments.
fn with_skipped(parameters: &[Parameter], slots: &[usize]) -> Vec<usize> {
    let mut reached = vec![];
    for slot in 0..=parameters.len() {
        let skipped = slot > 0 && parameters[slot - 1].optional && reached.contains(&(slot - 1));
        if skipped || slots.contains(&slot) {
            reached.push(slot);
        }
    }
    reached
}

fn explain_call(matcher: &mut Matcher, node: u32, name: &str, classes: &[&'static Class]) -> Found {
    let tree = matcher.tree;
    let arguments = tree.children(node);
    let mut attempts = vec![];
    for &class in classes {
        for constructor in constructors(class) {
            attempts.push(attempt(matcher, arguments, class, constructor));
        }
    }
    let Some(taken) = attempts.iter().map(|attempt| attempt.taken).max() else {
        return Found::new(format!("({name} ...) cannot be written here"), matcher, node);
    };
    attempts.retain(|attempt| attempt.taken == taken);
    let Some(&argument) = arguments.get(taken) else {
        let message = explain_full(matcher, node, name, &attempts);
        return Found::new(message, matcher, node).in_call(&attempts);
    };

    let label = tree.node(argument).label;
    let next = attempts.iter().flat_map(|attempt| {
        let parameters = &attempt.constructor.parameters;
        attempt.reached.iter().filter_map(|&slot| parameters.get(slot))
    });
    let (fitting, others): (Vec<_>, Vec<_>) = next.partition(|p| p.takes_label(label));
    if let Some(first) = fitting.first() {
        let wanted: Vec<_> = fitting.iter().map(|parameter| parameter.wanted()).collect();
        let role = match label {
            Some(label) => format!(" for '{label}:' in ({name} ...)"),
            None if fitting.iter().all(|parameter| parameter.name == first.name) => {
                format!(" for '{}' in ({name} ...)", keyword(first.name))
            }
            None => format!(" in ({name} ...)"),
        };
        let mut found = explain(matcher, argument, &wanted, &role);
        if found.node == argument
            && !found.problem.message.ends_with(BRACES)
            && need_braces(matcher, &arguments[..=taken], classes)
        {
            found.problem.message.push_str(BRACES);
        } else if found.node == argument
            && label.is_none()
            && !found.problem.message.contains(". ")
            && let Some(labelled) =
                others.iter().find(|p| p.labelled && matcher.matches(argument, p.wanted()))
        {
            let hint = format!(". Write '{}:' in front of it", keyword(labelled.name));
            found.problem.message.push_str(&hint);
        }
        return found.in_call(&attempts);
    }
    let (message, node) = match (label, others.iter().find(|parameter| parameter.labelled)) {
        (Some(label), _) => {
            let (message, meant) = wrong_label(name, label, classes);
            let mut found = Found::new(message, matcher, argument);
            found.problem.meant = meant;
            return found.in_call(&attempts);
        }
        (None, Some(parameter)) => {
            let label = keyword(parameter.name);
            (format!("({name} ...) expects '{label}:' in front of this argument"), argument)
        }
        // The call has to go as a whole, because leaving out an argument does not free its place.
        (None, None) => {
            let several = need_braces(matcher, &arguments[..=taken], classes);
            let hint = if several { BRACES } else { "" };
            (format!("({name} ...) has too many arguments{hint}"), node)
        }
    };
    let mut found = Found::new(message, matcher, node).in_call(&attempts);
    found.problem.span = tree.node(argument).span;
    found
}

const BRACES: &str = ". A list needs braces around it, even with only one item: { ... }";

/// Whether at least two arguments at the end are of one kind, and would do as the items of a list.
fn need_braces(matcher: &mut Matcher, arguments: &[u32], classes: &[&'static Class]) -> bool {
    let tree = matcher.tree;
    let kind = |node: &u32| std::mem::discriminant(&tree.node(*node).kind);
    let last = arguments.last().map(kind);
    let alike = arguments.iter().rev().take_while(|node| Some(kind(node)) == last).count();
    let constructors: Vec<_> = classes
        .iter()
        .flat_map(|&class| constructors(class).into_iter().map(move |c| (class, c)))
        .collect();
    (2..=alike).any(|count| {
        let (start, items) = arguments.split_at(arguments.len() - count);
        constructors.iter().any(|&(class, constructor)| {
            let attempt = attempt(matcher, start, class, constructor);
            attempt.taken == start.len()
                && attempt.reached.iter().any(|&slot| {
                    let parameter = constructor.parameters.get(slot);
                    let item = parameter.and_then(|parameter| parameter.wanted().item());
                    item.is_some_and(|item| items.iter().all(|&node| matcher.matches(node, item)))
                })
        })
    })
}

/// What to say about a label that nothing takes here, and the one that was probably meant.
fn wrong_label(name: &str, label: &str, classes: &[&'static Class]) -> (String, Option<String>) {
    let constructors = classes.iter().flat_map(|class| constructors(class));
    let labelled = constructors.flat_map(|c| &c.parameters).filter(|p| p.labelled);
    let labelled: Vec<_> = labelled.collect();
    let shown = shorten(label);
    if labelled.iter().any(|parameter| parameter.is_written(label)) {
        return (format!("'{shown}:' cannot be used at this point of ({name} ...)"), None);
    }
    let mut message = format!("({name} ...) has no argument called '{shown}'");
    let meant = nearest(label, labelled.iter().map(|parameter| parameter.name));
    let meant = meant.map(|near| format!("{}:", keyword(near)));
    if let Some(near) = &meant {
        message.push_str(&format!(". Did you mean '{near}'?"));
    }
    (message, meant)
}

/// Every argument was taken, so something is missing or the constructor turned them down.
fn explain_full(matcher: &mut Matcher, node: u32, name: &str, attempts: &[Attempt]) -> String {
    /// The arguments that would complete the call with the fewest additions.
    struct Missing {
        count: usize,
        name: &'static str,
        labelled: bool,
        wanted: Vec<Wanted>,
    }
    let mut missing: Option<Missing> = None;
    for &Attempt { class, constructor, ref reached, .. } in attempts {
        if let Some(placement) = matcher.place(node, constructor, |_| true)
            && let Err(reason) = checks::check(class, &Given::new(matcher, &placement))
        {
            return format!("({name} ...) {reason}");
        }
        for &slot in reached {
            let mut required = constructor.parameters[slot..].iter().filter(|p| !p.optional);
            let Some(first) = required.next() else { continue };
            let count = 1 + required.count();
            match &mut missing {
                Some(least) if least.count < count => {}
                Some(least) if least.count == count => least.wanted.push(first.wanted()),
                _ => {
                    let (name, labelled, wanted) =
                        (first.name, first.labelled, vec![first.wanted()]);
                    missing = Some(Missing { count, name, labelled, wanted });
                }
            }
        }
    }
    match missing {
        Some(Missing { name: parameter, labelled, wanted, .. }) => {
            let colon = if labelled { ":" } else { "" };
            let parameter = keyword(parameter);
            format!("({name} ...) is missing '{parameter}{colon}': {}", expected(&wanted))
        }
        None => format!("({name} ...) cannot take these arguments together"),
    }
}

/// The names and words that mean nothing anywhere, which are the clearest things to report. They are
/// excused from now on.
pub(super) fn unknown_words(matcher: &mut Matcher, most: usize) -> Vec<Found> {
    let mut found: Vec<Found> = vec![];
    // What is inside of something unknown says nothing by itself.
    let mut inside = vec![false; matcher.tree.nodes.len()];
    for (id, node) in (0..).zip(&matcher.tree.nodes) {
        if let Kind::Call(name) = node.kind
            && unknown_name(name).is_some()
        {
            matcher.tree.children(id).iter().for_each(|&child| inside[child as usize] = true);
        }
    }
    for (id, node) in (0..).zip(&matcher.tree.nodes) {
        if found.len() == most || !matcher.budget.spend(1) {
            break;
        }
        let (message, meant) = match node.kind {
            Kind::Call(name) => match unknown_name(name) {
                Some(unknown) => unknown,
                None => continue,
            },
            Kind::Word(word) if matcher.is_unknown_word(id) && !inside[id as usize] => {
                unknown_word(word)
            }
            _ => continue,
        };
        let mut unknown = Found::new(message, matcher, id);
        unknown.problem.meant = meant;
        found.push(unknown);
    }
    found.iter().for_each(|found| _ = matcher.excuse(found.node));
    found
}

/// Says what was expected instead of unknown words, where the text around them can be read.
pub(super) fn clarify(matcher: &mut Matcher, root: u32, wanted: Wanted, found: &mut [Found]) {
    for found in found {
        let node = found.node;
        if !matcher.is_unknown_word(node) || is_call_name(matcher, node) {
            continue;
        }
        matcher.readmit(node);
        if !matcher.matches(root, wanted) {
            let why = explain(matcher, root, &[wanted], "");
            if why.node == node {
                *found = why;
            }
        }
        matcher.excuse(node);
    }
}

/// Whether a bare word is the name of something that has to be in brackets.
fn is_call_name(matcher: &Matcher, node: u32) -> bool {
    let Kind::Word(word) = matcher.tree.node(node).kind else { return false };
    word.starts_with(|c: char| c.is_ascii_lowercase())
        && table().constructs(&capital(word)).any(|class| !class.hidden)
}

/// What is wrong with a name after an opening bracket, if anything, and what was probably meant.
fn unknown_name(name: &str) -> Option<(String, Option<String>)> {
    let shown = shorten(name);
    if name.starts_with('"') {
        return Some((format!("There is no definition called {shown}"), None));
    }
    if name.starts_with(|c: char| c.is_ascii_uppercase()) {
        let message = format!("'({shown}' should start with a small letter");
        return Some((message, Some(keyword(name))));
    }
    if table().constructs(&capital(name)).any(|class| !class.hidden) {
        return None;
    }
    if let Some((first, rest)) = joined(name) {
        let message =
            format!("'({shown} ...)' is not part of the language. Write '({first} {rest} ...)'");
        return Some((message, None));
    }
    if let Some(instead) = instead(name) {
        let Instead { advice, example, .. } = instead;
        let message = format!("'({shown} ...)' is not part of the language. {advice}: {example}");
        return Some((message, None));
    }
    let classes = table().classes().iter().filter(|class| !class.hidden);
    let mut parameters = classes.flat_map(constructors).flat_map(|c| &c.parameters);
    if parameters.any(|p| p.labelled && keyword(p.name) == name) {
        let message = format!(
            "'({shown} ...)' is not part of the language. Write it as an argument: {name}:..."
        );
        return Some((message, None));
    }
    let usable = |name: &&str| table().constructs(name).any(|class| !class.hidden);
    let near = nearest(name, table().names().filter(usable)).map(keyword);
    let hint =
        near.as_ref().map_or(String::new(), |near| format!(". Did you mean '({near} ...)'?"));
    Some((format!("'({shown} ...)' is not part of the language{hint}"), near))
}

/// The two words of a name such as `isLine`, if the language has them apart: `(is Line ...)`.
fn joined(name: &str) -> Option<(&str, &str)> {
    let capitals = name.char_indices().filter(|(_, c)| c.is_ascii_uppercase());
    capitals.map(|(at, _)| name.split_at(at)).find(|(first, rest)| {
        let classes = table().constructs(&capital(first)).filter(|class| !class.hidden);
        let mut parameters =
            classes.flat_map(|class| &class.constructors).flat_map(|c| &c.parameters);
        let words = table().words(rest);
        parameters.any(|parameter| words.iter().any(|word| word.class == parameter.class))
    })
}

/// What is wrong with a bare word that stands for nothing, and what was probably meant.
fn unknown_word(word: &str) -> (String, Option<String>) {
    if word.starts_with(['#', ';']) {
        return ("A comment starts with '//', not with this".to_owned(), Some("//".to_owned()));
    }
    if let Some(Instead { advice, example, .. }) = instead(word) {
        let message = format!("'{word}' is not a word of the language. {advice}: {example}");
        return (message, None);
    }
    let is_name = word.starts_with(|c: char| c.is_ascii_lowercase());
    if is_name && table().constructs(&capital(word)).next().is_some() {
        let meant = format!("({} ...)", keyword(word));
        return (format!("'{word}' needs brackets around it: {meant}"), Some(meant));
    }
    let near = nearest(word, table().all_words().map(|(name, _)| name));
    let hint = near.map_or(String::new(), |near| format!(". Did you mean '{near}'?"));
    let message = format!("'{}' is not a word of the language{hint}", shorten(word));
    (message, near.map(str::to_owned))
}
