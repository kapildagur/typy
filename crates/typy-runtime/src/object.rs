//! The header of a heap object: a reference count of 32 bits and the object's kind, 8
//! bytes in all (NFR-19). An object compiled into the program is immortal: its count
//! never changes, so it is never freed.

#[cfg(test)]
mod tests;

/// The count of an immortal object.
pub(crate) const IMMORTAL: u32 = u32::MAX;

/// The header every heap object starts with.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Header {
    pub(crate) count: u32,
    #[cfg_attr(
        not(test),
        allow(
            dead_code,
            reason = "the kind is part of the layout the code generator emits for each \
                      object it compiles in; values of type object read it (TYP-25)"
        )
    )]
    pub(crate) kind: u32,
}

impl Header {
    /// Returns the header of a new object of `kind`, which its maker owns.
    pub(crate) const fn new(kind: u32) -> Self {
        Self { count: 1, kind }
    }

    /// Adds a reference. A count that reaches the immortal one stays there, so an object
    /// with more than four billion references is never freed rather than freed early.
    pub(crate) fn retain(&mut self) {
        if self.count != IMMORTAL {
            self.count += 1;
        }
    }

    /// Ends a reference, and returns whether it was the last, so the object is freed.
    pub(crate) fn release(&mut self) -> bool {
        if self.count == IMMORTAL {
            return false;
        }
        self.count -= 1;
        self.count == 0
    }
}
