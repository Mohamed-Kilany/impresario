#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::todo,
        clippy::unreachable
    )
)]

//! impresario-master: CLI, planner, executor, reporters, the embedded LSP
//! and the MCP server.

pub mod account;
pub mod app_device;
pub mod apple;
pub mod artifact_cmd;
pub mod cli;
pub mod definitions;
pub mod doctor;
pub mod exec;
pub mod inspect;
pub mod inspector;
pub mod install;
pub mod jobs;
pub mod jobs_cmd;
pub mod lsp;
pub mod mcp;
pub mod open;
pub mod plan;
pub mod profile_cmd;
pub mod redact;
pub mod render;
pub mod report;
pub mod reporters;
pub mod resident;
pub mod tests_cmd;
pub mod time_fmt;
pub mod tools_cmd;
pub mod web;
pub mod web_service;
pub mod wizard;
