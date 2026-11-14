//! Interpreter of `lir`, until the Cranelift backend (v0.2.0-beta.5).

pub mod env;
mod error;
pub mod value;

pub use env::Vm;
pub use value::Value;

use env::not_computed;
use errors::{Errors, all};
use ir::lir;

/// `lir` → values: `lir.execute(&mut vm)`
pub trait Executing {
    /// define every global of the module, in order, after the globals `vm`
    /// keeps of the previous modules; or every (internal) error
    fn execute(&self, vm: &mut Vm) -> Result<(), Errors>;
}

impl Executing for lir::Module {
    fn execute(&self, vm: &mut Vm) -> Result<(), Errors> {
        let defined = self.globals.iter().map(|global| match vm.define(global) {
            Some(_) => Ok(()),
            None => Err(not_computed(error::undefined(&global.symbol))),
        });
        all(defined)
    }
}
