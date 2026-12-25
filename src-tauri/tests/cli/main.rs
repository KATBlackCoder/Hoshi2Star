//! Runs the real `hoshi2star-cli` program on synthetic games, with a temporary
//! data folder and a simulated model server. Never the user's database, never
//! a paid service.

mod base;
mod display;
mod edit;
mod glossary;
mod leak;
mod marks;
#[cfg(target_os = "linux")]
mod menu;
mod server;
#[cfg(target_os = "linux")]
mod stop;
#[cfg(target_os = "linux")]
mod terminal;
#[cfg(target_os = "linux")]
mod web;
mod wolf;
mod world;
