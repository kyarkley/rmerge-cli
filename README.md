# rmerge-cli

`rmerge` reads numeric ranges and prints the merged set. It handles inclusive pairs such as `8000-8010`, single values, comments, and multiple tokens per line. Output is sorted and keeps gaps intact.

## Quick start

```sh
git clone https://github.com/kyarkley/rmerge-cli
cd rmerge-cli
cat > ranges.txt <<'EOF'
# ssh port blocks
22
20-25
443
8000-8005
8004-8010
9000
EOF
cargo run --quiet -- --in ranges.txt
```

```text
20-25
443
8000-8010
9000
```

## Input format

- One range per token: `80`, `80-90`.
- The hyphen is inclusive; `80-80` is accepted as `80`.
- `#` starts a comment through the end of the line.
- Blank lines are ignored.
- Multiple tokens can share a line.
- Ranges may arrive unsorted.
- Values are unsigned 64-bit integers.

## Behavior

Ranges are sorted by start, then end. Overlapping and touching ranges are coalesced, so `20-25` and `26-30` become `20-30`. A gap of at least one missing value is preserved; `20-25` and `27-30` stay separate.

Input is read from standard input unless `--in` is supplied.

## CLI

```text
rmerge [--in PATH]
```

| Flag | Meaning |
| --- | --- |
| `--in PATH` | Read from `PATH` instead of standard input |
| `-h`, `--help` | Print usage |

Exit status is `0` on success and `1` on read, parse, or argument errors. Parse errors include the line number.

## Project layout

```text
src/lib.rs      parser and merge pass
src/main.rs     argument handling and file I/O
tests/merge.rs  integration-style unit tests
```

## Development

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets
```

The parser and merge pass live in `src/lib.rs`; the CLI wrapper is `src/main.rs`. Tests cover inclusive ranges, comments, malformed lines, overlap, adjacency, and gaps.

## Limits

This is a small std-only utility. It does not stream output before EOF, resolve hostnames, or understand ssh config syntax beyond ordinary range tokens. Use it on files that fit comfortably in memory.
