# `blood-iso8583`

> **Experimental / Pre-Alpha — Unaudited:** Built on pre-alpha `anomalyco/blood` (`v0.0.26`). Not PCI-DSS certified and not audited for production cardholder data environments yet.

**`blood-iso8583`** is a zero-capability (`caps: []`), fuzz-hardened ISO 8583 (1987 / 1993) card-network bitmap & field codec written in [Blood](https://github.com/anomalyco/blood) with **PCI-safe redaction by default**.

## Features (`v0.1.0`)

- **Zero ambient capabilities (`caps: []`):** Pure wire codec — compiler-proven zero `.Net`, `.Fs`, `.Clock`, or `.Process` access.
- **PCI-DSS safe-by-default redaction:** `std.Show` (`"$msg"`) and `Message.format_redacted()` automatically mask:
  - **DE2 (PAN):** First 6 + last 4 (`411111******1111`)
  - **DE35 / DE45 (Track 1/2):** `[REDACTED_TRACK]`
  - **DE52 (PIN Block):** `[REDACTED_PIN]`
  - Raw unmasked bytes require an explicit opt-in call (`Message.raw_field_unsafe(de)`).
- **Primary + Secondary 128-bit bitmaps (`DE 1..128`):** Automatic bit-1 chaining for secondary fields (`DE70`, `DE90`, `DE102`, `DE128`) in both binary (8/16B) and uppercase hex (16/32B) encodings.
- **ASCII & packed BCD wire formats:** Supports `Fixed`, `LLVAR`, and `LLLVAR` fields across `Numeric`, `Alpha`, and `Binary` encodings, plus 2-byte big-endian TCP network framing (`encode_framed` / `decode_framed`).
- **Composable specs:** Ships with `Spec.iso_1987_default()` and `Spec.with_override(...)` for custom acquirer dialects.
- **Fuzz-hardened bounds checking:** Verified across 12,000+ randomized adversarial byte frames with zero panics.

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
blood bench --samples 15 --min-ms 150
```

| Benchmark | Median | p95 | Peak RSS | Notes |
| :--- | ---: | ---: | ---: | :--- |
| `blood_iso8583.bench_decode_0100_ascii` | **199.0 ns/iter** | 206.8 ns/iter | 1.8 MiB | Full 10-field `0100` Auth Request ASCII decode (~5.02M msgs/sec) |
| `blood_iso8583.bench_roundtrip_0100_bcd` | **416.5 ns/iter** | 430.6 ns/iter | 1.8 MiB | Full `0100` packed BCD encode + decode roundtrip (~2.40M roundtrips/sec) |

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
