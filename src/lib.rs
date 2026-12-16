//! Algorust: a live-coding language, audio engine and visual rig for algoraves.

pub mod agent;
pub mod crowd;
pub mod ast;
pub mod automation;
pub mod dsp;
pub mod engine;
pub mod json;
pub mod lexer;
pub mod live;
pub mod measure;
pub mod parser;
pub mod patch;
pub mod reference;
pub mod sample;
pub mod server;
pub mod settings;
pub mod shaderbot;
pub mod signal;
pub mod stage;
pub mod tutorial;
pub mod wav;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
