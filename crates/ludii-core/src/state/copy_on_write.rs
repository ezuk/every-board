//! Parts of a game that copies share until one of them is changed.

use std::ops::{Deref, DerefMut};
use std::sync::Arc;

/// Something that is copied only when it is written to while a copy of it is still around.
#[derive(Clone, Debug, PartialEq)]
pub struct CopyOnWrite<T>(Arc<T>);

impl<T> From<T> for CopyOnWrite<T> {
    fn from(item: T) -> Self {
        Self(Arc::new(item))
    }
}

impl<T> Deref for CopyOnWrite<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: Clone> DerefMut for CopyOnWrite<T> {
    fn deref_mut(&mut self) -> &mut T {
        Arc::make_mut(&mut self.0)
    }
}
