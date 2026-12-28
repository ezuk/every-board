//! Numbers with a fraction, which only payoffs and notes use.

use super::{Bool, Build, Builder, Context, Int, Result};
use crate::language::{Arg, Call};
use crate::maths;

/// A rule that gives a number with a fraction.
#[derive(Clone, Debug)]
pub enum Float {
    /// Always this one.
    Const(f32),
    /// A whole number.
    Int(Int),
    /// 1 if a condition holds, and 0 otherwise.
    Bool(Bool),
    /// A function of one number, which works with twice the precision.
    Of(fn(f64) -> f64, Box<Self>),
    /// Several numbers combined one by one, in this order.
    Fold(fn(f32, f32) -> f32, Vec<Self>),
}

impl Float {
    /// Works out the number.
    pub fn eval(&self, ctx: &mut Context<'_>) -> f32 {
        match self {
            Self::Const(value) => *value,
            Self::Int(value) => value.eval(ctx) as f32,
            Self::Bool(test) => f32::from(u8::from(test.eval(ctx))),
            Self::Of(function, value) => function(value.eval(ctx).into()) as f32,
            Self::Fold(combine, items) => {
                items.iter().map(|item| item.eval(ctx)).reduce(combine).unwrap_or(0.0)
            }
        }
    }
}

impl Build for Float {
    fn build(arg: &Arg, b: &Builder<'_>) -> Result<Self> {
        match arg {
            Arg::Float(value) => Ok(Self::Const(*value)),
            Arg::Call(call) => build(call, b),
            arg => Err(b.unexpected(arg, "a number")),
        }
    }
}

fn build(call: &Call, b: &Builder<'_>) -> Result<Float> {
    let args = b.args(call);
    if call.path() == "functions.floats.ToFloat" {
        return Ok(match args.get("boolFn")? {
            Some(test) => Float::Bool(test),
            None => Float::Int(args.get("intFn")?),
        });
    }
    let of = |function, name| -> Result<Float> { Ok(Float::Of(function, args.get(name)?)) };
    let pair =
        |first, second| -> Result<Vec<Float>> { Ok(vec![args.get(first)?, args.get(second)?]) };
    let several = || if args.has("a") { pair("a", "b") } else { args.get("list") };
    match call.name() {
        "Abs" => of(f64::abs, "value"),
        "Sin" => of(maths::sin, "a"),
        "Cos" => of(maths::cos, "a"),
        "Tan" => of(maths::tan, "a"),
        "Exp" => of(maths::exp, "a"),
        "Log" => of(maths::ln, "a"),
        "Log10" => of(maths::log10, "a"),
        "Sqrt" => of(f64::sqrt, "a"),
        "Pow" => Ok(Float::Fold(power, pair("a", "b")?)),
        "Add" => Ok(Float::Fold(|a, b| a + b, several()?)),
        "Mul" => Ok(Float::Fold(|a, b| a * b, several()?)),
        "Max" => Ok(Float::Fold(larger, several()?)),
        "Min" => Ok(Float::Fold(|a, b| -larger(-a, -b), several()?)),
        "Sub" => Ok(Float::Fold(|a, b| a - b, pair("valueA", "valueB")?)),
        // Java works out the second number first.
        "Div" => Ok(Float::Fold(|b, a| a / b, pair("b", "a")?)),
        _ => Err(b.unsupported(call)),
    }
}

fn power(a: f32, b: f32) -> f32 {
    maths::pow(a.into(), b.into()) as f32
}

/// The larger number, or the one that is not a number.
fn larger(a: f32, b: f32) -> f32 {
    if a > b || a.is_nan() { a } else { b }
}
