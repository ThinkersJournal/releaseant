//! ReleaseAnt: ordered, verified, resumable publishing of Rust crates and workspaces to crates.io, with read-back.
//!
//! The pure core (R2): the publish set and order ([`plan`]), the append-only [`ledger`], and the run
//! loop ([`run`]) over a [`registry::Registry`] trait, testable against a fake. The process layer
//! (R3): [`source`] (`git archive` of a commit), [`cargo`] (run cargo), [`classify`] (read cargo's
//! output against captured samples), [`verify`] (build the extracted tarballs), [`crates_io`] (the
//! real registry), [`pipeline`] (prepare, verify, publish, read back) and [`yank`]. The design is
//! `docs/DESIGN.md`.
//!
//! # What is supported as a library
//!
//! ReleaseAnt is first a command. For code that calls it, the supported surface is [`cli::run`] and
//! [`cli::run_code`] (the whole command line), [`metadata`] and [`plan`] (the publish set and order),
//! [`ledger`] (including [`ledger::LedgerLock`]), and [`run`] with the [`registry`] traits. A change that
//! breaks one of these is a breaking release, named in the changelog. Every other public module is the
//! command's own machinery: public so it can be tested and reused at your own risk, and it can change in
//! any release without a changelog note. `examples/plan_order.rs` is a small program on the supported part.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod artifact;
pub mod artifacts_cmd;
pub mod cargo;
pub mod categories;
pub mod ci;
pub mod cite;
pub mod classify;
pub mod cli;
pub mod clock;
pub mod config;
pub mod crates_io;
mod exact;
pub mod externals;
pub mod gh_forge;
pub mod images;
pub mod ledger;
pub mod metadata;
pub mod msrv;
pub mod names;
pub mod pipeline;
pub mod plan;
pub mod preflight;
mod proc;
pub mod progress;
pub mod registry;
pub mod release;
pub mod release_repo;
pub mod retry;
pub mod run;
pub mod source;
pub mod stage;
pub mod tag;
pub mod verify;
pub mod yank;
