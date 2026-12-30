# `blood-iso8583`

**A zero-capability (`caps: []`) ISO 8583:1987-compatible card-network bitmap and field codec with default display masking written in [Blood](https://github.com/anomalyco/blood).**

> **Experimental / Pre-Alpha — Unaudited:** Built on pre-alpha `anomalyco/blood` (`v0.0.28`). Implements an **ISO 8583:1987-compatible bitmap and field codec** with a configurable 29-field default profile (MTI version `'0'`; 1993/2003 MTIs are rejected). Display masking does not constitute PCI-DSS certification or stored-data protection; do not use in production cardholder data environments without an audit.

## Verification & Performance Scorecard

| Axis | Verified Status (`Blood 0.0.28 #43475fb3` check/lint/test; fuzz/mutants/benches `0.0.26`, Apple M4 Max) |
| :--- | :--- |
| **Capability Isolation** | `caps: []` · zero production `needs {}` host services |
| **Checks & Sanitizers** | `blood check --all-errors` · `0` lint · 8/8 VM & `-O3` · `--guard=underflow` · `--asan` *(note: `--ubsan` also passes, instruments C/ObjC only)* |
| **Timed VM Fuzzing** | `blood test --fuzz 5s` — **0 failures** (1,142–1,143 edges observed across runs) |
| **Mutation Testing** | [`blood-mutants`](https://github.com/jackrdye/blood-mutants) unfiltered: **91.25%** (240/263 killed, **0 unviable**, **100%** on `spec.blood`, **98.44%** on `redact.blood`) |
| **Seeded Boundary Sweeps** | **50/50** native `-O3` prefix-truncation, trailing-byte, and random-byte sweeps (raw & framed) |
| **Native `-O3` Speed** | `decode_0100_ascii`: **379.8 ns** (vs. Rust `-O3` 272.0 ns — **1.40x Rust**, Python 6,264 ns — **16.5x faster than Python**) — see [bench/compare](bench/compare/README.md) |

## Features & Dialect Conventions (`v0.1.0`)

- **Zero host capabilities (`caps: []`):** Pure wire codec declaring `caps: []` and zero production `needs { ... }` host services.
- **Display redaction by default (`Spec.iso_1987_default()`):** `std.Show` (`"$msg"`), `Message.format_redacted()`, and `Message.format_redacted_with_spec(spec)` mask sensitive fields automatically under the default profile, and once a field's `Sensitivity` is recorded on a `Message`, subsequent `set_field` or `format_redacted_with_spec` calls preserve the strictest recorded sensitivity *(callers passing a custom `Spec.with_override(...)` control the initial sensitivity assigned to newly decoded/inserted fields)*:
  - **DE2 (PAN):** First 6 + last 4 ONLY when digit-only length ≥ 16 (`411111******1111`); digit-only lengths `5..=15` expose last 4 only (`********2333`); lengths `<= 4` or non-digit inputs mask completely (`****` / `[REDACTED]`)
  - **DE35 / DE45 (Track 1/2):** `[REDACTED_TRACK]`
  - **DE52 (PIN Block):** `[REDACTED_PIN]`
  - **DE48 (Private / CVV2), DE55 (EMV ICC TLV), DE102 (Account ID), and unlisted fields:** `[REDACTED]`
  - Public fields escape `\`, `]`, `=`, spaces, and control bytes in formatted output; `Alpha` wire fields enforce printable ASCII (`0x20..=0x7E`).
  - Raw unmasked values require an explicit opt-in call (`Message.raw_field_unsafe(de)`).
- **Primary + Secondary 128-bit bitmaps (`DE 2..64`, `66..128`):** Automatic bit-1 chaining for secondary fields (`DE70`, `DE90`, `DE102`, `DE128`); rejects bit-1 set with empty secondary bitmap and rejects tertiary bit 65.
- **Default 29-field profile & dialect conventions:**
  - Ships `Spec.iso_1987_default()` (29 common fields; DE14 expiry is `Public`; other fields can be added via fallible `Spec.with_override(...)`).
  - Odd-length packed BCD numerics are left-padded with a leading `0` nibble; ASCII Binary length prefixes count decoded bytes; Track 2 (DE35) is ASCII `LLVAR`; 2-byte big-endian TCP framing (`encode_framed` / `decode_framed`) excludes the 2-byte length header.
- **Atomic `encode_into` & seeded boundary fuzzing:** Verified across 50 deterministic seeds of valid-message prefix truncations, trailing-byte appends, and random byte streams (raw & framed, primary & secondary, LLLVAR & Binary) with zero traps.

## Install

```sh
blood pkg add github:blood-finance/blood-iso8583@v0.1.0 --name blood_iso8583
```

> Star `blood-iso8583` to keep ASCII/BCD 128-bit bitmap codecs and default PAN/Track/PIN display masking handy.

## Verification & Benchmarks

Verified on Apple Silicon (`macos-arm64`, Blood `0.0.26` `#26b18274`; benchmark timings vary with CPU model and machine load):

```sh
blood check --all-errors
blood lint
blood test
blood test --release --engine native
blood test --seeds 0:50 --release --engine native
blood test --release --guard=underflow
blood test --release --asan
blood test --fuzz 5s
blood bench --samples 10 --min-ms 150
```

- **Sanitizers & Fuzzing:** Clean across 8 test blocks under `--guard=underflow`, `--asan`, 50/50 seeded native `-O3` truncation/random sweeps, and timed VM `--fuzz 5s` (0 failures).
- **Mutation Testing:** Verified unfiltered with [`jackrdye/blood-mutants`](https://github.com/jackrdye/blood-mutants) (`blood-mutants --repo . --workers 8`) at **91.25% raw kill rate (240/263 viable mutants, 0 unviable, 0 timeouts)** — `spec.blood` **100%** (22/22), `redact.blood` **98.44%** (63/64), `types.blood` **89.47%** (51/57), `codec.blood` **86.67%** (104/120).

| Benchmark | Sampled Median (`-O3`, quiet M-series) | Peak RSS | Notes |
| :--- | ---: | ---: | :--- |
| `blood_iso8583.bench_decode_0100_ascii` | **287.9 ns/iter** | 1.8 MiB | Full 10-field `0100` Auth Request ASCII decode (~3.47M msgs/sec) |
| `blood_iso8583.bench_roundtrip_0100_bcd` | **551.8 ns/iter** | 1.8 MiB | Full `0100` packed BCD encode + decode roundtrip (~1.81M roundtrips/sec) |

## Contributing & Security

See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).

## License

Dual-licensed under **`MIT OR Apache-2.0`** ([LICENSE-MIT](LICENSE-MIT) / [LICENSE-APACHE](LICENSE-APACHE)).
