//! The code generated, node by node: the module, its globals and its
//! expressions.

mod expression;
mod global;
mod module;

pub(in crate::codegen) use module::generate;
