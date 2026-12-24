//! Runs the real `hoshi2star-cli` program on synthetic games, with a temporary
//! data folder and a simulated model server. Never the user's database, never
//! a paid service.

mod base;
mod display;
mod edit;
mod glossary;
mod marks;
mod server;
#[cfg(target_os = "linux")]
mod stop;
mod wolf;
mod world;
