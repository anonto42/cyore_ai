// Cyore's Stage 3 agent: turns plain-English requests into commands with a small router
// and a language model (brain.rs),
// and runs each one only after a safety check and the user's explicit confirmation.
// See agent/README.md and the add-agent design.

pub mod activity;
pub mod agent;
pub mod brain;
pub mod builtin;
pub mod cards;
pub mod clipboard;
pub mod conversation;
pub mod device;
pub mod editor;
pub mod embedded;
pub mod explain;
pub mod findings;
pub mod frame;
pub mod graph;
pub mod help;
pub mod history;
pub mod knowledge;
pub mod library;
pub mod live;
pub mod logs;
pub mod manual;
pub mod memory;
pub mod notes;
pub mod quoting;
pub mod qwen;
pub mod readings;
pub mod research;
pub mod reviewed;
pub mod rules;
pub mod runner;
pub mod safety;
pub mod scope;
pub mod screen;
pub mod shortcuts;
pub mod skills;
pub mod steps;
pub mod todo;
pub mod tool_catalog;
pub mod tools;
pub mod typo;
pub mod ui;
pub mod upgrade;
pub mod websearch;
pub mod webtext;
pub mod windows;
