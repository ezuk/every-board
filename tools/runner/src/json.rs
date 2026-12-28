//! Reads and writes the JSON of the trace files.

use std::fmt;

/// One JSON value. Objects keep the order of their keys.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Json {
    #[default]
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

/// How many values can be inside each other.
const DEEPEST: usize = 64;

impl Json {
    /// Reads one value, which has to be all there is in the text.
    pub(crate) fn read(text: &str) -> Result<Self, String> {
        let mut reader = Reader { text, at: 0 };
        let value = reader.value(0)?;
        reader.skip_spaces();
        match reader.at == text.len() {
            true => Ok(value),
            false => Err(reader.expected("the end of the line")),
        }
    }

    /// The value of a key of an object.
    pub(crate) fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Self::Object(entries) => entries.iter().find(|(name, _)| name == key).map(|e| &e.1),
            _ => None,
        }
    }

    pub(crate) fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    pub(crate) fn number(&self) -> Option<i64> {
        match self {
            Self::Number(number) => Some(*number as i64),
            _ => None,
        }
    }

    pub(crate) fn list(&self) -> &[Json] {
        match self {
            Self::List(items) => items,
            _ => &[],
        }
    }

    /// An object from keys and values.
    pub(crate) fn object<const N: usize>(entries: [(&str, Json); N]) -> Self {
        Self::Object(entries.map(|(key, value)| (key.to_owned(), value)).into())
    }
}

impl From<bool> for Json {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<i32> for Json {
    fn from(value: i32) -> Self {
        Self::Number(value.into())
    }
}

impl From<usize> for Json {
    fn from(value: usize) -> Self {
        Self::Number(value as f64)
    }
}

/// Java writes infinite numbers and those that are no number as text.
impl From<f64> for Json {
    fn from(value: f64) -> Self {
        if value.is_finite() {
            Self::Number(value)
        } else {
            Self::Text(format!("{value}").replace("inf", "Infinity"))
        }
    }
}

impl<T: Into<Json>> FromIterator<T> for Json {
    fn from_iter<I: IntoIterator<Item = T>>(items: I) -> Self {
        Self::List(items.into_iter().map(Into::into).collect())
    }
}

impl fmt::Display for Json {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => f.write_str("null"),
            Self::Bool(value) => write!(f, "{value}"),
            Self::Number(value) => write!(f, "{value}"),
            Self::Text(text) => write!(f, "{text:?}"),
            Self::List(items) => {
                f.write_str("[")?;
                for (at, item) in items.iter().enumerate() {
                    write!(f, "{}{item}", if at > 0 { "," } else { "" })?;
                }
                f.write_str("]")
            }
            Self::Object(entries) => {
                f.write_str("{")?;
                for (at, (key, value)) in entries.iter().enumerate() {
                    write!(f, "{}{key:?}:{value}", if at > 0 { "," } else { "" })?;
                }
                f.write_str("}")
            }
        }
    }
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn skip_spaces(&mut self) {
        self.at = self.text.len() - self.rest().trim_start().len();
    }

    /// Takes a text if it comes next, after any spaces.
    fn take(&mut self, expected: &str) -> bool {
        self.skip_spaces();
        let found = self.rest().starts_with(expected);
        if found {
            self.at += expected.len();
        }
        found
    }

    fn expected(&self, what: &str) -> String {
        let near: String = self.rest().chars().take(40).collect();
        format!("expected {what} at byte {} of the line: {near}", self.at)
    }

    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > DEEPEST {
            return Err(self.expected("less nesting"));
        }
        if self.take("{") {
            let mut entries = vec![];
            while !self.take("}") {
                if !entries.is_empty() && !self.take(",") {
                    return Err(self.expected("a comma"));
                }
                if !self.take("\"") {
                    return Err(self.expected("a key"));
                }
                let key = self.string()?;
                if !self.take(":") {
                    return Err(self.expected("a colon"));
                }
                entries.push((key, self.value(depth + 1)?));
            }
            Ok(Json::Object(entries))
        } else if self.take("[") {
            let mut items = vec![];
            while !self.take("]") {
                if !items.is_empty() && !self.take(",") {
                    return Err(self.expected("a comma"));
                }
                items.push(self.value(depth + 1)?);
            }
            Ok(Json::List(items))
        } else if self.take("\"") {
            self.string().map(Json::Text)
        } else if self.take("true") {
            Ok(Json::Bool(true))
        } else if self.take("false") {
            Ok(Json::Bool(false))
        } else if self.take("null") {
            Ok(Json::Null)
        } else {
            let part = |c: char| c.is_ascii_digit() || "+-.eE".contains(c);
            let length = self.rest().find(|c| !part(c)).unwrap_or(self.rest().len());
            let number = self.rest()[..length].parse().map_err(|_| self.expected("a value"))?;
            self.at += length;
            Ok(Json::Number(number))
        }
    }

    /// The rest of a string, after its opening quote.
    fn string(&mut self) -> Result<String, String> {
        let mut found = String::new();
        loop {
            let end = self.rest().find(['"', '\\']).ok_or_else(|| self.expected("a quote"))?;
            found.push_str(&self.rest()[..end]);
            let quote = self.rest()[end..].starts_with('"');
            self.at += end + 1;
            if quote {
                return Ok(found);
            }
            let next = self.rest().chars().next().ok_or_else(|| self.expected("a character"))?;
            self.at += next.len_utf8();
            found.push(match next {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                'u' => {
                    let code = self.rest().get(..4).and_then(|c| u32::from_str_radix(c, 16).ok());
                    self.at += 4;
                    code.and_then(char::from_u32)
                        .ok_or_else(|| self.expected("a character code"))?
                }
                other => other,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_writes() {
        let text = r#"{"a":[1,-2.5,true,false,null],"b\"":"x\\y","c":{}}"#;
        let value = Json::read(text).map(|value| value.to_string());
        assert_eq!(value.as_deref(), Ok(text));
        let spaced = Json::read(" [ 1.0 , \"\\u0041\\n\" ] ");
        assert_eq!(spaced, Ok(Json::List(vec![1.into(), Json::Text("A\n".into())])));
    }

    #[test]
    fn refuses_broken_text() {
        for text in ["", "{", "[1 2]", "{\"a\" 1}", "\"open", "tru", "1 2"] {
            assert!(Json::read(text).is_err(), "{text}");
        }
    }
}
