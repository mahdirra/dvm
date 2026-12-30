<h1 align="center">DVM</h1>
  
<p align="center">
  A simple Desktop Visibility Manager for Linux.
</p>

<p align="center">
  <img alt="GitHub License" src="https://img.shields.io/github/license/mahdirra/dvm">
</p>

## Installation

### Using Cargo

Install the latest release directly from GitHub:

  ```bash
  cargo install --git https://github.com/mahdirra/dvm.git --tag v0.1.0
  ```

### From Source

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
dvm list
```

Include hidden applications:

```bash
dvm list -a
```

Hide an application:

```bash
dvm hide firefox.desktop
```

Show an application:

```bash
dvm show firefox.desktop
```

Display help:

```bash
dvm --help
```

Display version:

```bash
dvm --version
```
