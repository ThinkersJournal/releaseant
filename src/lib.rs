//! ReleaseAnt: ordered, verified, resumable publishing of Rust crates and workspaces to crates.io, with read-back.
//!
//! The pure core (R2): the publish set and order ([`plan`]), the append-only [`ledger`], and the run
//! loop ([`run`]) over a [`registry::Registry`] trait, testable against a fake. The process layer
//! (R3): [`source`] (`git archive` of a commit), [`cargo`] (run cargo), [`classify`] (read cargo's
//! output against captured samples), [`verify`] (build the extracted tarballs), [`crates_io`] (the
//! real registry), [`pipeline`] (prepare, verify, publish, read back) and [`yank`]. The design is
//! `docs/DESIGN.md`.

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
