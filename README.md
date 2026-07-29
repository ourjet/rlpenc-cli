# rlpenc-cli

A small RLP (Recursive Length Prefix) encoder I wrote while learning how
Ethereum packs nested byte arrays into bytes. You pass hex strings and lists,
it prints the encoded result as hex.

## What it does

- Encodes a single byte below `0x80` as that byte, with no prefix.
- Encodes short strings and lists with the usual `0x80` / `0xc0` offsets.
- Handles payloads longer than 55 bytes with the length-of-length form.
- Reads nested input like `(0x01,0x02),0x03` and keeps the nesting.
- Prints lowercase hex with a `0x` prefix; `--upper` uppercases the digits.

## Usage

```sh
cargo run -- 0x01,0x02,0x03
# 0xc3010203

cargo run -- (0x636174,0x646f67),0x00
# 0xcac88363617483646f6700
```

The grammar is small:

- `0x` plus an even number of hex digits is one byte string.
- `0x` alone is the empty string, encoded as `0x80`.
- `( ... )` groups items into a list; `()` is the empty list, `0xc0`.
- Top-level commas join items into a list; one lone item stays a string.

## Edge cases and caveats

- Odd-length hex is rejected instead of padded, so typos surface early.
- Whitespace between tokens is skipped; whitespace inside a token is not.
- Exit code `1` means the expression did not parse; `2` means bad arguments.
- Encoder only for now: no decoder, no streaming input, no file mode.

## Tests

```sh
cargo test
```

Inline unit tests in `src/lib.rs` cover the encoding rules; the files under
`tests/` run the binary end to end.

Source: https://github.com/ourjet/rlpenc-cli
