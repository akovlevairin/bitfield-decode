# bitfield-decode

Decode an unsigned integer into named bitfield slices. Fields are read from
the least significant bit upward, and each name may carry an explicit width.

## Quick start

cargo run --quiet -- 11 --fields a,b,c,d

Output:

```text
a            =    1  (0x1)
b            =    1  (0x1)
c            =    0  (0x0)
d            =    1  (0x1)
```

## Field spec

`--fields` takes a comma separated list. A bare name is one bit wide; append
`:n` to claim `n` bits:

```text
cargo run --quiet -- 0xAB --fields lo:4,hi:4 --format json
```

```json
{
    "lo": 11,
    "hi": 10
}
```

Values are parsed as decimal by default and also accept `0x` and `0b`
prefixes.

## Flags

| Flag | Value | Default | Meaning |
| --- | --- | --- | --- |
| `--fields` | spec | required | comma separated `name[:width]` list |
| `--format` | `plain`, `json` | `plain` | output shape |
| `-h`, `--help` | none | none | print usage |

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | fields decoded and printed |
| `1` | value does not fit the declared widths |
| `2` | bad arguments or an invalid field spec |

## Limits

Total declared width is capped at 64 bits, individual widths at 1 through 64.
Field names start with a letter and may contain letters, digits, `_` and `-`.

## Tests

```text
cargo test
```

Unit tests live inline in `src/fields.rs` and `src/decode.rs`.
