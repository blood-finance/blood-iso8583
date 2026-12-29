# `blood-iso8583`

> **Experimental / Pre-Alpha — Unaudited:** Built on pre-alpha `anomalyco/blood` (`v0.0.26`). Implements an **ISO 8583:1987-compatible bitmap and field codec** with a configurable 29-field default profile (MTI version `'0'`; 1993/2003 MTIs are rejected). Display masking does not constitute PCI-DSS certification or stored-data protection; do not use in production cardholder data environments without an audit.

**`blood-iso8583`** is a zero-capability (`caps: []`) ISO 8583:1987-compatible card-network bitmap & field codec written in [Blood](https://github.com/anomalyco/blood) with **spec-driven, monotonic display masking by default**.

## Features & Dialect Conventions (`v0.1.0`)

- **Zero ambient capabilities (`caps: []`):** Pure wire codec — compiler-proven zero `.Net`, `.Fs`, `.Clock`, or `.Process` access.
- **Spec-driven, monotonic display redaction:** `std.Show` (`"$msg"`), `Message.format_redacted()`, and `Message.format_redacted_with_spec(spec)` preserve the strictest recorded `Sensitivity` for every field (explicit-spec formatting and `set_field` replacements can tighten sensitivity, never downgrade a sensitive field to `Public`):
  - **DE2 (PAN):** First 6 + last 4 ONLY when digit-only length ≥ 16 (`411111******1111`); shorter digit-only PANs expose last 4 only (`********2333`)
  - **DE35 / DE45 (Track 1/2):** `[REDACTED_TRACK]`
  - **DE52 (PIN Block):** `[REDACTED_PIN]`
  - **DE48 (Private / CVV2), DE55 (EMV ICC TLV), DE102 (Account ID), and unlisted fields:** `[REDACTED]`
  - Public fields escape `\`, `]`, `=`, spaces, and control bytes in formatted output; `Alpha` wire fields enforce printable ASCII (`0x20..=0x7E`).
  - Raw unmasked values require an explicit opt-in call (`Message.raw_field_unsafe(de)`).
- **Primary + Secondary 128-bit bitmaps (`DE 2..64`, `66..128`):** Automatic bit-1 chaining for secondary fields (`DE70`, `DE90`, `DE102`, `DE128`); rejects bit-1 set with empty secondary bitmap and rejects tertiary bit 65.
- **Default 29-field profile & dialect conventions:**
  - Ships `Spec.iso_1987_default()` (29 common fields; DE14 expiry is `Public`; other fields can be added via fallible `Spec.with_override(...)`).
  - Odd-length packed BCD numerics are left-padded with a leading `0` nibble; ASCII Binary length prefixes count decoded bytes; Track 2 (DE35) is ASCII `LLVAR`; 2-byte big-endian TCP framing (`encode_framed` / `decode_framed`) excludes the 2-byte length header.
- **Atomic `encode_into` & seeded mutation/random testing:** Verified across 50 deterministic seeds of valid-message truncations/mutations (raw & framed, primary & secondary, LLLVAR & Binary) plus random bytes with zero traps.

## Install

```sh
blood pkg add github:blood-finance/blood-iso8583@v0.1.0 --name blood_iso8583
```

## Verification & Benchmarks

Measured on Apple Silicon (`macos-arm64`, Blood `0.0.26`, `-O3`):

```sh
blood check
blood lint
blood test
blood test --release --engine native
blood test --seeds 0:50 --release --engine native
blood test --release --guard=underflow
blood test --release --ubsan
blood test --release --asan
blood test --fuzz 5s
blood bench --samples 10 --min-ms 150
```

- **Sanitizers & Fuzzing:** Clean under `--guard=underflow`, `--ubsan`, `--asan`, 50/50 structure-aware & random fuzz seeds, and `--fuzz 5s` (1,143 edges, 0 failures).
- **Mutation Testing:** Verified with [`jackrdye/blood-mutants`](https://github.com/jackrdye/blood-mutants) at **91.25% raw kill rate (240/263 viable mutants; 100% on `spec.blood`, ~98% non-equivalent, 0 unviable)** across 8 comprehensive test suites.

| Benchmark | Median | p95 | Peak RSS | Notes |
| :--- | ---: | ---: | ---: | :--- |
| `blood_iso8583.bench_decode_0100_ascii` | **287.9 ns/iter** | 327.0 ns/iter | 1.8 MiB | Full 10-field `0100` Auth Request ASCII decode (~3.47M msgs/sec) |
| `blood_iso8583.bench_roundtrip_0100_bcd` | **551.8 ns/iter** | 556.7 ns/iter | 1.8 MiB | Full `0100` packed BCD encode + decode roundtrip (~1.81M roundtrips/sec) |

## Contributing & Security

See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
