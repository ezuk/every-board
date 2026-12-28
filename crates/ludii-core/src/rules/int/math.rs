//! Calculations with whole numbers. They wrap around like Java's.

use super::Int;
use crate::language::Call;
use crate::maths;
use crate::rules::{Args, Bool, Builder, Context, Numbers, Result};
use crate::site::OFF;

/// A calculation.
#[derive(Clone, Debug)]
pub enum Math {
    Sum(Vec<Int>),
    Difference(Int, Int),
    Product(Vec<Int>),
    Quotient(Int, Int),
    Remainder(Int, Int),
    Power(Int, Int),
    Absolute(Int),
    Smallest(Vec<Int>),
    Largest(Vec<Int>),
    If(Bool, Int, Int),
    /// One calculation over all numbers of a list.
    Over(Fold, Numbers),
}

/// A calculation over a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fold {
    /// Everything added up.
    Sum,
    /// Everything multiplied, or 0 for an empty list.
    Product,
    /// The smallest number.
    Smallest,
    /// The largest number.
    Largest,
}

impl Fold {
    fn of(self, numbers: Vec<i32>) -> i32 {
        let numbers = numbers.into_iter();
        match self {
            Self::Sum => numbers.fold(0, i32::wrapping_add),
            Self::Product => numbers.reduce(i32::wrapping_mul).unwrap_or(0),
            Self::Smallest => numbers.min().unwrap_or(OFF),
            Self::Largest => numbers.max().unwrap_or(OFF),
        }
    }
}

impl Math {
    pub(super) fn eval(&self, ctx: &mut Context<'_>) -> i32 {
        match self {
            Self::Sum(items) => items.iter().fold(0, |sum, item| sum.wrapping_add(item.eval(ctx))),
            Self::Product(items) => product(items, ctx),
            Self::Difference(a, b) => a.eval(ctx).wrapping_sub(b.eval(ctx)),
            // Java works out the second number first.
            Self::Quotient(a, b) => {
                let b = b.eval(ctx);
                divide(a.eval(ctx), b, i32::wrapping_div, ctx)
            }
            Self::Remainder(a, b) => {
                let (a, b) = (a.eval(ctx), b.eval(ctx));
                divide(a, b, i32::wrapping_rem, ctx)
            }
            Self::Power(a, b) => maths::pow(a.eval(ctx).into(), b.eval(ctx).into()) as i32,
            Self::Absolute(a) => a.eval(ctx).wrapping_abs(),
            Self::Smallest(items) => items.iter().map(|i| i.eval(ctx)).min().unwrap_or(OFF),
            Self::Largest(items) => items.iter().map(|i| i.eval(ctx)).max().unwrap_or(OFF),
            Self::Over(fold, numbers) => fold.of(numbers.eval(ctx)),
            Self::If(test, yes, no) => if test.eval(ctx) { yes } else { no }.eval(ctx),
        }
    }
}

impl Math {
    /// Whether all of its numbers are fixed.
    pub(super) fn is_fixed(&self) -> bool {
        match self {
            Self::Sum(items)
            | Self::Product(items)
            | Self::Smallest(items)
            | Self::Largest(items) => items.iter().all(Int::is_fixed),
            Self::Difference(a, b)
            | Self::Quotient(a, b)
            | Self::Remainder(a, b)
            | Self::Power(a, b) => a.is_fixed() && b.is_fixed(),
            Self::Absolute(a) => a.is_fixed(),
            Self::If(..) | Self::Over(..) => false,
        }
    }
}

/// Divides, or stops the game if that is impossible, where Java would crash.
fn divide(a: i32, b: i32, by: fn(i32, i32) -> i32, ctx: &Context<'_>) -> i32 {
    if b == 0 {
        ctx.budget.fail("The rules of this game divide by zero");
        return 0;
    }
    by(a, b)
}

fn product(items: &[Int], ctx: &mut Context<'_>) -> i32 {
    let numbers = items.iter().map(|item| item.eval(ctx));
    numbers.reduce(i32::wrapping_mul).unwrap_or(0)
}

/// The numbers of a calculation that takes two, or a list.
fn items(args: Args<'_>, a: &str, b: &str) -> Result<Vec<Int>> {
    if args.has(a) { Ok(vec![args.get(a)?, args.get(b)?]) } else { args.get("list") }
}

pub(super) fn build(call: &Call, b: &Builder<'_>) -> Result<Math> {
    let args = b.args(call);
    let fold = match call.name() {
        "Add" => Some(Fold::Sum),
        "Mul" => Some(Fold::Product),
        "Min" => Some(Fold::Smallest),
        "Max" => Some(Fold::Largest),
        _ => None,
    };
    if let Some(fold) = fold.filter(|_| args.has("array")) {
        return Ok(Math::Over(fold, args.get("array")?));
    }
    Ok(match call.name() {
        "Add" => Math::Sum(items(args, "a", "b")?),
        "Mul" => Math::Product(items(args, "a", "b")?),
        "Sub" => Math::Difference(args.or("valueA", Int::Const(0))?, args.get("valueB")?),
        "Div" => Math::Quotient(args.get("a")?, args.get("b")?),
        "Mod" => Math::Remainder(args.get("value")?, args.get("modulo")?),
        "Pow" => Math::Power(args.get("a")?, args.get("b")?),
        "Abs" => Math::Absolute(args.get("value")?),
        "Min" => Math::Smallest(items(args, "valueA", "valueB")?),
        "Max" => Math::Largest(items(args, "valueA", "valueB")?),
        "If" => Math::If(args.get("cond")?, args.get("valueA")?, args.get("valueB")?),
        _ => return Err(b.unsupported(call)),
    })
}
