# rlpenc

Tiny RLP encoder: feed it hex byte strings, get the Recursive Length Prefix encoding back as hex.

```console
$ rlpenc 0x01,0x02,0x03
0xc3010203

$ rlpenc '[0x636174,0x646f67]'
0xc88363617483646f67
```

## Quick start

```console
$ cargo build --release
$ ./target/release/rlpenc 0x80
0x8180
```

## Input format

Each argument is a comma separated expression:

- `0x` prefixed hex bytes with an even number of digits
- commas split items at the current level
- `[` and `]` group items into a nested list
- several top level items are treated as one list, so `0x01,0x02` and `[0x01,0x02]` agree
- a single item without brackets is encoded on its own

## Stdin and files

With no arguments the tool reads one expression per line from stdin. Blank lines and lines starting with `#` are skipped.

```console
$ printf '0x80\n[0x01,0x02]\n' | rlpenc
0x8180
0xc20102
```

`--file path` reads the same format from a file.

## Options

| flag | meaning |
| --- | --- |
| `-h`, `--help` | print usage and exit |
| `--file <path>` | read expressions from a file |

Exit codes: `0` on success, `1` on I/O failure, `2` on a parse error. Parse errors are reported per line and the remaining lines still run.

## How it works

`src/rlp.rs` holds the whole encoder. A single byte below `0x80` encodes as itself. Everything else gets a prefix byte, plus a big endian length header when the payload is longer than 55 bytes. Lists encode their concatenated payload the same way, using the list prefix range.

## Project layout

```
src/lib.rs      library root
src/rlp.rs      parser and encoder
src/main.rs     command line wrapper
tests/          encoder tests
```

## Development

```console
$ cargo test
$ cargo check --all-targets
```

The crate has no dependencies and builds on stable Rust.

## License

MIT, see LICENSE.
