// the paths the derive writes (`::errors::…`) also inside this crate
extern crate self as errors;

mod diagnostic;
mod error;
mod message;
mod partial;
pub mod printer;
mod result_errors;

pub use diagnostic::Diagnostic;
#[allow(deprecated)]
pub use error::{Error, Errors};
/// `#[derive(Diagnostic)]`: an enum whose variants each hold one
/// `Diagnostic` calls each method on the variant at hand
pub use errors_derive::Diagnostic;
pub use message::Message;
pub use partial::{Partial, Transpose};
pub use result_errors::{ResultErrors, all};
