//! Ranges of whole numbers.

use super::{Build, Builder, Context, Int, Result};
use crate::language::Arg;
use crate::site::OFF;

/// What rules use for "no upper limit".
pub(super) const INFINITY: i32 = 1_000_000_000;

/// Two limits, both included.
#[derive(Clone, Debug)]
pub struct Range {
    /// The lowest number.
    pub min: Int,
    /// The highest number, or the lowest if left out.
    pub max: Option<Int>,
}

impl Range {
    /// Whether the limits are the same in every position.
    pub(crate) fn is_fixed(&self) -> bool {
        self.min.is_fixed() && self.max.as_ref().is_none_or(Int::is_fixed)
    }

    /// Works out the limits. An exact number is only worked out once.
    pub fn eval(&self, ctx: &mut Context<'_>) -> (i32, i32) {
        let min = self.min.eval(ctx);
        (min, self.max.as_ref().map_or(min, |max| max.eval(ctx)))
    }
}

impl Build for Range {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        let Arg::Call(call) = arg else { return Err(b.unexpected(arg, "a range")) };
        let args = b.args(call);
        let limit = |name| args.get::<Int>(name).map(|limit| limit.kept(call, b));
        Ok(match call.path() {
            "functions.range.Range" => Self { min: args.get("min")?, max: args.get("max")? },
            "functions.range.math.Exact" => Self { min: limit("value")?, max: None },
            // Java leaves the lower limit at -1.
            "functions.range.math.Max" => Self { min: Int::Const(OFF), max: Some(limit("max")?) },
            "functions.range.math.Min" => {
                Self { min: limit("min")?, max: Some(Int::Const(INFINITY)) }
            }
            _ => return Err(b.unsupported(call)),
        })
    }
}
