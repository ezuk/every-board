//! The numbers, truth values and outlines that describe a board. They need no game position.

use super::geometry::Point;
use super::polygon::Polygon;
use super::work::{Work, invalid, too_large, unsupported};
use crate::error::Error;
use crate::language::{Arg, Call};
use crate::maths;

/// Largest size or count a board may be given.
const MAX_DIMENSION: i32 = 10_000;

/// The argument called `name` that was written for a parameter of type `class`.
///
/// Some constructs take the same name twice, as coordinates or as numbers.
pub(crate) fn typed<'a>(call: &'a Call, name: &str, class: &str) -> Option<&'a Arg> {
    Some(call.arg_of_type(name, class)).filter(|arg| arg.is_given())
}

/// The argument called `name`, if it was written.
pub(crate) fn given<'a>(call: &'a Call, name: &str) -> Option<&'a Arg> {
    Some(call.arg(name)).filter(|arg| arg.is_given())
}

/// The argument called `name`, which the construct cannot do without.
pub(crate) fn needed<'a>(call: &'a Call, name: &str) -> Result<&'a Arg, Error> {
    given(call, name).ok_or_else(|| invalid(format!("{} needs a value for {name}", call.name())))
}

pub(crate) fn list(arg: &Arg) -> Result<&[Arg], Error> {
    match arg {
        Arg::List(items) => Ok(items),
        _ => Err(invalid("Expected a list in braces")),
    }
}

/// The name of a word such as `Diamond`.
pub(crate) fn word<'a>(call: &'a Call, name: &str) -> Option<&'a str> {
    match call.arg(name) {
        Arg::Word(word) => Some(word.name),
        _ => None,
    }
}

/// A whole number used while building a board.
pub(crate) fn int(arg: &Arg, work: Work) -> Result<i32, Error> {
    work.charge(1)?;
    let call = match arg {
        Arg::Int(value) => return Ok(*value),
        Arg::Call(call) => call,
        _ => return Err(invalid("Expected a whole number")),
    };
    let inner = work.deeper()?;
    let value = |name| int(needed(call, name)?, inner);
    let Some(name) = call.class.name.strip_prefix("game.functions.dim.math.") else {
        return Err(unsupported(call.class.name));
    };
    let fold = |join: fn(i32, i32) -> i32, start: i32| match given(call, "list") {
        Some(items) => list(items)?
            .iter()
            .try_fold(start, |all, item| Ok::<_, Error>(join(all, int(item, inner)?))),
        None => Ok(join(value("a")?, value("b")?)),
    };
    match name {
        "Add" => fold(i32::wrapping_add, 0),
        "Mul" => fold(i32::wrapping_mul, 1),
        "Sub" => Ok(value("valueA")?.wrapping_sub(value("valueB")?)),
        "Div" => {
            let (a, b) = (value("a")?, value("b")?);
            if b == 0 {
                return Err(invalid("Division by zero"));
            }
            Ok(a.wrapping_div(b))
        }
        "Pow" => Ok(maths::pow(f64::from(value("a")?), f64::from(value("b")?)) as i32),
        "Min" => Ok(value("valueA")?.min(value("valueB")?)),
        _ => Err(unsupported(call.class.name)),
    }
}

/// A size or count, kept small enough to build.
pub(crate) fn dimension(arg: &Arg, work: Work) -> Result<i32, Error> {
    let value = int(arg, work)?;
    if value.unsigned_abs() > MAX_DIMENSION.unsigned_abs() {
        return Err(too_large(format!("A board cannot have a size of {value}")));
    }
    Ok(value)
}

/// The argument called `name` as a size.
pub(crate) fn size(call: &Call, name: &str, work: Work) -> Result<i32, Error> {
    dimension(needed(call, name)?, work)
}

/// The argument called `name` as a size, if written.
pub(crate) fn optional_size(call: &Call, name: &str, work: Work) -> Result<Option<i32>, Error> {
    given(call, name).map(|arg| dimension(arg, work)).transpose()
}

pub(crate) fn sizes(arg: &Arg, work: Work) -> Result<Vec<i32>, Error> {
    list(arg)?.iter().map(|item| dimension(item, work)).collect()
}

/// A number with a fraction, in Java's single precision.
pub(crate) fn float(arg: &Arg, work: Work) -> Result<f32, Error> {
    work.charge(1)?;
    let call = match arg {
        Arg::Float(value) => return Ok(*value),
        Arg::Int(value) => return Ok(*value as f32),
        Arg::Call(call) => call,
        _ => return Err(invalid("Expected a number")),
    };
    let inner = work.deeper()?;
    let value = |name| float(needed(call, name)?, inner);
    let Some(name) = call.class.name.strip_prefix("game.functions.floats.math.") else {
        return Err(unsupported(call.class.name));
    };
    let fold = |join: fn(f32, f32) -> f32, start: f32| match given(call, "list") {
        Some(items) => list(items)?
            .iter()
            .try_fold(start, |all, item| Ok::<_, Error>(join(all, float(item, inner)?))),
        None => Ok(join(value("a")?, value("b")?)),
    };
    match name {
        "Add" => fold(|a, b| a + b, 0.0),
        "Mul" => fold(|a, b| a * b, 1.0),
        "Sub" => Ok(value("valueA")? - value("valueB")?),
        "Div" => {
            let (a, b) = (value("a")?, value("b")?);
            if b == 0.0 {
                return Err(invalid("Division by zero"));
            }
            Ok(a / b)
        }
        _ => Err(unsupported(call.class.name)),
    }
}

/// The argument called `name` as `true` or `false`, or `default` when left out.
pub(crate) fn flag(call: &Call, name: &str, default: bool) -> Result<bool, Error> {
    match call.arg(name) {
        Arg::Missing => Ok(default),
        Arg::Bool(value) => Ok(*value),
        Arg::Call(inner) => Err(unsupported(inner.class.name)),
        _ => Err(invalid("Expected true or false")),
    }
}

/// Points written as `{{x y} {x y z} ...}`, with missing heights as zero.
pub(crate) fn points(arg: &Arg, work: Work) -> Result<Vec<Point>, Error> {
    list(arg)?.iter().map(|item| point(item, work)).collect()
}

pub(crate) fn point(arg: &Arg, work: Work) -> Result<Point, Error> {
    let values = list(arg)?;
    let [x, y, ..] = values else { return Err(invalid("A point needs two numbers")) };
    let z = values.get(2).map(|z| float(z, work)).transpose()?;
    Ok(Point::new(
        f64::from(float(x, work)?),
        f64::from(float(y, work)?),
        f64::from(z.unwrap_or(0.0)),
    ))
}

/// A `(poly ...)`.
pub(crate) fn polygon(arg: &Arg, work: Work) -> Result<Polygon, Error> {
    let Arg::Call(call) = arg else { return Err(invalid("Expected a polygon")) };
    let turns = given(call, "rotns").map(|arg| int(arg, work)).transpose()?.unwrap_or(0);
    let mut corners = vec![];
    if let Some(pairs) = typed(call, "pts", "Float") {
        for pair in list(pairs)? {
            let values = list(pair)?;
            let [x, y, ..] = values else {
                // Java gives up on the whole outline at a short point.
                corners.clear();
                break;
            };
            let (x, y) = (float(x, work)?, float(y, work)?);
            corners.push(Point::flat(f64::from(x), f64::from(y)));
        }
    } else {
        for pair in list(needed(call, "pts")?)? {
            let values = list(pair)?;
            let [x, y, ..] = values else {
                corners.clear();
                break;
            };
            let (x, y) = (int(x, work)? as f32, int(y, work)? as f32);
            corners.push(Point::flat(f64::from(x), f64::from(y)));
        }
    }
    work.charge(corners.len())?;
    Polygon::turned(corners, turns, work)
}
