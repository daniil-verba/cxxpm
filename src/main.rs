// TODO: cxxpm init . --clear (WARNING)
// TODO: cxxpm build --gcc/--clang
// TODO: lib config
// TODO: cxxpm install --a(all, cmake), --c(clear)
// TODO: cxxpm add lib
// TODO: CLI-menu new/init build/run

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CommandStatus {
    Implemented,
    Todo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CompilerKind {
    GnuLike,
    Msvc,
}

fn compiler_kind(program: &str) -> CompilerKind {
    let file_name = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let lower = file_name.to_ascii_lowercase();
    let stem = lower.strip_suffix(".exe").unwrap_or(&lower);

    if stem == "cl" || stem == "clang-cl" {
        CompilerKind::Msvc
    } else {
        CompilerKind::GnuLike
    }
}

#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    fs::metadata(path)
        .map(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable_file(path: &Path) -> bool {
    path.is_file()
}

fn program_in_path(program: &str) -> bool {
    let program_path = Path::new(program);
    if program_path.components().count() > 1 || program_path.is_absolute() {
        return is_executable_file(program_path);
    }

    let Some(path_var) = env::var_os("PATH") else {
        return false;
    };

    for directory in env::split_paths(&path_var) {
        if is_executable_file(&directory.join(program)) {
            return true;
        }

        if cfg!(windows) {
            let extensions =
                env::var("PATHEXT").unwrap_or_else(|_| String::from(".COM;.EXE;.BAT;.CMD"));
            for extension in extensions.split(';') {
                let extension = extension.trim();
                if extension.is_empty() {
                    continue;
                }
                let extension = if extension.starts_with('.') {
                    extension.to_string()
                } else {
                    format!(".{extension}")
                };
                if is_executable_file(&directory.join(format!("{program}{extension}"))) {
                    return true;
                }
            }
        }
    }

    false
}

fn is_program_available(program: &str) -> bool {
    if compiler_kind(program) == CompilerKind::Msvc {
        return program_in_path(program);
    }

    Command::new(program)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn detect_compiler() -> (String, CompilerKind) {
    if let Ok(cxx) = env::var("CXX") {
        let cxx = cxx.trim().to_string();
        if !cxx.is_empty() {
            let kind = compiler_kind(&cxx);
            return (cxx, kind);
        }
    }

    let candidates: &[&str] = if cfg!(windows) {
        &["cl", "clang++", "g++"]
    } else {
        &["g++", "clang++", "c++"]
    };

    for candidate in candidates {
        if is_program_available(candidate) {
            return ((*candidate).to_string(), compiler_kind(candidate));
        }
    }

    let fallback = if cfg!(windows) { "cl" } else { "g++" };
    (fallback.to_string(), compiler_kind(fallback))
}

fn msvc_standard_flag(standard: &str) -> String {
    match standard.trim_start_matches("C++") {
        "11" | "14" => String::from("/std:c++14"),
        "17" => String::from("/std:c++17"),
        "20" => String::from("/std:c++20"),
        _ => String::from("/std:c++latest"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Profile {
    Debug,
    Release,
}

impl Profile {
    fn dir_name(self) -> &'static str {
        match self {
            Profile::Debug => "debug",
            Profile::Release => "release",
        }
    }

    fn cmake_name(self) -> &'static str {
        match self {
            Profile::Debug => "Debug",
            Profile::Release => "Release",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "debug" => Some(Profile::Debug),
            "release" => Some(Profile::Release),
            _ => None,
        }
    }
}

struct CommandSpec {
    name: &'static str,
    aliases: &'static [&'static str],
    about: &'static str,
    usage: &'static str,
    status: CommandStatus,
}

// Единый реестр команд: используется для `--help`, `--list` и `help <command>`.
// TODO: при добавлении новых команд не забывать добавлять их сюда.
const COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        name: "build",
        aliases: &["b"],
        about: "Compile the current package",
        usage: "cxxpm build [--release|--debug]",
        status: CommandStatus::Implemented,
    },
    CommandSpec {
        name: "check",
        aliases: &["c"],
        about: "Analyze the current package and report errors, but don't build object files",
        usage: "cxxpm check",
        status: CommandStatus::Todo,
    },
    CommandSpec {
        name: "clean",
        aliases: &[],
        about: "Remove the build directory",
        usage: "cxxpm clean",
        status: CommandStatus::Implemented,
    },
    CommandSpec {
        name: "doc",
        aliases: &["d"],
        about: "Build this package's and its dependencies' documentation",
        usage: "cxxpm doc",
        status: CommandStatus::Todo,
    },
    CommandSpec {
        name: "new",
        aliases: &[],
        about: "Create a new cxxpm package",
        usage: "cxxpm new [--cmake] <PATH>",
        status: CommandStatus::Implemented,
    },
    CommandSpec {
        name: "init",
        aliases: &[],
        about: "Create a new cxxpm package in an existing directory",
        usage: "cxxpm init [--cmake]",
        status: CommandStatus::Implemented,
    },
    CommandSpec {
        name: "add",
        aliases: &[],
        about: "Add dependencies to a manifest file",
        usage: "cxxpm add <PACKAGE>",
        status: CommandStatus::Todo,
    },
    CommandSpec {
        name: "remove",
        aliases: &[],
        about: "Remove dependencies from a manifest file",
        usage: "cxxpm remove <PACKAGE>",
        status: CommandStatus::Todo,
    },
    CommandSpec {
        name: "run",
        aliases: &["r"],
        about: "Run a binary or example of the local package",
        usage: "cxxpm run [--release|--debug] [ARGS]...",
        status: CommandStatus::Implemented,
    },
    CommandSpec {
        name: "test",
        aliases: &["t"],
        about: "Run the tests",
        usage: "cxxpm test",
        status: CommandStatus::Todo,
    },
    CommandSpec {
        name: "search",
        aliases: &[],
        about: "Search registry for packages",
        usage: "cxxpm search <QUERY>",
        status: CommandStatus::Todo,
    },
    CommandSpec {
        name: "install",
        aliases: &[],
        about: "Install a C++ binary",
        usage: "cxxpm install",
        status: CommandStatus::Todo,
    },
    CommandSpec {
        name: "uninstall",
        aliases: &[],
        about: "Uninstall a C++ binary",
        usage: "cxxpm uninstall",
        status: CommandStatus::Todo,
    },
    CommandSpec {
        name: "fmt",
        aliases: &[],
        about: "Format source files",
        usage: "cxxpm fmt",
        status: CommandStatus::Todo,
    },
    CommandSpec {
        name: "help",
        aliases: &[],
        about: "Print help for a command",
        usage: "cxxpm help [COMMAND]",
        status: CommandStatus::Implemented,
    },
];

fn find_command(name: &str) -> Option<&'static CommandSpec> {
    COMMANDS
        .iter()
        .find(|cmd| cmd.name == name || cmd.aliases.contains(&name))
}

fn command_label(cmd: &CommandSpec) -> String {
    if cmd.aliases.is_empty() {
        cmd.name.to_string()
    } else {
        format!("{}, {}", cmd.name, cmd.aliases.join(", "))
    }
}

fn print_command_table() {
    let width = COMMANDS
        .iter()
        .map(|cmd| command_label(cmd).len())
        .max()
        .unwrap_or(0);

    for cmd in COMMANDS {
        let label = command_label(cmd);
        let suffix = if cmd.status == CommandStatus::Todo {
            " (TODO)"
        } else {
            ""
        };
        println!("    {label:<width$}  {}{suffix}", cmd.about);
    }
}

#[derive(Debug)]
struct Config {
    name: String,
    version: String,
    standard: String,
    cmake: bool,
    profile: Profile,
    dependencies: BTreeMap<String, String>,
}

fn is_valid_toml_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;

    for (index, ch) in line.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
        } else if ch == '"' {
            in_string = true;
        } else if ch == '#' {
            return &line[..index];
        }
    }

    line
}

fn parse_toml_string(value: &str) -> Result<String, String> {
    let mut chars = value.chars();
    if chars.next() != Some('"') {
        return Err(String::from("expected a quoted string"));
    }

    let mut result = String::new();
    let mut escaped = false;

    while let Some(ch) = chars.next() {
        if escaped {
            match ch {
                '"' => result.push('"'),
                '\\' => result.push('\\'),
                'n' => result.push('\n'),
                'r' => result.push('\r'),
                't' => result.push('\t'),
                'b' => result.push('\u{0008}'),
                'f' => result.push('\u{000C}'),
                other => return Err(format!("invalid escape sequence `\\{other}`")),
            }
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            if chars.next().is_some() {
                return Err(String::from("unexpected characters after string value"));
            }
            return Ok(result);
        } else {
            result.push(ch);
        }
    }

    Err(String::from("unterminated string value"))
}

fn parse_toml_bool(value: &str) -> Result<bool, String> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("expected `true` or `false`, found `{value}`")),
    }
}

fn normalize_standard(value: &str) -> Option<String> {
    let lower = value.trim().to_ascii_lowercase();
    let number = lower.strip_prefix("c++")?;
    if !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) {
        Some(format!("C++{number}"))
    } else {
        None
    }
}

fn escape_toml_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len());

    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            ch if ch.is_control() => out.push_str(&format!("\\u{:04X}", ch as u32)),
            ch => out.push(ch),
        }
    }

    out
}

fn parse_manifest(content: &str, source: &str) -> Result<Config, String> {
    let content = content.strip_prefix('\u{FEFF}').unwrap_or(content);
    let mut cfg = Config::new("app");
    let mut name_seen = false;
    let mut package_seen = false;
    let mut dependencies_seen = false;
    let mut section = "";
    let mut package_keys: BTreeMap<&str, usize> = BTreeMap::new();

    for (line_index, raw_line) in content.lines().enumerate() {
        let line_number = line_index + 1;
        let line = strip_toml_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }

        let error = |message: String| format!("{source}:{line_number}: {message}");

        if line.starts_with('[') {
            if line.starts_with("[[") {
                return Err(error(String::from("array tables are not supported")));
            }
            let Some(section_name) = line
                .strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
                .map(str::trim)
            else {
                return Err(error(String::from("malformed section header")));
            };

            match section_name {
                "package" => {
                    if package_seen {
                        return Err(error(String::from("duplicate `[package]` section")));
                    }
                    package_seen = true;
                    section = "package";
                }
                "dependencies" => {
                    if dependencies_seen {
                        return Err(error(String::from("duplicate `[dependencies]` section")));
                    }
                    dependencies_seen = true;
                    section = "dependencies";
                }
                other => {
                    return Err(error(format!("unknown section `[{other}]`")));
                }
            }
            continue;
        }

        let Some((raw_key, raw_value)) = line.split_once('=') else {
            return Err(error(String::from("expected `key = value`")));
        };
        let key = raw_key.trim();
        let value = raw_value.trim();

        if !is_valid_toml_key(key) {
            return Err(error(format!("invalid key `{key}`")));
        }

        match section {
            "package" => {
                if let Some(previous_line) = package_keys.insert(key, line_number) {
                    return Err(error(format!(
                        "duplicate key `{key}` (first defined on line {previous_line})"
                    )));
                }

                match key {
                    "name" => {
                        let parsed = parse_toml_string(value).map_err(error)?;
                        if !is_valid_package_name(&parsed) {
                            return Err(error(format!(
                                "invalid package name `{parsed}`: use only ASCII letters, digits, `_`, `-`, and do not start with a digit"
                            )));
                        }
                        cfg.name = parsed;
                        name_seen = true;
                    }
                    "version" => {
                        let parsed = parse_toml_string(value).map_err(error)?;
                        if parsed.trim().is_empty() {
                            return Err(error(String::from("package version cannot be empty")));
                        }
                        cfg.version = parsed;
                    }
                    "standard" => {
                        let parsed = parse_toml_string(value).map_err(error)?;
                        cfg.standard = normalize_standard(&parsed).ok_or_else(|| {
                            error(format!(
                                "invalid C++ standard `{parsed}`: expected a value like `C++17`"
                            ))
                        })?;
                    }
                    "cmake" => {
                        cfg.cmake = parse_toml_bool(value).map_err(error)?;
                    }
                    "profile" => {
                        let parsed = parse_toml_string(value).map_err(error)?;
                        cfg.profile = Profile::parse(&parsed).ok_or_else(|| {
                            error(format!(
                                "invalid profile `{parsed}`: expected `debug` or `release`"
                            ))
                        })?;
                    }
                    other => {
                        return Err(error(format!("unknown key `{other}` in [package]")));
                    }
                }
            }
            "dependencies" => {
                if !is_valid_package_name(key) {
                    return Err(error(format!("invalid dependency name `{key}`")));
                }
                let version = parse_toml_string(value).map_err(error)?;
                if version.trim().is_empty() {
                    return Err(error(format!("dependency `{key}` has an empty version")));
                }
                if cfg.dependencies.insert(key.to_string(), version).is_some() {
                    return Err(error(format!("duplicate dependency `{key}`")));
                }
            }
            "" => {
                return Err(error(String::from("key-value pair outside of a section")));
            }
            _ => unreachable!(),
        }
    }

    if !name_seen {
        return Err(format!(
            "{source}: missing required key `name` in [package]"
        ));
    }

    Ok(cfg)
}

impl Config {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            version: String::from("0.1.0"),
            standard: String::from("C++17"),
            cmake: false,
            profile: Profile::Debug,
            dependencies: BTreeMap::new(),
        }
    }

    fn to_toml(&self) -> String {
        let mut out = format!(
            "[package]\nname = \"{}\"\nversion = \"{}\"\nstandard = \"{}\"\ncmake = {}\nprofile = \"{}\"\n\n[dependencies]\n",
            escape_toml_string(&self.name),
            escape_toml_string(&self.version),
            escape_toml_string(&self.standard),
            self.cmake,
            self.profile.dir_name(),
        );

        for (dep, version) in &self.dependencies {
            out.push_str(&format!("{dep} = \"{}\"\n", escape_toml_string(version)));
        }

        out
    }

    fn load(path: &Path) -> Result<Self, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("could not read `{}`: {e}", path.display()))?;
        parse_manifest(&content, &path.display().to_string())
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 {
        check_args(&args);
    } else {
        print_help();
    }
}

fn check_args(args: &[String]) {
    match args[1].as_str() {
        "--version" | "-V" => print_version(),
        "--list" => print_list(),
        "--help" | "-h" => print_help(),
        "help" => {
            if let Some(command_name) = args.get(2) {
                match find_command(command_name) {
                    Some(cmd) => print_command_help(cmd),
                    None => {
                        eprintln!(
                            "error: no such command: `{command_name}`\n\nFor more information, try '--help'."
                        );
                        process::exit(1);
                    }
                }
            } else {
                print_help();
            }
        }
        "build" | "b" => {
            let profile = parse_build_profile(&args[2..]);
            let _ = build(profile);
        }
        "check" | "c" => check(),
        "clean" => clean(), // NEW
        "run" | "r" => {
            let (profile, program_args) = parse_run_args(&args[2..]);
            run(profile, &program_args);
        }
        "test" | "t" => test(),
        "init" => init(&args[2..]),
        "add" => add(),
        "remove" => remove(),
        "doc" | "d" => doc(),
        "fmt" => fmt(),
        "search" => search(),
        "install" => install(),
        "uninstall" => uninstall(),
        "new" => new_command(&args[2..]),
        unknown => {
            eprintln!("error: no such command: `{unknown}`\n\nFor more information, try '--help'.");
            process::exit(1);
        }
    }
}

fn merge_profile(current: Option<Profile>, new: Profile) -> Profile {
    if current.is_some_and(|previous| previous != new) {
        eprintln!("error: `--debug` and `--release` cannot be used together");
        process::exit(1);
    }
    new
}

fn parse_build_profile(args: &[String]) -> Option<Profile> {
    let mut profile = None;

    for arg in args {
        match arg.as_str() {
            "--release" | "-r" => {
                profile = Some(merge_profile(profile, Profile::Release));
            }
            "--debug" => {
                profile = Some(merge_profile(profile, Profile::Debug));
            }
            other if other.starts_with('-') => {
                eprintln!(
                    "error: unexpected option `{other}` for `build`\n\nUsage: cxxpm build [--release|--debug]"
                );
                process::exit(1);
            }
            other => {
                eprintln!(
                    "error: unexpected argument `{other}` for `build`\n\nUsage: cxxpm build [--release|--debug]"
                );
                process::exit(1);
            }
        }
    }

    profile
}

fn parse_run_args(args: &[String]) -> (Option<Profile>, Vec<String>) {
    let mut profile = None;
    let mut program_args = Vec::new();
    let mut index = 0;

    while index < args.len() {
        let arg = &args[index];
        match arg.as_str() {
            "--" => {
                program_args.extend_from_slice(&args[index + 1..]);
                break;
            }
            "--release" | "-r" => {
                profile = Some(merge_profile(profile, Profile::Release));
            }
            "--debug" => {
                profile = Some(merge_profile(profile, Profile::Debug));
            }
            other if other.starts_with('-') => {
                eprintln!(
                    "error: unexpected option `{other}` for `run`\n\nTo pass arguments to the program, use: cxxpm run -- {other}"
                );
                process::exit(1);
            }
            _ => {
                // Поддерживаем и `cxxpm run arg1 arg2` без разделителя `--`.
                program_args.extend_from_slice(&args[index..]);
                break;
            }
        }

        index += 1;
    }

    (profile, program_args)
}

fn print_help() {
    println!(
        "C++ package manager

Usage: cxxpm [OPTIONS] [COMMAND]

Options:
      --list     List available commands
  -h, --help     Print help
  -V, --version  Print version

Commands:"
    );
    print_command_table();
    println!("\nSee 'cxxpm help <command>' for more information on a specific command.");
}

fn print_command_help(cmd: &CommandSpec) {
    println!("{}", cmd.about);
    println!("\nUsage: {}", cmd.usage);
    if !cmd.aliases.is_empty() {
        println!("Aliases: {}", cmd.aliases.join(", "));
    }
    if cmd.status == CommandStatus::Todo {
        println!("Status: TODO (not implemented yet)");
    }
}

fn print_version() {
    println!("cxxpm {VERSION}");
}

fn print_list() {
    println!("Available commands:");
    print_command_table();
}

fn is_valid_package_name(name: &str) -> bool {
    let mut chars = name.chars();

    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() || first == '_' => {
            chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        }
        _ => false,
    }
}

fn is_cmake_installed() -> bool {
    Command::new("cmake")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn print_cmake_install_hint() {
    eprintln!("error: this project requires CMake, but `cmake` was not found in PATH.\n");
    eprintln!("Please install CMake and try again:");
    eprintln!("  Debian/Ubuntu:  sudo apt install cmake");
    eprintln!("  Fedora:         sudo dnf install cmake");
    eprintln!("  Arch:           sudo pacman -S cmake");
    eprintln!("  macOS:          brew install cmake");
    eprintln!("  Windows:        winget install Kitware.CMake");
}

fn cmake_lists_template(config: &Config) -> String {
    let std_num = config
        .standard
        .trim_start_matches("C++")
        .trim_start_matches("c++");
    let std_num = if !std_num.is_empty() && std_num.chars().all(|c| c.is_ascii_digit()) {
        std_num
    } else {
        "17"
    };

    format!(
        r#"cmake_minimum_required(VERSION 3.14)
project({name} VERSION {version} LANGUAGES CXX)

set(CMAKE_CXX_STANDARD {std_num})
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

file(GLOB_RECURSE SOURCES CONFIGURE_DEPENDS "src/*.cpp")
add_executable({name} ${{SOURCES}})
target_include_directories({name} PRIVATE include)

# <CXXPM_DEPENDENCIES_START>
# <CXXPM_DEPENDENCIES_END>
"#,
        name = config.name,
        version = config.version,
        std_num = std_num,
    )
}

fn parse_cmake_lists(cmake_path: &Path, config: &mut Config) {
    let Ok(content) = fs::read_to_string(cmake_path) else {
        return;
    };

    let normalized = content.replace('\r', "");
    let mut statements = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;

    for raw_line in normalized.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        for ch in line.chars() {
            if ch == '(' {
                depth += 1;
            } else if ch == ')' {
                depth = depth.saturating_sub(1);
            }
            current.push(ch);
        }
        current.push(' ');
        if depth == 0 {
            statements.push(current.trim().to_string());
            current.clear();
        }
    }

    for stmt in statements {
        let lower = stmt.to_ascii_lowercase();

        if lower.starts_with("project(") && stmt.ends_with(')') {
            let inner = &stmt[8..stmt.len() - 1];
            let tokens: Vec<&str> = inner.split_whitespace().collect();
            if let Some(&proj_name) = tokens.first() {
                let clean_name = proj_name.trim_matches('"');
                if is_valid_package_name(clean_name) {
                    config.name = clean_name.to_string();
                }
            }
            for (i, token) in tokens.iter().enumerate() {
                if !token.eq_ignore_ascii_case("VERSION") {
                    continue;
                }
                if let Some(&ver) = tokens.get(i + 1) {
                    config.version = ver.trim_matches('"').to_string();
                }
            }
        }

        if lower.starts_with("set(") && stmt.ends_with(')') {
            let inner = &stmt[4..stmt.len() - 1];
            let tokens: Vec<&str> = inner.split_whitespace().collect();
            if tokens.len() >= 2 && tokens[0] == "CMAKE_CXX_STANDARD" {
                let std_num = tokens[1].trim_matches('"');
                if std_num.chars().all(|c| c.is_ascii_digit()) {
                    config.standard = format!("C++{std_num}");
                }
            }
        }

        if lower.contains("cxx_std_") {
            for token in stmt.split(|c: char| c.is_whitespace() || c == '(' || c == ')') {
                if let Some(num) = token
                    .strip_prefix("cxx_std_")
                    .filter(|num| num.chars().all(|c| c.is_ascii_digit()))
                {
                    config.standard = format!("C++{num}");
                }
            }
        }

        if lower.starts_with("find_package(") && stmt.ends_with(')') {
            let inner = &stmt[13..stmt.len() - 1];
            let tokens: Vec<&str> = inner.split_whitespace().collect();
            if let Some(&pkg) = tokens.first() {
                let pkg_name = pkg.trim_matches('"');
                let mut version = String::from("*");
                if let Some(&second) = tokens.get(1) {
                    let clean_second = second.trim_matches('"');
                    if clean_second.starts_with(|c: char| c.is_ascii_digit()) {
                        version = clean_second.to_string();
                    }
                }
                config.dependencies.insert(pkg_name.to_string(), version);
            }
        }
    }
}

fn scaffold_project(project_path: &Path, config: &Config, overwrite_sources: bool) {
    for folder in ["src", "include"] {
        let dir = project_path.join(folder);
        if let Err(e) = fs::create_dir_all(&dir) {
            eprintln!("error: failed to create directory `{}`: {e}", dir.display());
            process::exit(1);
        }
    }

    let main_cpp = r#"#include <iostream>
#include "main.hpp"

int main() {
    std::cout << "Hello, world!" << std::endl;
    return 0;
}
"#;

    let main_hpp = "#pragma once\n";

    let source_files = [
        (project_path.join("src").join("main.cpp"), main_cpp),
        (project_path.join("include").join("main.hpp"), main_hpp),
    ];

    for (file_path, content) in source_files {
        if !overwrite_sources && file_path.exists() {
            continue;
        }
        if let Err(e) = fs::write(&file_path, content) {
            eprintln!(
                "error: failed to create file `{}`: {e}",
                file_path.display()
            );
            process::exit(1);
        }
    }
    let toml_path = project_path.join("cxxpm.toml");
    if let Err(e) = fs::write(&toml_path, config.to_toml()) {
        eprintln!("error: failed to create file {}: {e}", toml_path.display());
        process::exit(1);
    }

    if config.cmake {
        let cmake_path = project_path.join("CMakeLists.txt");
        if cmake_path.exists() {
            return;
        }
        if let Err(e) = fs::write(&cmake_path, cmake_lists_template(config)) {
            eprintln!(
                "error: failed to create file `{}`: {e}",
                cmake_path.display()
            );
            process::exit(1);
        }
    }
}

fn new_command(args: &[String]) {
    let mut cmake = false;
    let mut path: Option<&str> = None;

    for arg in args {
        match arg.as_str() {
            "--cmake" => cmake = true,
            other if other.starts_with('-') => {
                eprintln!(
                    "error: unknown option `{other}` for `new`\n\nUsage: cxxpm new [--cmake] <PATH>"
                );
                process::exit(1);
            }
            other => {
                if path.replace(other).is_some() {
                    eprintln!("error: unexpected argument `{other}` for `new`");
                    process::exit(1);
                }
            }
        }
    }

    let Some(path) = path else {
        eprintln!("Usage: cxxpm new [--cmake] <PATH>\n\nFor more information, try '--help'.");
        process::exit(1);
    };

    new(path, cmake);
}

fn new(path: &str, cmake: bool) {
    let project_path = Path::new(path);
    let package_name = match project_path.file_name().and_then(|s| s.to_str()) {
        Some(name) if is_valid_package_name(name) => name,
        _ => {
            eprintln!(
                "error: invalid package name in `{path}`: use only ASCII letters, digits, `_`, `-`, and do not start with a digit"
            );
            process::exit(1);
        }
    };
    if project_path.exists() {
        eprintln!("error: destination `{path}` already exists");
        process::exit(1);
    }
    let mut config = Config::new(package_name);
    config.cmake = cmake;
    scaffold_project(project_path, &config, true);
    println!("Created package `{path}`");
}

fn init(args: &[String]) {
    let mut force_cmake = false;
    for arg in args {
        match arg.as_str() {
            "--cmake" => force_cmake = true,
            other => {
                eprintln!(
                    "error: unknown argument `{other}` for `init`\n\nUsage: cxxpm init [--cmake]"
                );
                process::exit(1);
            }
        }
    }

    let project_path = match env::current_dir() {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!("error: failed to get current directory: {e}");
            process::exit(1);
        }
    };
    let display_path = project_path.display();
    if project_path.join("cxxpm.toml").exists() {
        eprintln!("error: `cxxpm.toml` already exists in `{}`", display_path);
        process::exit(1);
    }
    let default_name = match project_path.file_name().and_then(|s| s.to_str()) {
        Some(name) if is_valid_package_name(name) => name,
        _ => {
            eprintln!(
                "error: invalid package name in `{}`: use only ASCII letters, digits, `_`, `-`, and do not start with a digit",
                display_path
            );
            process::exit(1);
        }
    };
    let mut config = Config::new(default_name);

    let cmake_file = project_path.join("CMakeLists.txt");
    if cmake_file.exists() {
        println!("Detected CMakeLists.txt, importing settings...");
        parse_cmake_lists(&cmake_file, &mut config);
        config.cmake = true; // Включаем флаг, если нашли CMake
    } else if force_cmake {
        config.cmake = true;
    } else if is_cmake_installed() {
        println!("Note: CMake is installed, but no CMakeLists.txt found.");
    }

    scaffold_project(&project_path, &config, false);
    println!(
        "Initialized package `{}` in `{}`",
        config.name, display_path
    );
}

fn load_manifest() -> Config {
    match Config::load(Path::new("cxxpm.toml")) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("error: {e}");
            process::exit(1);
        }
    }
}

fn build(profile_override: Option<Profile>) -> PathBuf {
    let mut config = load_manifest();
    let profile = profile_override.unwrap_or(config.profile);
    let cmake_lists = Path::new("CMakeLists.txt");

    // Если в репозитории есть CMakeLists.txt, собираем через CMake,
    // независимо от значения `cmake` в cxxpm.toml.
    if cmake_lists.is_file() {
        parse_cmake_lists(cmake_lists, &mut config);
        return build_with_cmake(&config, profile);
    }

    if config.cmake {
        eprintln!("error: `cmake = true` is set in cxxpm.toml, but CMakeLists.txt was not found.");
        eprintln!(
            "Create CMakeLists.txt (for example, run `cxxpm init --cmake`) or set `cmake = false`."
        );
        process::exit(1);
    }

    let src_dir = Path::new("src");
    if !src_dir.is_dir() {
        eprintln!("error: could not find `src` directory. Make sure you are in the project root.");
        process::exit(1);
    }

    let mut cpp_files = Vec::new();
    collect_cpp_files(src_dir, &mut cpp_files);

    if cpp_files.is_empty() {
        eprintln!("error: no `.cpp` files found in `src/`");
        process::exit(1);
    }

    let build_dir = Path::new("build").join(profile.dir_name());
    if let Err(e) = fs::create_dir_all(&build_dir) {
        eprintln!(
            "error: failed to create directory `{}`: {e}",
            build_dir.display()
        );
        process::exit(1);
    }

    let output_bin = build_dir
        .join(&config.name)
        .with_extension(env::consts::EXE_EXTENSION);

    let (compiler, kind) = detect_compiler();

    println!(
        "Compiling {} v{} ({}) with {}...",
        config.name,
        config.version,
        profile.dir_name(),
        compiler
    );

    let mut cmd = Command::new(&compiler);

    match kind {
        CompilerKind::GnuLike => {
            let std_flag = format!("-std={}", config.standard.to_lowercase());

            cmd.args(&cpp_files)
                .arg(&std_flag)
                .arg("-Wall")
                .arg("-Wextra");

            match profile {
                Profile::Debug => {
                    cmd.arg("-g").arg("-O0");
                }
                Profile::Release => {
                    cmd.arg("-O3").arg("-DNDEBUG");
                }
            }

            cmd.arg("-o").arg(&output_bin);

            if Path::new("include").is_dir() {
                cmd.arg("-Iinclude");
            }
        }
        CompilerKind::Msvc => {
            let obj_dir = build_dir.join("obj");
            if let Err(e) = fs::create_dir_all(&obj_dir) {
                eprintln!(
                    "error: failed to create directory `{}`: {e}",
                    obj_dir.display()
                );
                process::exit(1);
            }

            let mut obj_prefix = obj_dir.display().to_string();
            if !obj_prefix.ends_with('\\') && !obj_prefix.ends_with('/') {
                obj_prefix.push(std::path::MAIN_SEPARATOR);
            }

            cmd.arg("/nologo")
                .arg("/EHsc")
                .arg("/W4")
                .arg(msvc_standard_flag(&config.standard))
                .arg(format!("/Fo{obj_prefix}"));

            match profile {
                Profile::Debug => {
                    cmd.arg("/Zi").arg("/Od");
                }
                Profile::Release => {
                    cmd.arg("/O2").arg("/DNDEBUG");
                }
            }

            if Path::new("include").is_dir() {
                cmd.arg("/Iinclude");
            }

            cmd.args(&cpp_files)
                .arg(format!("/Fe{}", output_bin.display()));
        }
    }

    let status = cmd.status();

    match status {
        Ok(s) if s.success() => {
            println!("Finished building `{}`", output_bin.display());
            output_bin
        }
        Ok(s) => {
            eprintln!("error: compilation failed");
            process::exit(s.code().unwrap_or(1));
        }
        Err(e) => {
            eprintln!("error: failed to execute `{compiler}`: {e}");
            process::exit(1);
        }
    }
}

fn build_with_cmake(config: &Config, profile: Profile) -> PathBuf {
    if !is_cmake_installed() {
        print_cmake_install_hint();
        process::exit(1);
    }

    let build_dir = Path::new("build").join(profile.dir_name());
    if let Err(e) = fs::create_dir_all(&build_dir) {
        eprintln!(
            "error: failed to create directory `{}`: {e}",
            build_dir.display()
        );
        process::exit(1);
    }

    println!(
        "Configuring CMake for {} v{} ({})...",
        config.name,
        config.version,
        profile.dir_name()
    );
    let status = Command::new("cmake")
        .arg("-S")
        .arg(".")
        .arg("-B")
        .arg(&build_dir)
        .arg(format!("-DCMAKE_BUILD_TYPE={}", profile.cmake_name()))
        .status();

    match status {
        Ok(s) if s.success() => {}
        Ok(s) => {
            eprintln!("error: CMake configuration failed");
            process::exit(exit_code(s));
        }
        Err(e) => {
            eprintln!("error: failed to execute `cmake`: {e}");
            process::exit(1);
        }
    }

    println!("Building with CMake ({})...", profile.dir_name());
    let status = Command::new("cmake")
        .arg("--build")
        .arg(&build_dir)
        .arg("--config")
        .arg(profile.cmake_name())
        .arg("--parallel")
        .status();

    match status {
        Ok(s) if s.success() => {}
        Ok(s) => {
            eprintln!("error: CMake build failed");
            process::exit(exit_code(s));
        }
        Err(e) => {
            eprintln!("error: failed to execute `cmake`: {e}");
            process::exit(1);
        }
    }

    let output_bin = find_cmake_binary(config, &build_dir);
    println!("Finished building `{}`", output_bin.display());
    output_bin
}

fn find_cmake_binary(config: &Config, build_dir: &Path) -> PathBuf {
    let file_name = Path::new(&config.name)
        .with_extension(env::consts::EXE_EXTENSION)
        .file_name()
        .map(|name| name.to_os_string())
        .unwrap_or_else(|| config.name.clone().into());

    let candidates = [
        build_dir.join(&file_name),
        build_dir.join("Debug").join(&file_name),
        build_dir.join("Release").join(&file_name),
        build_dir.join("RelWithDebInfo").join(&file_name),
        build_dir.join("MinSizeRel").join(&file_name),
        build_dir.join("bin").join(&file_name),
    ];

    for candidate in candidates {
        if candidate.is_file() {
            return candidate;
        }
    }

    if let Some(found) = find_file_recursively(build_dir, &file_name) {
        return found;
    }

    eprintln!(
        "error: built executable `{}` was not found in `build/`",
        file_name.to_string_lossy()
    );
    process::exit(1);
}

fn find_file_recursively(dir: &Path, file_name: &OsStr) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name() == Some(OsStr::new("CMakeFiles")) {
                continue;
            }
            if let Some(found) = find_file_recursively(&path, file_name) {
                return Some(found);
            }
        } else if path.file_name() == Some(file_name) {
            return Some(path);
        }
    }
    None
}

fn collect_cpp_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("error: failed to read directory `{}`: {e}", dir.display());
            process::exit(1);
        }
    };

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                eprintln!("error: failed to read directory entry: {e}");
                process::exit(1);
            }
        };

        let path = entry.path();
        if path.is_dir() {
            collect_cpp_files(&path, files);
        } else if path.extension().and_then(|s| s.to_str()) == Some("cpp") {
            files.push(path);
        }
    }
}

fn clean() {
    let build_dir = Path::new("build");
    if build_dir.exists() {
        if let Err(e) = fs::remove_dir_all(build_dir) {
            eprintln!("error: failed to remove build directory: {e}");
            process::exit(1);
        }
        println!("Removed `build` directory");
    } else {
        println!("Nothing to clean");
    }
}

fn run(profile: Option<Profile>, extra_args: &[String]) {
    // Как в `cargo run`: сначала собираем проект, затем запускаем бинарник.
    let output_bin = build(profile);

    let mut cmd = Command::new(&output_bin);
    cmd.args(extra_args);

    println!("Running `{}`...", output_bin.display());
    let status = cmd.status();

    match status {
        Ok(s) => {
            // Пробрасываем код выхода запущенной программы
            process::exit(exit_code(s));
        }
        Err(e) => {
            eprintln!("error: failed to execute binary: {e}");
            process::exit(1);
        }
    }
}

fn exit_code(status: process::ExitStatus) -> i32 {
    if let Some(code) = status.code() {
        return code;
    }

    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return 128 + signal;
        }
    }

    1
}

fn not_implemented(command: &str) -> ! {
    eprintln!("error: `cxxpm {command}` is not implemented yet");
    process::exit(1);
}

// TODO: implement these commands
fn test() {
    not_implemented("test");
}
fn check() {
    not_implemented("check");
}
fn fmt() {
    not_implemented("fmt");
}
fn doc() {
    not_implemented("doc");
}
fn search() {
    not_implemented("search");
}
fn install() {
    not_implemented("install");
}
fn uninstall() {
    not_implemented("uninstall");
}
fn add() {
    not_implemented("add");
}
fn remove() {
    not_implemented("remove");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_manifest_with_comments_and_escapes() {
        let content = "\u{FEFF}[package]\n\
name = \"my_app\" # comment\n\
version = \"1.0.0#meta\"\n\
standard = \"c++20\"\n\
cmake = true\n\
profile = \"release\"\n\
\n\
[dependencies]\n\
fmt = \"10.2.1\" # trailing comment\n";

        let cfg = parse_manifest(content, "cxxpm.toml").unwrap();
        assert_eq!(cfg.name, "my_app");
        assert_eq!(cfg.version, "1.0.0#meta");
        assert_eq!(cfg.standard, "C++20");
        assert!(cfg.cmake);
        assert_eq!(cfg.profile, Profile::Release);
        assert_eq!(
            cfg.dependencies.get("fmt").map(String::as_str),
            Some("10.2.1")
        );
    }

    #[test]
    fn defaults_profile_to_debug() {
        let content = "[package]\nname = \"app\"\n";
        let cfg = parse_manifest(content, "cxxpm.toml").unwrap();
        assert_eq!(cfg.profile, Profile::Debug);
    }

    #[test]
    fn rejects_missing_name() {
        let error = parse_manifest("[package]\nversion = \"1.0.0\"\n", "cxxpm.toml").unwrap_err();
        assert!(error.contains("missing required key `name`"), "{error}");
    }

    #[test]
    fn rejects_unknown_key_with_line_number() {
        let content = "[package]\nname = \"app\"\nunknown = \"x\"\n";
        let error = parse_manifest(content, "cxxpm.toml").unwrap_err();
        assert!(error.contains("cxxpm.toml:3:"), "{error}");
        assert!(error.contains("unknown key `unknown`"), "{error}");
    }

    #[test]
    fn rejects_invalid_profile() {
        let content = "[package]\nname = \"app\"\nprofile = \"fast\"\n";
        let error = parse_manifest(content, "cxxpm.toml").unwrap_err();
        assert!(error.contains("invalid profile `fast`"), "{error}");
    }

    #[test]
    fn rejects_quoted_bool() {
        let content = "[package]\nname = \"app\"\ncmake = \"true\"\n";
        let error = parse_manifest(content, "cxxpm.toml").unwrap_err();
        assert!(error.contains("expected `true` or `false`"), "{error}");
    }

    #[test]
    fn rejects_duplicate_key() {
        let content = "[package]\nname = \"app\"\nname = \"other\"\n";
        let error = parse_manifest(content, "cxxpm.toml").unwrap_err();
        assert!(error.contains("duplicate key `name`"), "{error}");
    }

    #[test]
    fn rejects_unterminated_string() {
        let content = "[package]\nname = \"app\n";
        let error = parse_manifest(content, "cxxpm.toml").unwrap_err();
        assert!(error.contains("unterminated string"), "{error}");
    }

    #[test]
    fn detects_compiler_kind() {
        assert_eq!(compiler_kind("g++"), CompilerKind::GnuLike);
        assert_eq!(compiler_kind("/usr/bin/clang++"), CompilerKind::GnuLike);
        assert_eq!(compiler_kind("cl"), CompilerKind::Msvc);
        assert_eq!(
            compiler_kind(r"C:\Program Files\MSVC\bin\cl.exe"),
            CompilerKind::Msvc
        );
        assert_eq!(compiler_kind("clang-cl"), CompilerKind::Msvc);
    }

    #[test]
    fn maps_msvc_standard_flags() {
        assert_eq!(msvc_standard_flag("C++14"), "/std:c++14");
        assert_eq!(msvc_standard_flag("C++17"), "/std:c++17");
        assert_eq!(msvc_standard_flag("C++20"), "/std:c++20");
        assert_eq!(msvc_standard_flag("C++23"), "/std:c++latest");
    }

    #[test]
    fn roundtrips_escaped_values() {
        let mut cfg = Config::new("my_app");
        cfg.version = String::from("1.0.0\"x\\y");
        cfg.profile = Profile::Release;
        cfg.dependencies
            .insert(String::from("some_lib"), String::from("^2.0"));

        let serialized = cfg.to_toml();
        let parsed = parse_manifest(&serialized, "cxxpm.toml").unwrap();

        assert_eq!(parsed.name, cfg.name);
        assert_eq!(parsed.version, cfg.version);
        assert_eq!(parsed.profile, Profile::Release);
        assert_eq!(
            parsed.dependencies.get("some_lib").map(String::as_str),
            Some("^2.0")
        );
    }
}
