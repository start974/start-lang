use crate::lir::{ExprId, Expression, Global};
use pp::pretty::*;

// ============================================================================
// Module
// ============================================================================

/// the code of a module: its globals in topological order, each one after
/// the globals it uses (of this module or of a previous one); then `main`,
/// the values to get back at the end, in the order of the commands
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Module {
    pub globals: Vec<Global>,
    pub main: Vec<Output>,
}

/// a value to get back at the end: `expr`, the expression of the `Eval`
/// `id` of `tir`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub id: ExprId,
    pub expr: Expression,
}

/// `eval #id := expr`
impl Pretty for Output {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        Doc::nil()
            .append(theme.keyword(&"eval"))
            .append(Doc::space())
            .append(theme.def_var(&format!("#{}", self.id)))
            .append(Doc::space())
            .append(theme.operator(&":="))
            .append(Doc::line().append(self.expr.pretty(theme)).nest(2))
            .group()
    }
}

/// the globals, then `main`
impl Pretty for Module {
    fn pretty(&self, theme: &Theme) -> Doc<'_> {
        let globals = self.globals.iter().map(|global| global.pretty(theme));
        let main = self.main.iter().map(|output| output.pretty(theme));
        Doc::intersperse(globals.chain(main), Doc::hardline())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kir::{self, ExprStore as _, ModuleId, Name};
    use crate::lir::Constant;
    use crate::location::{SourceId, Span};
    use crate::tir::Node;

    #[test]
    fn globals_then_main() {
        let mut ids = kir::Module::new(ModuleId(0), SourceId::Tui(1));
        let name = Node {
            value: "a".to_string(),
            span: Span::default(),
        };
        let a = ids.declare_expr(name, Span::default());
        let eval = ids.declare_expr(Name::Fresh, Span::default());
        let module = Module {
            globals: vec![Global {
                id: a,
                symbol: "a".to_string(),
                init: Expression::Constant(Constant::Nat(3u8.into())),
            }],
            main: vec![Output {
                id: eval,
                expr: Expression::Global(a),
            }],
        };
        assert_eq!(
            module.make_string(&Theme::default()),
            "global #0.0 a := 3\neval #0.1 := #0.0"
        );
    }
}
