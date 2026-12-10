//! The runtime of TyPy: the code linked into every compiled program. It lays out the
//! program's values (ADR-0036), allocates and frees their memory (ADR-0037), writes the
//! program's output, and carries the exception being raised (ADR-0041).
//!
//! The crate depends on nothing but `core` and the C library, and builds, with the
//! feature `archive`, into the static archive a program links (ADR-0042). Its interface
//! is the C functions named `typy_` that generated code calls; it exports no Rust names.

#![cfg_attr(not(test), no_std)]

mod alloc;
mod entry;
mod exception;
mod float;
mod int;
mod io;
mod libc;
mod object;
mod state;
mod str;
mod unicode;

#[cfg(test)]
mod tests;

/// Ends the program when the runtime itself fails, which is a defect of TyPy's: the
/// archive has no standard library to provide a panic handler.
#[cfg(all(feature = "archive", not(test)))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    #[allow(
        unsafe_code,
        reason = "the C library writes the message and ends the process"
    )]
    // SAFETY: the buffer is the message, and its length is the message's.
    unsafe {
        let message = b"typy: internal error in the runtime; please report it\n";
        libc::write(2, message.as_ptr().cast(), message.len());
        libc::exit(101)
    }
}
