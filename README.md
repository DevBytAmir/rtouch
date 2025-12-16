# rtouch

![License](https://img.shields.io/badge/license-MIT-388E3C?style=for-the-badge)

A Rust implementation of the Unix `touch` command for creating files and updating their timestamps.

## Features

- Create files or update existing ones
- Update access time or modification time independently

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

# Update only access time
rtouch -a file.txt

# Update only modification time
rtouch -m file.txt
```

### Flags

| Flag | Description |
|------|-------------|
| `-c, --no-create` | Don't create new files |
| `-a` | Update access time only |
| `-m` | Update modification time only |

## License

This project is licensed under the **MIT License**. See the [LICENSE](LICENSE) file for details.
