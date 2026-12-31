//! Logging shim, selects the logging backend by feature
//!
//! - `tracing` logs via `tracing`
//! - `defmt` logs via `defmt`
//! - with neither enabled logging is compiled out
//!
//! Enabling both is a compile error.

#![allow(unused_imports, unused_macros)]

#[cfg(all(feature = "tracing", feature = "defmt"))]
compile_error!("the `tracing` and `defmt` features are mutually exclusive, enable only one");

#[cfg(feature = "defmt")]
pub(crate) use defmt::{debug, error, info, trace, warn};

#[cfg(all(feature = "tracing", not(feature = "defmt")))]
pub(crate) use tracing::{debug, error, info, trace, warn};

#[cfg(not(any(feature = "defmt", feature = "tracing")))]
pub(crate) use disabled::{debug, error, info, trace, warn};

mod disabled {
    /// Type-check the format arguments, then discard them
    macro_rules! disabled {
        ($($arg:tt)*) => {{
            let _ = ::core::format_args!($($arg)*);
        }};
    }

    pub(crate) use disabled as debug;
    pub(crate) use disabled as error;
    pub(crate) use disabled as info;
    pub(crate) use disabled as trace;
    pub(crate) use disabled as warn;
}

/// Logging for `std`-only modules, which use `tracing` when enabled and are
/// never routed to `defmt`
pub(crate) mod host {
    #[cfg(not(feature = "tracing"))]
    pub(crate) use super::disabled::{debug, error, info, trace, warn};

    #[cfg(feature = "tracing")]
    pub(crate) use tracing::{debug, error, info, trace, warn};
}
