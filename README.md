# XEntry

*A lightweight CLI tool to manage desktop application visibility on Linux, using the XDG Desktop Entry standard.*

[![GitHub License](https://img.shields.io/github/license/mahdirra/xentry)](LICENSE)
[![Crates.io Version](https://img.shields.io/crates/v/xentry)](https://crates.io/crates/xentry)
[![Crates.io Total Downloads](https://img.shields.io/crates/d/xentry)](https://crates.io/crates/xentry)


## Installation

#### Using Cargo
```bash
cargo install xentry
```

#### From Source

1. Clone this repository.
2. Open the project directory.
3. Install using Cargo:

   ```bash
   cargo install --path .
   ```

Make sure `~/.cargo/bin` is included in your `PATH`.

## Usage

List visible applications:

```bash
xentry list
```

Include hidden applications:

```bash
xentry list -a
```

Hide an application:

```bash
xentry hide firefox.desktop
```

Show an application:

```bash
xentry show firefox.desktop
```

Display help:

```bash
xentry --help
```

Display version:

```bash
xentry --version
```

## Notes

- Root privileges are not required.
- Original system `.desktop` files are left untouched.
- Hidden application entries are stored in the user's local applications directory.
- **XEntry** follows the **XDG** Base Directory Specification when locating desktop entries.
