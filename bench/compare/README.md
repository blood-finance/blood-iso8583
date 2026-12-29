# `blood-iso8583` — Cross-Language Comparison Harness

Reproducible apples-to-apples benchmarks comparing pre-alpha **Blood `0.0.26` (`-O3`)** against **Rust `1.100.1` (`-C opt-level=3`)** and **Python `3.9.6` (stdlib)** decoding the exact same 10-field ISO 8583:1987 `0100` ASCII authorization message.

## How to Reproduce

```sh
./bench/compare/run.sh
```

## Measured Results (Apple M4 Max, macOS 27.3)

| Workload | Blood `0.0.26` (`-O3`) | Rust `1.100.1` (`-O3`) | Python `3.9.6` (stdlib) | Honest Takeaway |
| :--- | ---: | ---: | ---: | :--- |
| **Decode 10-field `0100` ASCII message** *(MTI + 64-bit hex bitmap + LLVAR PAN + 9 fixed fields + digit/UTF-8 checks)* | **379.8 ns** (~2.63M/s) | **272.0 ns** (~3.68M/s) | 6,263.9 ns (~160k/s) | Rust is **1.40x faster**; pre-alpha Blood is already **16.5x faster than Python** while also recording per-field PCI display `Sensitivity` metadata on every decoded field. |

## Fairness & Caveats

- All three implementations decode the exact same 114-byte ASCII wire payload and validate MTI version `'0'`, hex bitmap, LLVAR prefix bounds, numeric digit checks, and trailing bytes.
- `blood_iso8583` additionally validates against the full 29-field `Spec` table and attaches `Sensitivity` tags for monotonic redaction, which the minimal Rust/Python baselines omit.
