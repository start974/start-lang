//! What the tools share: the file they read, the outputs they show.

mod load;
mod outputs;

pub use load::{kind_of, load};
pub use outputs::{CommandOutput, Compiled, evaluate, outputs};
