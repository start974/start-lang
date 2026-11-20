use assert_cmd::cargo::cargo_bin_cmd;
use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::process::Output;

fn exec_startlang<Args, Assert>(name: &str, perm: u32, f_args: Args, assert: Assert)
where
    Args: Fn(&str) -> Vec<&str>,
    Assert: Fn(&str, Output),
{
    let path = std::env::temp_dir().join(name);
    let path_str = path.to_str().unwrap();

    let mut file = File::create(&path).unwrap();
    writeln!(file, "#eval 42.").unwrap();

    let mut perms = fs::metadata(&path).unwrap().permissions();
    perms.set_mode(perm);
    fs::set_permissions(&path, perms.clone()).unwrap();

    let output = cargo_bin_cmd!("startlang").args(f_args(path_str)).output();

    perms.set_mode(0o644);
    fs::set_permissions(&path, perms).unwrap();
    fs::remove_file(&path).unwrap();

    let output = output.unwrap();
    assert(path_str, output);
}

mod format {
    #[test]
    fn without_read_permission() {
        super::exec_startlang(
            "format_file_bad_read.snbx",
            0o244,
            |path| vec!["format", path],
            |path, output| {
                assert_eq!(output.status.code().unwrap(), 2);
                assert_eq!(
                    String::from_utf8_lossy(&output.stderr),
                    format!(
                        "[COM-002] Error: Cannot read file \"{path}\".\nHelp: check that the file exists and that you can read it\n"
                    )
                );
                assert_eq!(String::from_utf8_lossy(&output.stdout), "");
            },
        );
    }

    #[test]
    fn without_write_permission() {
        super::exec_startlang(
            "format_file_bad_write.snbx",
            0o444,
            |path| vec!["format", path],
            |path, output| {
                assert_eq!(output.status.code().unwrap(), 4);
                assert_eq!(
                    String::from_utf8_lossy(&output.stderr),
                    format!(
                        "[COM-004] Error: Cannot write file \"{path}\".\nHelp: check that the directory exists and that you can write in it\n"
                    )
                );
                assert_eq!(String::from_utf8_lossy(&output.stdout), "");
            },
        );
    }
}

mod run {
    #[test]
    fn without_read_permission() {
        super::exec_startlang(
            "run_file_bad_read.snbx",
            0o244,
            |path| vec!["run", path],
            |path, output| {
                assert_eq!(output.status.code().unwrap(), 2);
                assert_eq!(
                    String::from_utf8_lossy(&output.stderr),
                    format!(
                        "[COM-002] Error: Cannot read file \"{path}\".\nHelp: check that the file exists and that you can read it\n"
                    )
                );
                assert_eq!(String::from_utf8_lossy(&output.stdout), "");
            },
        );
    }
}
