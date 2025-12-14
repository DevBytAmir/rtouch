# rtouch

![License](https://img.shields.io/badge/license-MIT-388E3C?style=for-the-badge)

A Rust implementation of the Unix `touch` command for creating files and updating their timestamps.

## Features

- Create files or update existing ones

## Installation

Build and install it from source:

```bash
git clone https://github.com/DevBytAmir/rtouch
cd rtouch
cargo install --path .
```

## Usage

```bash
# Create or update a file
rtouch file.txt

# Multiple files
rtouch file1.txt file2.txt file3.txt

# Don't create new files
rtouch -c existing.txt
```

### Flags

| Flag | Description |
|------|-------------|
| `-c, --no-create` | Don't create new files |

## License

This project is licensed under the **MIT License**. See the [LICENSE](LICENSE) file for details.
