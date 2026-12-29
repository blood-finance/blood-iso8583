use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Copy)]
enum FieldKind {
    Fixed(usize),
    Llvar(usize),
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
struct FieldSpec {
    de: u8,
    kind: FieldKind,
    numeric: bool,
}

fn spec_for(de: u8) -> Option<FieldSpec> {
    Some(match de {
        2 => FieldSpec { de, kind: FieldKind::Llvar(19), numeric: true },
        3 => FieldSpec { de, kind: FieldKind::Fixed(6), numeric: true },
        4 => FieldSpec { de, kind: FieldKind::Fixed(12), numeric: true },
        7 => FieldSpec { de, kind: FieldKind::Fixed(10), numeric: true },
        11 => FieldSpec { de, kind: FieldKind::Fixed(6), numeric: true },
        22 => FieldSpec { de, kind: FieldKind::Fixed(3), numeric: true },
        37 => FieldSpec { de, kind: FieldKind::Fixed(12), numeric: false },
        41 => FieldSpec { de, kind: FieldKind::Fixed(8), numeric: false },
        42 => FieldSpec { de, kind: FieldKind::Fixed(15), numeric: false },
        49 => FieldSpec { de, kind: FieldKind::Fixed(3), numeric: true },
        _ => return None,
    })
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'A'..=b'F' => Some(b - b'A' + 10),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

fn decode_0100_ascii(wire: &[u8]) -> Result<Vec<(u8, String)>, &'static str> {
    if wire.len() < 20 || wire[0] != b'0' {
        return Err("bad mti");
    }
    let mut primary = 0u64;
    for &b in &wire[4..20] {
        primary = (primary << 4) | (hex_nibble(b).ok_or("bad hex")? as u64);
    }
    if (primary & (1u64 << 63)) != 0 {
        return Err("secondary unexpected");
    }
    let mut pos = 20usize;
    let mut out = Vec::with_capacity(12);
    for de in 2..=64u8 {
        if (primary & (1u64 << (64 - de))) == 0 {
            continue;
        }
        let spec = spec_for(de).ok_or("unknown field")?;
        let len = match spec.kind {
            FieldKind::Fixed(n) => n,
            FieldKind::Llvar(max) => {
                if pos + 2 > wire.len() { return Err("eof"); }
                let d0 = wire[pos].wrapping_sub(b'0');
                let d1 = wire[pos + 1].wrapping_sub(b'0');
                if d0 > 9 || d1 > 9 { return Err("bad len"); }
                pos += 2;
                let n = (d0 as usize) * 10 + (d1 as usize);
                if n > max { return Err("overflow"); }
                n
            }
        };
        if pos + len > wire.len() { return Err("eof"); }
        let slice = &wire[pos..pos + len];
        if spec.numeric && !slice.iter().all(|b| b.is_ascii_digit()) {
            return Err("non-digit");
        }
        let s = std::str::from_utf8(slice).map_err(|_| "utf8")?.to_owned();
        out.push((de, s));
        pos += len;
    }
    if pos != wire.len() { return Err("trailing"); }
    Ok(out)
}

fn main() {
    // Exact 10-field 0100 ASCII payload produced by blood_iso8583.sample_auth_message
    let wire = b"01007220040008C080001641111122223311110000000000000049951230031500123456051636503123456TERM0001MERCHANT0000001036";
    let check = decode_0100_ascii(wire).unwrap();
    assert_eq!(check.len(), 10);

    for _ in 0..10_000 {
        black_box(decode_0100_ascii(black_box(wire)).unwrap());
    }
    let samples = 15;
    let iters = 200_000;
    let mut vals = Vec::with_capacity(samples);
    let mut acc = 0usize;
    for _ in 0..samples {
        let t0 = Instant::now();
        for _ in 0..iters {
            acc = acc.wrapping_add(decode_0100_ascii(black_box(wire)).unwrap().len());
        }
        vals.push(t0.elapsed().as_nanos() as f64 / iters as f64);
    }
    black_box(acc);
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("rust_decode_0100_ascii: median={:.1} ns/iter", vals[samples / 2]);
}
