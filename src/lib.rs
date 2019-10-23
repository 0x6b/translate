#[macro_use]
extern crate strum_macros;

extern crate clipboard as rust_clipboard;

extern crate reqwest;
extern crate serde_derive;

extern crate log;
extern crate stderrlog;

extern crate colored;
extern crate strum;
extern crate termsize;
extern crate textwrap;

pub mod client;
pub mod clipboard;
pub mod print;
