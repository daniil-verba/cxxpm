use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::sleep;
use std::time::Duration;

static NEXT_TEMP_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let id = NEXT_TEMP_DIR.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "cxxpm_test_{}_{}_{}",
            std::process::id(),
            label,
            id
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("failed to create temp dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn join(&self, name: impl AsRef<Path>) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn cxxpm() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cxxpm"))
}

fn run_cxxpm(args: &[&str]) -> Output {
    cxxpm().args(args).output().expect("failed to run cxxpm")
}

fn run_in(dir: &Path, args: &[&str]) -> Output {
    cxxpm()
        .current_dir(dir)
        .args(args)
        .output()
        .expect("failed to run cxxpm")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "command failed with {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        stdout(output),
        stderr(output)
    );
}

fn assert_failure(output: &Output, expected_code: i32) {
    assert_eq!(
        output.status.code(),
        Some(expected_code),
        "unexpected exit status\nstdout:\n{}\nstderr:\n{}",
        stdout(output),
        stderr(output)
    );
}

fn new_project(directory: &Path, name: &str, cmake: bool) -> PathBuf {
    let project = directory.join(name);
    let mut cmd = cxxpm();
    cmd.arg("new");
    if cmake {
        cmd.arg("--cmake");
    }
    cmd.arg(&project);
    let output = cmd.output().expect("failed to run cxxpm new");
    assert_success(&output);
    project
}

fn executable_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

fn binary_path(project: &Path, profile: &str, name: &str) -> PathBuf {
    project
        .join("build")
        .join(profile)
        .join(executable_name(name))
}

fn find_built_binary(project: &Path, profile: &str, name: &str) -> Option<PathBuf> {
    let root = project.join("build").join(profile);
    let file_name = executable_name(name);
    let candidates = [
        root.join(&file_name),
        root.join("Debug").join(&file_name),
        root.join("Release").join(&file_name),
        root.join("bin").join(&file_name),
    ];
    candidates.into_iter().find(|path| path.is_file())
}

fn write_main_source(project: &Path, source: &str) {
    fs::write(project.join("src").join("main.cpp"), source).expect("failed to write main.cpp");
}

const ARGS_PROGRAM: &str = r#"#include <iostream>

int main(int argc, char** argv) {
    for (int i = 1; i < argc; ++i) {
        std::cout << argv[i] << "\n";
    }
    return 7;
}
"#;

#[test]
fn version_help_and_list() {
    let version = run_cxxpm(&["--version"]);
    assert_success(&version);
    assert_eq!(
        stdout(&version).trim(),
        format!("cxxpm {}", env!("CARGO_PKG_VERSION"))
    );

    let help = run_cxxpm(&["--help"]);
    assert_success(&help);
    let help_text = stdout(&help);
    for needle in [
        "Usage: cxxpm [OPTIONS] [COMMAND]",
        "Commands:",
        "build, b",
        "(TODO)",
        "cxxpm help <command>",
    ] {
        assert!(
            help_text.contains(needle),
            "missing `{needle}` in:\n{help_text}"
        );
    }

    let list = run_cxxpm(&["--list"]);
    assert_success(&list);
    let list_text = stdout(&list);
    assert!(list_text.contains("Available commands:"));
    assert!(list_text.contains("clean"));
    assert!(list_text.contains("install"));

    let build_help = run_cxxpm(&["help", "build"]);
    assert_success(&build_help);
    let build_help_text = stdout(&build_help);
    assert!(build_help_text.contains("Usage: cxxpm build [--release|--debug]"));
    assert!(build_help_text.contains("Aliases: b"));

    let add_help = run_cxxpm(&["help", "add"]);
    assert_success(&add_help);
    assert!(stdout(&add_help).contains("Status: TODO"));

    let unknown_help = run_cxxpm(&["help", "missing"]);
    assert_failure(&unknown_help, 1);
    assert!(stderr(&unknown_help).contains("no such command"));

    let unknown_command = run_cxxpm(&["missing"]);
    assert_failure(&unknown_command, 1);
    assert!(stderr(&unknown_command).contains("no such command"));

    let hello = run_cxxpm(&["hello"]);
    assert_failure(&hello, 1);
    assert!(stderr(&hello).contains("no such command"));
}

#[test]
fn unimplemented_commands_fail() {
    for command in [
        "test",
        "check",
        "fmt",
        "doc",
        "search",
        "install",
        "uninstall",
        "add",
        "remove",
    ] {
        let output = run_cxxpm(&[command]);
        assert_failure(&output, 1);
        let error = stderr(&output);
        assert!(
            error.contains(&format!("`cxxpm {command}` is not implemented yet")),
            "unexpected error for `{command}`:\n{error}"
        );
    }
}

#[test]
fn new_creates_native_and_cmake_projects() {
    let tmp = TempDir::new("new");
    let native = new_project(tmp.path(), "demo_app", false);

    let manifest = fs::read_to_string(native.join("cxxpm.toml")).unwrap();
    for needle in [
        "name = \"demo_app\"",
        "version = \"0.1.0\"",
        "standard = \"C++17\"",
        "cmake = false",
        "profile = \"debug\"",
        "[dependencies]",
    ] {
        assert!(
            manifest.contains(needle),
            "missing `{needle}` in:\n{manifest}"
        );
    }
    assert!(native.join("src").join("main.cpp").is_file());
    assert!(native.join("include").join("main.hpp").is_file());
    assert!(!native.join("CMakeLists.txt").exists());
    assert!(
        fs::read_to_string(native.join("src").join("main.cpp"))
            .unwrap()
            .contains("Hello, world!")
    );

    let cmake_path = tmp.join("cmake_app");
    let cmake_output = cxxpm()
        .arg("new")
        .arg(&cmake_path)
        .arg("--cmake")
        .output()
        .expect("failed to run cxxpm new");
    assert_success(&cmake_output);
    let cmake_manifest = fs::read_to_string(cmake_path.join("cxxpm.toml")).unwrap();
    assert!(cmake_manifest.contains("cmake = true"));
    let cmake_lists = fs::read_to_string(cmake_path.join("CMakeLists.txt")).unwrap();
    assert!(cmake_lists.contains("project(cmake_app VERSION 0.1.0 LANGUAGES CXX)"));
    assert!(cmake_lists.contains("set(CMAKE_CXX_STANDARD 17)"));

    let invalid_name = tmp.join("1bad");
    let invalid_output = cxxpm()
        .arg("new")
        .arg(&invalid_name)
        .output()
        .expect("failed to run cxxpm new");
    assert_failure(&invalid_output, 1);
    assert!(stderr(&invalid_output).contains("invalid package name"));

    let existing_output = cxxpm()
        .arg("new")
        .arg(&native)
        .output()
        .expect("failed to run cxxpm new");
    assert_failure(&existing_output, 1);
    assert!(stderr(&existing_output).contains("already exists"));

    let unknown_flag = cxxpm()
        .arg("new")
        .arg(tmp.join("flag_app"))
        .arg("--unknown")
        .output()
        .expect("failed to run cxxpm new");
    assert_failure(&unknown_flag, 1);
    assert!(stderr(&unknown_flag).contains("unknown option"));
}

#[test]
fn init_imports_cmake_and_supports_cmake_flag() {
    let tmp = TempDir::new("init");
    let imported = tmp.join("imported_app");
    fs::create_dir_all(imported.join("src")).unwrap();
    fs::write(imported.join("src").join("main.cpp"), "// custom source\n").unwrap();
    fs::write(
        imported.join("CMakeLists.txt"),
        "cmake_minimum_required(VERSION 3.14)\n\
project(imported_app VERSION 2.3.4 LANGUAGES CXX)\n\
set(CMAKE_CXX_STANDARD 20)\n\
find_package(fmt 10.0)\n",
    )
    .unwrap();

    let output = run_in(&imported, &["init"]);
    assert_success(&output);
    let manifest = fs::read_to_string(imported.join("cxxpm.toml")).unwrap();
    for needle in [
        "name = \"imported_app\"",
        "version = \"2.3.4\"",
        "standard = \"C++20\"",
        "cmake = true",
        "fmt = \"10.0\"",
    ] {
        assert!(
            manifest.contains(needle),
            "missing `{needle}` in:\n{manifest}"
        );
    }
    assert_eq!(
        fs::read_to_string(imported.join("src").join("main.cpp")).unwrap(),
        "// custom source\n"
    );
    assert!(imported.join("include").join("main.hpp").is_file());

    let second = run_in(&imported, &["init"]);
    assert_failure(&second, 1);
    assert!(stderr(&second).contains("already exists"));

    let with_cmake = tmp.join("init_cmake_app");
    fs::create_dir_all(&with_cmake).unwrap();
    let init_cmake = run_in(&with_cmake, &["init", "--cmake"]);
    assert_success(&init_cmake);
    assert!(with_cmake.join("CMakeLists.txt").is_file());
    assert!(
        fs::read_to_string(with_cmake.join("cxxpm.toml"))
            .unwrap()
            .contains("cmake = true")
    );

    let bad_flag = run_in(&with_cmake, &["init", "--bad"]);
    assert_failure(&bad_flag, 1);
    assert!(stderr(&bad_flag).contains("unknown argument"));
}

#[test]
fn native_build_run_profiles_and_arguments() {
    let tmp = TempDir::new("native");
    let project = new_project(tmp.path(), "native_app", false);

    let debug_build = run_in(&project, &["build"]);
    assert_success(&debug_build);
    assert!(binary_path(&project, "debug", "native_app").is_file());

    let release_build = run_in(&project, &["build", "--release"]);
    assert_success(&release_build);
    assert!(binary_path(&project, "release", "native_app").is_file());

    let conflict = run_in(&project, &["build", "--debug", "--release"]);
    assert_failure(&conflict, 1);
    assert!(stderr(&conflict).contains("cannot be used together"));

    write_main_source(&project, ARGS_PROGRAM);

    let run_release = run_in(&project, &["run", "--release", "--", "one", "--two"]);
    assert_failure(&run_release, 7);
    let release_text = stdout(&run_release);
    assert!(release_text.lines().any(|line| line == "one"));
    assert!(release_text.lines().any(|line| line == "--two"));

    let run_bare_args = run_in(&project, &["run", "two"]);
    assert_failure(&run_bare_args, 7);
    assert!(stdout(&run_bare_args).lines().any(|line| line == "two"));

    let bad_option = run_in(&project, &["run", "--unknown"]);
    assert_failure(&bad_option, 1);
    assert!(stderr(&bad_option).contains("unexpected option"));
}

#[test]
fn manifest_profile_default_and_cli_override() {
    let tmp = TempDir::new("profile");
    let project = new_project(tmp.path(), "profile_app", false);
    let manifest_path = project.join("cxxpm.toml");
    let manifest = fs::read_to_string(&manifest_path).unwrap();
    assert!(manifest.contains("profile = \"debug\""));
    fs::write(
        &manifest_path,
        manifest.replace("profile = \"debug\"", "profile = \"release\""),
    )
    .unwrap();

    let release_build = run_in(&project, &["build"]);
    assert_success(&release_build);
    assert!(binary_path(&project, "release", "profile_app").is_file());
    assert!(!binary_path(&project, "debug", "profile_app").is_file());

    let run_default = run_in(&project, &["run"]);
    assert_success(&run_default);
    assert!(stdout(&run_default).contains("Hello, world!"));
    assert!(stdout(&run_default).contains("release"));

    let debug_override = run_in(&project, &["build", "--debug"]);
    assert_success(&debug_override);
    assert!(binary_path(&project, "debug", "profile_app").is_file());
}

#[test]
fn invalid_manifest_reports_file_and_line() {
    let tmp = TempDir::new("manifest");
    let project = new_project(tmp.path(), "broken_app", false);

    fs::write(
        project.join("cxxpm.toml"),
        "[package]\nname = \"broken_app\"\nunknown = \"x\"\n",
    )
    .unwrap();
    let unknown_key = run_in(&project, &["build"]);
    assert_failure(&unknown_key, 1);
    let error = stderr(&unknown_key);
    assert!(error.contains("cxxpm.toml:3:"), "{error}");
    assert!(error.contains("unknown key `unknown`"), "{error}");

    fs::write(
        project.join("cxxpm.toml"),
        "[package]\nname = \"broken_app\"\nprofile = \"fast\"\n",
    )
    .unwrap();
    let bad_profile = run_in(&project, &["build"]);
    assert_failure(&bad_profile, 1);
    let error = stderr(&bad_profile);
    assert!(error.contains("invalid profile `fast`"), "{error}");
}

#[test]
fn cmake_project_builds_and_runs_both_profiles() {
    let tmp = TempDir::new("cmake");
    let project = new_project(tmp.path(), "cmake_app", true);
    assert!(project.join("CMakeLists.txt").is_file());

    let debug_build = run_in(&project, &["build"]);
    assert_success(&debug_build);
    assert!(project.join("build/debug/CMakeCache.txt").is_file());
    assert!(find_built_binary(&project, "debug", "cmake_app").is_some());

    let release_build = run_in(&project, &["build", "--release"]);
    assert_success(&release_build);
    assert!(project.join("build/release/CMakeCache.txt").is_file());
    assert!(find_built_binary(&project, "release", "cmake_app").is_some());

    // GNU make 3.81 (shipped with macOS) compares mtimes with one-second
    // resolution, so make sure the edited source has a strictly newer mtime.
    sleep(Duration::from_millis(1100));
    write_main_source(&project, ARGS_PROGRAM);
    let run_release = run_in(&project, &["run", "--release", "--", "cmake-arg"]);
    assert_failure(&run_release, 7);
    assert!(stdout(&run_release).lines().any(|line| line == "cmake-arg"));
}

#[test]
fn cmake_is_autodetected_even_when_manifest_says_false() {
    let tmp = TempDir::new("autodetect");
    let project = new_project(tmp.path(), "detect_app", true);
    let manifest_path = project.join("cxxpm.toml");
    let manifest = fs::read_to_string(&manifest_path).unwrap();
    fs::write(
        &manifest_path,
        manifest.replace("cmake = true", "cmake = false"),
    )
    .unwrap();
    let _ = fs::remove_dir_all(project.join("build"));

    let build = run_in(&project, &["build"]);
    assert_success(&build);
    assert!(project.join("build/debug/CMakeCache.txt").is_file());
}

#[test]
fn cmake_true_without_cmakelists_is_an_error() {
    let tmp = TempDir::new("missing_cmake");
    let project = new_project(tmp.path(), "no_cmake_app", false);
    let manifest_path = project.join("cxxpm.toml");
    let manifest = fs::read_to_string(&manifest_path).unwrap();
    fs::write(
        &manifest_path,
        manifest.replace("cmake = false", "cmake = true"),
    )
    .unwrap();

    let build = run_in(&project, &["build"]);
    assert_failure(&build, 1);
    assert!(stderr(&build).contains("CMakeLists.txt was not found"));
}

#[test]
fn builds_include_files_nested_in_src() {
    let tmp = TempDir::new("nested");
    let project = new_project(tmp.path(), "nested_app", false);
    fs::create_dir_all(project.join("src").join("sub")).unwrap();
    fs::write(
        project.join("src").join("main.cpp"),
        "int helper();\nint main() { return helper(); }\n",
    )
    .unwrap();
    fs::write(
        project.join("src").join("sub").join("helper.cpp"),
        "int helper() { return 0; }\n",
    )
    .unwrap();

    let build = run_in(&project, &["build"]);
    assert_success(&build);
    let run = run_in(&project, &["run"]);
    assert_success(&run);
}

#[test]
fn unknown_command_with_os_string_arguments() {
    let args: [&OsStr; 1] = [OsStr::new("unknown-command")];
    let output = cxxpm().args(args).output().expect("failed to run cxxpm");
    assert_failure(&output, 1);
    assert!(stderr(&output).contains("no such command"));
}
