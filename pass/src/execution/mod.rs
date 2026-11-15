//! Interpreter of `lir`, until the Cranelift backend (v0.2.0-beta.5). No
//! error: the `lir` of a checked `tir` runs; a global used before its
//! definition is a bug of the compiler, a panic.

pub mod env;
pub mod value;

pub use env::{Values, Vm};
pub use value::Value;

use ir::lir;

/// `lir` → values: `lir.execute(&mut vm)`
pub trait Executing {
    /// define every global of the module, in order, after the globals `vm`
    /// keeps of the previous modules; then the values of `main`
    fn execute(&self, vm: &mut Vm) -> Values;
}

impl Executing for lir::Module {
    fn execute(&self, vm: &mut Vm) -> Values {
        for global in &self.globals {
            vm.define(global.id, &global.init);
        }
        (self.main.iter())
            .map(|output| (output.id, vm.eval(&output.expr)))
            .collect()
    }
}
