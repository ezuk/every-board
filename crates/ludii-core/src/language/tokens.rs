//! Expanded text split into nested brackets and words, the way Java's `Token` splits it.

use crate::budget::Budget;
use crate::error::ErrorKind;
use crate::text::Span;

use super::Problem;

/// The deepest nesting that is read, which bounds every recursion over the tree.
const MAX_DEPTH: u32 = 200;

/// The largest text that is read, in bytes.
const MAX_BYTES: usize = 64 << 20;

/// The most brackets and words that are read, eight times what the largest game has.
const MAX_NODES: usize = 1 << 20;

/// How much text is read for one unit of work, in bytes.
const BYTES_PER_UNIT: usize = 8;

/// One bracket, list or word.
pub(super) struct Node<'a> {
    /// The `name` of a `name:` in front of it.
    pub label: Option<&'a str>,
    pub kind: Kind<'a>,
    /// Its place, without the label.
    pub span: Span,
    /// Where its children are in [`Tree::links`].
    children: (u32, u32),
}

pub(super) enum Kind<'a> {
    /// `(name ...)`, or `("name" ...)` for a definition that does not exist.
    Call(&'a str),
    /// `{...}`
    List,
    /// A bare word or number.
    Word(&'a str),
    /// Text in quotes, without them.
    Quoted(String),
}

/// All the nodes of one text. Children come before their parents.
pub(super) struct Tree<'a> {
    pub nodes: Vec<Node<'a>>,
    links: Vec<u32>,
}

impl<'a> Tree<'a> {
    pub(super) fn children(&self, node: u32) -> &[u32] {
        let (start, end) = self.nodes[node as usize].children;
        &self.links[start as usize..end as usize]
    }

    pub(super) fn node(&self, node: u32) -> &Node<'a> {
        &self.nodes[node as usize]
    }
}

/// Splits `text`. The root is `None` when the text holds nothing that Java can name.
pub(super) fn read<'a>(text: &'a str, budget: &Budget) -> Result<(Tree<'a>, Option<u32>), Problem> {
    if text.len() > MAX_BYTES {
        return Err(too_large());
    }
    // Reading takes time in proportion to the text, so all of it is paid for here.
    let _ = budget.spend(1 + (text.len() / BYTES_PER_UNIT) as u32);
    if let Some(stopped) = Problem::stopped(budget) {
        return Err(stopped);
    }
    let tree = Tree { nodes: vec![], links: vec![] };
    let mut reader = Reader { text, pairs: pairs(text), tree, pending: vec![] };
    let root = reader.read(0, text.len())?;
    Ok((reader.tree, root))
}

fn too_large() -> Problem {
    Problem::new(ErrorKind::TooLarge, "The game text is too large", Span::default())
}

/// Every opening bracket with the bracket that closes it, ordered by place.
///
/// Java counts only brackets of one kind, and only those with an even number of quotes between them.
fn pairs(text: &str) -> Vec<(u32, u32)> {
    let mut pairs: Vec<(u32, u32)> = vec![];
    let mut open: [Vec<usize>; 4] = Default::default();
    let mut quoted = 0;
    for (at, byte) in (0u32..).zip(text.bytes()) {
        let kind = match byte {
            b'"' => {
                quoted ^= 1;
                continue;
            }
            b'(' | b')' => quoted,
            b'{' | b'}' => 2 + quoted,
            _ => continue,
        };
        if byte == b'(' || byte == b'{' {
            open[kind].push(pairs.len());
            pairs.push((at, u32::MAX));
        } else if let Some(pair) = open[kind].pop() {
            pairs[pair].1 = at;
        }
    }
    pairs
}

fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'
}

fn is_token_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"_\"-.+*/%=!^~<>&|#".contains(&byte)
}

/// A bracket whose inside is still being read.
struct Open<'a> {
    label: Option<&'a str>,
    kind: Kind<'a>,
    span: Span,
    /// What is left to read of its inside.
    rest: (usize, usize),
    /// Where its children start in [`Reader::pending`].
    outer: usize,
}

/// What the start of a token turns out to be.
enum Step<'a> {
    /// A whole token. `None` stands for those that Java silently drops, such as `()`.
    Read(Option<u32>),
    Opened(Open<'a>),
}

struct Reader<'a> {
    text: &'a str,
    pairs: Vec<(u32, u32)>,
    tree: Tree<'a>,
    /// The children read so far of the brackets that are still open.
    pending: Vec<u32>,
}

impl<'a> Reader<'a> {
    /// Narrows a range as Java's `String.trim` does.
    fn trim(&self, mut start: usize, mut end: usize) -> (usize, usize) {
        let bytes = self.text.as_bytes();
        while start < end && bytes[start] <= b' ' {
            start += 1;
        }
        while end > start && bytes[end - 1] <= b' ' {
            end -= 1;
        }
        (start, end)
    }

    /// The place of the colon when the range starts with `name:`. The name may be empty.
    fn colon(&self, start: usize, end: usize) -> Option<usize> {
        let bytes = &self.text.as_bytes()[start..end];
        let length = bytes.iter().position(|&b| !is_name_byte(b))?;
        (bytes[length] == b':').then_some(start + length)
    }

    fn token_end(&self, start: usize, end: usize) -> usize {
        let bytes = &self.text.as_bytes()[start..end];
        start + bytes.iter().position(|&b| !is_token_byte(b)).unwrap_or(bytes.len())
    }

    fn closing(&self, open: usize, end: usize) -> Result<usize, Problem> {
        let found = self.pairs.binary_search_by_key(&(open as u32), |pair| pair.0);
        let close = found.ok().map(|index| self.pairs[index].1 as usize);
        close.filter(|&close| close < end).ok_or_else(|| {
            // A lone quote hides every bracket after it, so it is the likelier mistake.
            let quotes = self.text.bytes().filter(|&b| b == b'"').count();
            if let Some(quote) = self.text.rfind('"').filter(|_| quotes % 2 == 1) {
                return Problem::syntax("This quote is never closed", span(quote, quote + 1));
            }
            let bracket = if self.text.as_bytes()[open] == b'(' { ')' } else { '}' };
            let message = format!("This bracket is never closed with '{bracket}'");
            Problem::syntax(message, span(open, open + 1))
        })
    }

    /// The end of the quoted text that opens at `open`, just after its closing quote.
    fn quote_end(&self, open: usize, end: usize) -> Option<usize> {
        let bytes = self.text.as_bytes();
        (open + 1..end).find(|&at| bytes[at] == b'"' && bytes[at - 1] != b'\\').map(|at| at + 1)
    }

    fn unexpected(&self, at: usize) -> Problem {
        let found = self.text[at..].chars().next();
        match found {
            Some(c) => {
                let message = format!("Unexpected '{}' here", c.escape_debug());
                Problem::syntax(message, span(at, at + c.len_utf8()))
            }
            None => Problem::syntax("Something is missing here", span(at, at)),
        }
    }

    /// Reads the token in a range and all that it holds. The open brackets are kept in a list and
    /// not on the call stack, of which a browser may give its Worker little.
    fn read(&mut self, start: usize, end: usize) -> Result<Option<u32>, Problem> {
        let mut open: Vec<Open<'a>> = vec![];
        let mut step = self.token(start, end, 0)?;
        loop {
            match step {
                Step::Opened(bracket) => open.push(bracket),
                Step::Read(node) if open.is_empty() => return Ok(node),
                Step::Read(node) => self.pending.extend(node),
            }
            let depth = open.len();
            let Some(mut bracket) = open.pop() else {
                return Ok(None);
            };
            step = match self.argument(&mut bracket.rest)? {
                Some((start, end)) => {
                    open.push(bracket);
                    self.token(start, end, depth)?
                }
                None => Step::Read(self.add(bracket)?),
            };
        }
    }

    /// Reads a word or a quoted text, or opens a bracket.
    fn token(&mut self, start: usize, end: usize, depth: usize) -> Result<Step<'a>, Problem> {
        let (mut start, end) = self.trim(start, end);
        if start == end {
            return Ok(Step::Read(None));
        }
        let mut label = None;
        if let Some(colon) = self.colon(start, end) {
            label = Some(&self.text[start..colon]);
            start = self.trim(colon + 1, end).0;
            if start == end {
                return Err(self.unexpected(colon));
            }
        }
        if depth > MAX_DEPTH as usize {
            let message = "Brackets are nested too deeply";
            return Err(Problem::new(ErrorKind::TooLarge, message, span(start, start + 1)));
        }
        // What is left to read inside a bracket. Nothing, unless it is one.
        let mut rest = (start, start);
        let (kind, last) = match self.text.as_bytes()[start] {
            b'"' => {
                let after = self.quote_end(start, end);
                let content = &self.text[start + 1..after.map_or(end, |after| after - 1)];
                (Kind::Quoted(content.replace("\\\"", "'")), after.unwrap_or(end))
            }
            b'(' => {
                let close = self.closing(start, end)?;
                if close == start + 1 {
                    return Ok(Step::Read(None));
                }
                // A definition that nobody gave keeps its name with the quotes.
                let quoted = self.text.as_bytes()[start + 1] == b'"';
                let after = quoted.then(|| self.quote_end(start + 1, close)).flatten();
                let after = after.unwrap_or_else(|| self.token_end(start + 1, close));
                let name = &self.text[start + 1..after];
                if name.is_empty() {
                    return Err(Problem::syntax(
                        "Expected a name after '('",
                        span(start, close + 1),
                    ));
                }
                // Java drops the character that ends the name, whatever it is.
                let skipped = self.text[after..close].chars().next().map_or(0, char::len_utf8);
                if name != "ai" {
                    rest = (after + skipped, close);
                }
                (Kind::Call(name), close + 1)
            }
            b'{' => {
                let close = self.closing(start, end)?;
                rest = (start + 1, close);
                (Kind::List, close + 1)
            }
            _ => {
                let after = self.token_end(start, end);
                if after == start {
                    return Err(self.unexpected(start));
                }
                (Kind::Word(&self.text[start..after]), after)
            }
        };
        let outer = self.pending.len();
        Ok(Step::Opened(Open { label, kind, span: span(start, last), rest, outer }))
    }

    /// Adds the node of a bracket, or of a single token, whose children are all read.
    fn add(&mut self, bracket: Open<'a>) -> Result<Option<u32>, Problem> {
        let Open { label, kind, span, outer, .. } = bracket;
        let first = self.tree.links.len() as u32;
        self.tree.links.extend(self.pending.drain(outer..));
        let children = (first, self.tree.links.len() as u32);
        if self.tree.nodes.len() == MAX_NODES {
            return Err(too_large());
        }
        let id = self.tree.nodes.len() as u32;
        self.tree.nodes.push(Node { label, kind, span, children });
        Ok(Some(id))
    }

    /// Takes the next argument off the inside of a bracket, as Java's `Token.handleArgs` splits it.
    fn argument(&self, rest: &mut (usize, usize)) -> Result<Option<(usize, usize)>, Problem> {
        let (mut start, mut end) = *rest;
        loop {
            (start, end) = self.trim(start, end);
            if start == end {
                return Ok(None);
            }
            let value = self.colon(start, end).map_or(start, |colon| colon + 1);
            if value == end {
                return Ok(None);
            }
            let after = match self.text.as_bytes()[value] {
                b'"' => self.quote_end(value, end).ok_or_else(|| {
                    Problem::syntax("This quote is never closed", span(value, value + 1))
                })?,
                b'(' | b'{' => self.closing(value, end)? + 1,
                // Java loses a label that is followed by a space.
                b' ' => {
                    start = value;
                    continue;
                }
                _ => {
                    let after = self.token_end(value, end);
                    if after == value {
                        return Err(self.unexpected(value));
                    }
                    after
                }
            };
            *rest = (after, end);
            return Ok(Some((start, after)));
        }
    }
}

fn span(start: usize, end: usize) -> Span {
    // The text is at most `MAX_BYTES` long, so places fit.
    Span::new(start as u32, end as u32)
}
