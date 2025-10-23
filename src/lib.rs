pub mod client;

pub mod frame;
pub use frame::Frame;

mod parse;
use parse::{Parse, ParseError};

mod connection;
pub use connection::Connection;

pub const DEFAULT_PORT: &str = "6379";
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;


pub mod cmd;