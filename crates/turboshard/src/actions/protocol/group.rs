//! A log group, open until it drops.

use std::io::Write;
use std::ops::{Deref, DerefMut};

use super::Protocol;
use super::command::Shown;
use super::error::ProtocolError;

/// A log group, closed when it drops; the protocol is usable through it.
#[derive(Debug)]
pub struct Group<'a, L: Write, F: Write> {
    /// The protocol the group was opened on.
    pub(super) protocol: &'a mut Protocol<L, F>,
}

/// A group just opened, or why it couldn't be.
pub type Opened<'a, L, F> = Result<Group<'a, L, F>, ProtocolError>;

impl<L: Write, F: Write> Deref for Group<'_, L, F> {
    type Target = Protocol<L, F>;

    fn deref(&self) -> &Self::Target {
        self.protocol
    }
}

impl<L: Write, F: Write> DerefMut for Group<'_, L, F> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.protocol
    }
}

impl<L: Write, F: Write> Drop for Group<'_, L, F> {
    fn drop(&mut self) {
        self.protocol.show(&Shown::EndGroup).ok();
    }
}

#[cfg(test)]
mod tests;
