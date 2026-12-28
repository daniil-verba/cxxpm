# cxxpm

A cross-platform C++ package manager and build tool written in Rust with **zero external crate dependencies**.

**Current version: 0.2.0**

## Features

- Scaffold C++ projects with `cxxpm new` or initialize existing directories with `cxxpm init`
- Native builds with `g++`/`CXX` and automatic CMake builds when `CMakeLists.txt` is present
- Debug and Release build profiles (`--debug`, `--release`)
- `cxxpm run` builds the project first and then runs the resulting binary (like `cargo run`)
- Optional CMake project generation with `cxxpm new --cmake` / `cxxpm init --cmake`
- CMake dependency check with installation hints when `cmake` is missing
- No runtime dependencies other than the C++ toolchain (and CMake for CMake projects)

## Requirements

- Rust 1.85+ (edition 2024) and Cargo to build `cxxpm`
- A C++ compiler (`g++` or a compiler set via the `CXX` environment variable)
- CMake 3.14+ when building a project that contains `CMakeLists.txt`

## Installation

### From source (Linux / macOS)

```bash
git clone https://github.com/daniil-verba/cpm.git
cd cpm
./install.sh
```

`install.sh` builds the release binary with Cargo and installs `cxxpm` to `/usr/local/bin`.
You can override the destination directory:

```bash
INSTALL_DIR="$HOME/.local/bin" ./install.sh
```

### Manual installation

```bash
cargo build --release
# Linux / macOS
cp target/release/cxxpm /usr/local/bin/cxxpm
```

On Windows, `cargo build --release` produces `target\release\cxxpm.exe`; copy it into a directory from your `PATH`, or run:

```powershell
cargo install --path .
```

### Uninstall

```bash
./uninstall.sh
# or
./install.sh --uninstall
```

## Usage

### Create a native project

```bash
cxxpm new my_app
cd my_app
cxxpm build
cxxpm run
```

### Create a CMake project

```bash
cxxpm new my_app --cmake
cd my_app
cxxpm build --release
cxxpm run --release
```

`cxxpm.toml` is still created in CMake projects: it stores package metadata and lets `cxxpm` work with the project, while `CMakeLists.txt` is used by CMake for compilation.

### Build and run profiles

```bash
cxxpm build              # use profile from cxxpm.toml (Debug by default)
cxxpm build --debug
cxxpm build --release    # or: cxxpm build -r

cxxpm run                # build with configured profile, then run
cxxpm run --release      # build Release, then run
cxxpm run -- --help      # pass arguments to the program
```

The default profile can be configured in `cxxpm.toml` with `profile = "debug"` or `profile = "release"`.
Command-line flags (`--debug` / `--release`) override the manifest value.

Build artifacts are placed in:

```
build/
├── debug/
└── release/
```

### Project structure

```
my_app/
├── cxxpm.toml
├── CMakeLists.txt        # only with --cmake or an existing CMake project
├── include/
│   └── main.hpp
└── src/
    └── main.cpp
```

### Example `cxxpm.toml`

```toml
[package]
name = "my_app"
version = "0.1.0"
standard = "C++17"
cmake = false
profile = "debug"

[dependencies]
```

If `CMakeLists.txt` exists in the project directory, `cxxpm build` always uses CMake, regardless of the `cmake` field in `cxxpm.toml`.

## Commands

| Command | Status | Description |
| --- | --- | --- |
| `build`, `b` | Implemented | Compile the current package (`--debug` / `--release`) |
| `run`, `r` | Implemented | Build and run the local binary |
| `clean` | Implemented | Remove the `build` directory |
| `new` | Implemented | Create a new cxxpm package (`--cmake` supported) |
| `init` | Implemented | Initialize a package in the current directory (`--cmake` supported) |
| `help` | Implemented | Show help for the CLI or a specific command |
| `--list` | Implemented | List available commands |
| `--version`, `-V` | Implemented | Print version |
| `check`, `c` | TODO | Analyze the package and report errors |
| `doc`, `d` | TODO | Build documentation |
| `add` | TODO | Add dependencies to the manifest |
| `remove` | TODO | Remove dependencies from the manifest |
| `test`, `t` | TODO | Run tests |
| `fmt` | TODO | Format sources |
| `search` | TODO | Search the registry for packages |
| `install` | TODO | Install a C++ binary |
| `uninstall` | TODO | Uninstall a C++ binary |

Commands marked TODO are listed in help with a `(TODO)` marker and currently exit with an error.

## License

MIT © [Daniil Verba](https://github.com/daniil-verba)
