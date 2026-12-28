//! Chance, always supplied by the caller.

use std::cell::RefCell;
use std::rc::Rc;

/// A source of random numbers.
///
/// The engine never makes its own. An app passes one seeded from secure randomness, search passes a
/// separate one for each line of play it explores, and the replay tests pass one that repeats a
/// recorded game's dice.
pub trait Chance {
    /// A whole number from 0 up to but not including `bound`. `bound` is at least 1.
    fn below(&mut self, bound: u32) -> u32;

    /// A number from 0 up to but not including 1.
    fn unit(&mut self) -> f64;

    /// A copy that goes on in the same way, for looking ahead without using up any numbers.
    fn fork(&self) -> Box<dyn Chance>;
}

impl<C: Chance + ?Sized> Chance for &mut C {
    fn below(&mut self, bound: u32) -> u32 {
        (**self).below(bound)
    }

    fn unit(&mut self) -> f64 {
        (**self).unit()
    }

    fn fork(&self) -> Box<dyn Chance> {
        (**self).fork()
    }
}

/// The chance of a look ahead. It copies the real one when a number is first asked for.
pub(crate) struct Later<'a> {
    real: &'a dyn Chance,
    copy: Option<Box<dyn Chance>>,
}

impl<'a> Later<'a> {
    pub(crate) fn new(real: &'a dyn Chance) -> Self {
        Self { real, copy: None }
    }

    fn copy(&mut self) -> &mut dyn Chance {
        &mut **self.copy.get_or_insert_with(|| self.real.fork())
    }
}

impl Chance for Later<'_> {
    fn below(&mut self, bound: u32) -> u32 {
        self.copy().below(bound)
    }

    fn unit(&mut self) -> f64 {
        self.copy().unit()
    }

    fn fork(&self) -> Box<dyn Chance> {
        self.copy.as_ref().map_or_else(|| self.real.fork(), |copy| copy.fork())
    }
}

impl<C: Chance + ?Sized> Chance for Box<C> {
    fn below(&mut self, bound: u32) -> u32 {
        (**self).below(bound)
    }

    fn unit(&mut self) -> f64 {
        (**self).unit()
    }

    fn fork(&self) -> Box<dyn Chance> {
        (**self).fork()
    }
}

/// Random numbers that a game and all copies of it take turns to draw.
pub(crate) struct Shared(Rc<RefCell<Box<dyn Chance>>>);

impl Shared {
    pub(crate) fn new(chance: Box<dyn Chance>) -> Self {
        Self(Rc::new(RefCell::new(chance)))
    }
}

impl Chance for Shared {
    fn below(&mut self, bound: u32) -> u32 {
        self.0.borrow_mut().below(bound)
    }

    fn unit(&mut self) -> f64 {
        self.0.borrow_mut().unit()
    }

    fn fork(&self) -> Box<dyn Chance> {
        Box::new(Self(self.0.clone()))
    }
}
