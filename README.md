# `blood-iso8583`

> **Experimental / Pre-Alpha — Unaudited:** Built on pre-alpha `anomalyco/blood` (`v0.0.26`). Implements **ISO 8583:1987** (MTI version `'0'`; 1993/2003 MTIs are explicitly rejected). Not PCI-DSS certified and not audited for production cardholder data environments yet.

**`blood-iso8583`** is a zero-capability (`caps: []`), fuzz-hardened ISO 8583:1987 card-network bitmap & field codec written in [Blood](https://github.com/anomalyco/blood) with **spec-driven, fail-closed PCI-safe redaction by default**.

## Features (`v0.1.0`)

- **Zero ambient capabilities (`caps: []`):** Pure wire codec — compiler-proven zero `.Net`, `.Fs`, `.Clock`, or `.Process` access.
- **Spec-driven, fail-closed PCI-DSS redaction:** `std.Show` (`"$msg"`), `Message.format_redacted()`, and `Message.format_redacted_with_spec(spec)` honor every field's `Sensitivity` classification (and default-deny any unknown/custom field as `[REDACTED]`):
  - **DE2 (PAN):** First 6 + last 4 ONLY when length ≥ 16 (`411111******1111`); shorter PANs expose last 4 only (`********2333`)
  - **DE35 / DE45 (Track 1/2):** `[REDACTED_TRACK]`
  - **DE52 (PIN Block):** `[REDACTED_PIN]`
  - **DE48 (Private / CVV2), DE55 (EMV ICC TLV), DE102 (Account ID), and unlisted fields:** `[REDACTED]`
  - Public fields are sanitized against log/framing injection, and `Alpha` wire fields enforce printable ASCII (`0x20..=0x7E`).
  - Raw unmasked values require an explicit opt-in call (`Message.raw_field_unsafe(de)`).
- **Primary + Secondary 128-bit bitmaps (`DE 2..64`, `66..128`):** Automatic bit-1 chaining for secondary fields (`DE70`, `DE90`, `DE102`, `DE128`) in both binary (8/16B) and uppercase hex (16/32B) encodings; rejects bit-1 set with empty secondary bitmap and rejects tertiary bit 65.
- **ASCII & packed BCD wire formats:** Supports `Fixed`, `LLVAR`, and `LLLVAR` fields with explicit `min_len`/`max_len` bounds across `Numeric`, `Alpha`, and `Binary` encodings, atomic `encode_into`, and 2-byte big-endian TCP network framing (`encode_framed` / `decode_framed`).
- **Composable specs:** Ships with `Spec.iso_1987_default()` and fallible `Spec.with_override(...)` validating field indices and length bounds.
- **Structure-aware & random fuzzing:** Verified across 50 deterministic seeds of valid-message mutations + arbitrary adversarial byte frames across all 4 wire modes (ASCII/BCD × raw/framed) with zero traps.

## Install

```sh
blood pkg add github:blood-finance/blood-iso8583@v0.1.0
```

## Verification & Benchmarks

Measured on Apple Silicon (`macos-arm64`, Blood `0.0.26`, `-O3`):

```sh
blood check
blood lint
blood test
blood test --release --engine native
blood test --seeds 0:50
blood bench --samples 10 --min-ms 150
```

| Benchmark | Median | p95 | Peak RSS | Notes |
| :--- | ---: | ---: | ---: | :--- |
| `blood_iso8583.bench_decode_0100_ascii` | **287.9 ns/iter** | 327.0 ns/iter | 1.8 MiB | Full 10-field `0100` Auth Request ASCII decode (~3.47M msgs/sec) |
| `blood_iso8583.bench_roundtrip_0100_bcd` | **551.8 ns/iter** | 556.7 ns/iter | 1.8 MiB | Full `0100` packed BCD encode + decode roundtrip (~1.81M roundtrips/sec) |

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
