# Security Policy (`blood-iso8583`)

> **Pre-Alpha / Unaudited:** Display redaction does not constitute PCI-DSS certification or encrypted stored-data protection. Do not deploy in production cardholder data environments without an independent audit.

## Security Scope

High-priority issues for `blood-iso8583` include:
- Any path where PAN, Track 1/2/3, PIN block, CVV2, or EMV (DE55) leaks unmasked via `std.Show`, `format_redacted*`, or spec overrides
- Log injection / delimiter escaping bypasses in `sanitize_log_public`
- Wire decoder traps, panics, OOB reads, or bitmap/BCD length-prefix overflows

## Private Disclosure

Do **not** file public issues for security bugs. Report privately via **GitHub Security Advisories** ("Security" → "Report a vulnerability") with a minimal reproducer.
