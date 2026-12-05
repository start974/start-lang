//! Generates a test per case of `tests/cmd` (`trycmd`), in `OUT_DIR`, for
//! `tests/cli_tests.rs`.

use glob::glob;
use std::fmt::Write as _;
use std::{collections::HashMap, env, fs, path::Path};

// ============================================================================
// Generated tests
// ============================================================================

/// the tests of the cases of `tests/cmd`, in the file `generated_cli_tests.rs`
fn build_cli_tests() {
    let out_dir = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    let dest_path = format!("{out_dir}/generated_cli_tests.rs");

    let mut modules: HashMap<String, Vec<(String, String)>> = HashMap::new();

    let patterns = ["tests/cmd/**/*.trycmd", "tests/cmd/**/*.toml"];

    let files = patterns
        .iter()
        .flat_map(|pattern| glob(pattern).expect("valid glob pattern"))
        .filter_map(Result::ok)
        .collect::<Vec<_>>();

    for path in files {
        let module_name = path
            .parent()
            .and_then(|p| p.file_name())
            .unwrap_or_else(|| Path::new("root").as_os_str())
            .to_string_lossy()
            .replace('-', "_");

        // `.` and `-` cannot be in a Rust name
        let test_name = path
            .file_stem()
            .expect("a test file has a name")
            .to_string_lossy()
            .replace(['.', '-'], "_");

        let path_str = path.to_string_lossy().into_owned();

        modules
            .entry(module_name)
            .or_default()
            .push((test_name, path_str));
    }

    let mut output = String::new();
    output.push_str("// AUTO-GENERATED FILE - DO NOT EDIT\n");

    for (module, tests) in modules {
        writeln!(output, "mod {module} {{").expect("writing to a String cannot fail");
        for (test_name, path) in tests {
            write!(
                output,
                r#"
    #[test]
    fn {test_name}() {{
        trycmd::TestCases::new()
            .case("{path}")
            .run();
    }}
"#
            )
            .expect("writing to a String cannot fail");
        }
        output.push_str("}\n");
    }

    fs::write(dest_path, output).expect("cannot write the generated tests");
}

// ============================================================================
// Main
// ============================================================================

fn main() {
    build_cli_tests();
}
