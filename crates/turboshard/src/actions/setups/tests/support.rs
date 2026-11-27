//! A scratch repository to run setups in, with real `bash` and `node`.

mod block;
mod capture;
mod contract;
mod defect;
mod failures;
mod file_commands;
mod ordered;
mod pick;
mod post;
mod post_chain;
mod repo;
mod scene;
mod setup;
mod tree;
mod unpacked;
mod zips;

pub(super) use block::Block;
pub(super) use contract::Contract;
pub(super) use defect::Defect;
pub(super) use failures::Failures;
pub(super) use file_commands::FileCommands;
pub(super) use ordered::Ordered;
pub(super) use post_chain::PostChain;
pub(super) use repo::Repo;
pub(super) use unpacked::Unpacked;
