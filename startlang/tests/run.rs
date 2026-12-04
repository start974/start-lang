use startlang::run::{Compiler, Debug};
use std::path::Path;

/// the phases `--debug` asked for, as set in the compiler of a file
fn phases(debug: &[Debug]) -> [bool; 8] {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cmd/run/phases.in/three.snbx");
    let compiler = Compiler::new(&path, debug);
    assert_eq!(compiler.code(), 0, "{} not read", path.display());
    [
        compiler.debug_lexing,
        compiler.debug_parsing,
        compiler.debug_lowering,
        compiler.debug_resolution,
        compiler.debug_dependencies,
        compiler.debug_inference,
        compiler.debug_type_checking,
        compiler.debug_codegen,
    ]
}

#[test]
fn compiler_debugs_the_phases_asked() {
    assert_eq!(phases(&[]), [false; 8]);
    assert_eq!(
        phases(&[
            Debug::Lexing,
            Debug::Dependencies,
            Debug::Inference,
            Debug::TypeChecking
        ]),
        [true, false, false, false, true, true, true, false]
    );
}

#[test]
fn no_run_without_a_kind() {
    for path in ["a.st", "a.txt", "a"] {
        let code = Compiler::new(Path::new(path), &[]).run().code();
        assert_eq!(code, 3, "{path}");
    }
}

#[test]
fn no_run_without_the_file() {
    let code = Compiler::new(Path::new("missing.snbx"), &[Debug::Lexing])
        .run()
        .code();
    assert_ne!(code, 0);
}
