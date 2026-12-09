#![forbid(unsafe_code)]

//! 单块文本编辑 spike：逻辑状态与可嵌入 Rune 视图。

mod block;
pub mod demo;

#[allow(unused_imports)]
pub use block::{BlockEdit, TYPING_BREAK_SECONDS};
