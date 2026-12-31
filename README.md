# XEntry

*A lightweight CLI tool to manage desktop application visibility on Linux, using the XDG Desktop Entry standard.*

![GitHub License](https://img.shields.io/github/license/mahdirra/xentry)

## Installation

#### Using Cargo

Install version `v0.1.0` directly from GitHub:

  ```bash
  cargo install --git https://github.com/mahdirra/xentry.git --tag v0.1.0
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
