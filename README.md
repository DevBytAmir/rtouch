# rtouch

![GitHub release](https://img.shields.io/github/v/release/DevBytAmir/rtouch?style=for-the-badge&color=FF8C00)
![CI](https://img.shields.io/github/actions/workflow/status/DevBytAmir/rtouch/ci.yml?style=for-the-badge&color=455A64&label=CI)
![Platform](https://img.shields.io/badge/platform-cross--platform-455A64?style=for-the-badge)
![License](https://img.shields.io/badge/license-MIT-388E3C?style=for-the-badge)

A Rust implementation of the Unix `touch` command for creating files and updating their timestamps.

<img src="docs/demo.gif" alt="rtouch creating a file, setting a date, changing only the access time, copying times from another file, and skipping a missing file with -c" width="800">

## Features

- Create files or update existing ones
- Set timestamps to a specific date and time
- Copy timestamps from a reference file
- Update access time or modification time independently
- Cross-platform support

## Installation

Pre-built packages for Windows, macOS, and Linux are available on the
[Releases](https://github.com/DevBytAmir/rtouch/releases) page.

Alternatively, you can build from source:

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

# Copy timestamps from a reference file
rtouch -r template.txt new.txt

# Set a specific date and time
rtouch -d "2024-12-25 12:00:00" file.txt
```

### Flags

| Flag | Description |
|------|-------------|
| `-c, --no-create` | Don't create new files |
| `-a` | Update access time only |
| `-m` | Update modification time only |
| `-r, --reference FILE` | Copy timestamps from FILE |
| `-d, --date STRING` | Use specified date/time |

## Date formats

The `--date` option accepts the following formats:

- `YYYY-MM-DD HH:MM:SS`, read as local time, like `touch -d`
- RFC 3339 / ISO 8601 (e.g. `2024-12-25T12:00:00Z`), which carries its own offset

Dates earlier than `1970-01-01` are not supported.

## License

This project is licensed under the **MIT License**.  
See the [LICENSE](LICENSE) file for details.
