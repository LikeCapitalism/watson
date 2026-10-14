# watson

Check whether a username exists across a range of websites.

## Install

### One-liner

macOS / Linux:

```
curl -fsSL https://codeberg.org/LikeCapitalism/watson/raw/branch/master/scripts/get.sh | sh
```

Windows (PowerShell):

```
iwr -useb https://codeberg.org/LikeCapitalism/watson/raw/branch/master/scripts/get.ps1 | iex
```

### From a local clone

```
git clone https://codeberg.org/LikeCapitalism/watson.git
cd watson
./scripts/install.sh        # macOS / Linux
./scripts/install.ps1       # Windows (PowerShell)
```

### Manually with cargo

```
cargo build --release
```

The binary is at `target/release/watson`.

## Usage

```
watson <USERNAME>...
```

Check one username:

```
watson johndoe
```

Check several at once:

```
watson johndoe janedoe
```

### Options

| Flag | Description | Default |
|---|---|---|
| `--all` | Show every result, including sites where the username was not found | off |
| `--json` | Print results as JSON instead of plain text | off |
| `--timeout <seconds>` | Per-request timeout | 10 |
| `--concurrency <n>` | How many sites to check at once | 30 |
| `--sites-file <path>` | Use a custom site list instead of the built-in one | — |
| `-h`, `--help` | Show help | — |

### Output

By default, only sites where the username looks found or uncertain are shown:

```
johndoe
  [+] GitHub https://github.com/johndoe
  [?] GitLab https://gitlab.com/johndoe
```

- `[+]` found
- `[-]` not found (hidden unless `--all` is passed)
- `[?]` uncertain
- `[!]` network error

### JSON output

```
watson johndoe --json
```

Prints a JSON array with one entry per username, each containing the per-site results.

## Custom site list

Pass `--sites-file` with a path to a JSON file in the same shape as the built-in one to check a different or extended set of sites.

## License

MIT
