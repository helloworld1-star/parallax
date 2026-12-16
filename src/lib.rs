//! Parallax finds Soroban storage footprint conflicts that stop a contract's
//! transactions from running in parallel.
//!
//! Pipeline: [`scenario`] describes calls, [`source::local`] runs them in-process
//! in the Soroban host's recording mode to get footprints, [`graph`] builds the
//! conflict graph, [`hot`] ranks hot keys, [`advice`] suggests fixes and
//! [`report`] renders the result.

pub mod advice;
pub mod footprint;
pub mod graph;
pub mod hot;
pub mod report;
pub mod scenario;
pub mod source;
