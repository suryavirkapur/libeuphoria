//! Which notes matter for a query, without a database, files or an embedding model.
//!
//! [`rank`] orders notes on this machine. [`jev`] asks a hosted decision model about each of them,
//! which also works across languages. This crate does no I/O unless the `client` feature is on.

pub mod jev;
mod rank;

pub use rank::{liveliness, rank, Note};
