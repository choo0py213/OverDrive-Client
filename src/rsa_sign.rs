//! Tiny RSA signer (SHA256withRSA, PKCS#1 v1.5) for the shop login.
//! Signs a one-time code with your Minecraft player key so the shop server can tell it's you.
//! Pure Rust, no extra downloads.

// ---------- base64 ----------
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(data: &[u8]) -> String {
    let mut out = String::new();
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    out
}

/// Decodes base64, skipping PEM "-----BEGIN ...-----" lines and whitespace.
pub fn b64_decode_pem(text: &str) -> Vec<u8> {
    let body: String = text.lines().filter(|l| !l.starts_with("-----")).collect();
    let mut out = Vec::new();
    let (mut acc, mut bits) = (0u32, 0);
    for ch in body.bytes() {
        let v = match B64.iter().position(|&b| b == ch) {
            Some(v) => v as u32,
            None => continue,
        };
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

// ---------- SHA-256 ----------
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
    0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
    0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([block[i * 4], block[i * 4 + 1], block[i * 4 + 2], block[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

// ---------- DER (just enough to read an RSA private key) ----------
fn der_item(d: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let tag = *d.first()?;
    let mut len = *d.get(1)? as usize;
    let mut i = 2;
    if len & 0x80 != 0 {
        let n = len & 0x7f;
        len = 0;
        for _ in 0..n {
            len = len << 8 | *d.get(i)? as usize;
            i += 1;
        }
    }
    let body = d.get(i..i + len)?;
    Some((tag, body, &d[i + len..]))
}

/// Returns (n, d) as big-endian bytes from a PKCS#8 or PKCS#1 key.
fn read_private_key(der: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let (_, seq, _) = der_item(der)?; // outer SEQUENCE
    let (_, _version, rest) = der_item(seq)?;
    let (tag, _, _) = der_item(rest)?;
    let rsa = if tag == 0x30 {
        // PKCS#8: version, AlgorithmIdentifier, OCTET STRING { RSAPrivateKey }
        let (_, _alg, rest) = der_item(rest)?;
        let (_, octets, _) = der_item(rest)?;
        let (_, inner, _) = der_item(octets)?;
        let (_, _v, r) = der_item(inner)?;
        r
    } else {
        rest // PKCS#1: version, n, e, d, ...
    };
    let (_, n, r) = der_item(rsa)?;
    let (_, _e, r) = der_item(r)?;
    let (_, d, _) = der_item(r)?;
    Some((n.to_vec(), d.to_vec()))
}

// ---------- big numbers (little-endian u32 limbs) ----------
fn to_limbs(be: &[u8], len: usize) -> Vec<u32> {
    let mut out = vec![0u32; len];
    for (i, b) in be.iter().rev().enumerate() {
        if i / 4 < len {
            out[i / 4] |= (*b as u32) << (8 * (i % 4));
        }
    }
    out
}

fn ge(a: &[u32], b: &[u32]) -> bool {
    for i in (0..a.len()).rev() {
        if a[i] != b[i] {
            return a[i] > b[i];
        }
    }
    true
}

fn sub_in_place(a: &mut [u32], b: &[u32]) {
    let mut borrow = 0i64;
    for i in 0..a.len() {
        let v = a[i] as i64 - b[i] as i64 - borrow;
        borrow = (v < 0) as i64;
        a[i] = v.rem_euclid(1 << 32) as u32;
    }
}

/// Montgomery multiplication: a * b / R mod n
fn mont_mul(a: &[u32], b: &[u32], n: &[u32], n0inv: u32) -> Vec<u32> {
    let s = n.len();
    let mut t = vec![0u32; s + 2];
    for i in 0..s {
        let mut carry = 0u64;
        for j in 0..s {
            let v = t[j] as u64 + a[j] as u64 * b[i] as u64 + carry;
            t[j] = v as u32;
            carry = v >> 32;
        }
        let v = t[s] as u64 + carry;
        t[s] = v as u32;
        t[s + 1] = (v >> 32) as u32;

        let m = t[0].wrapping_mul(n0inv);
        let mut carry = (t[0] as u64 + m as u64 * n[0] as u64) >> 32;
        for j in 1..s {
            let v = t[j] as u64 + m as u64 * n[j] as u64 + carry;
            t[j - 1] = v as u32;
            carry = v >> 32;
        }
        let v = t[s] as u64 + carry;
        t[s - 1] = v as u32;
        t[s] = t[s + 1] + (v >> 32) as u32;
        t[s + 1] = 0;
    }
    let mut out = t[..s].to_vec();
    if t[s] != 0 || ge(&out, n) {
        sub_in_place(&mut out, n);
    }
    out
}

fn mod_pow(base: &[u32], exp_be: &[u8], n: &[u32]) -> Vec<u32> {
    let s = n.len();
    // -n^-1 mod 2^32
    let mut inv: u32 = 1;
    for _ in 0..5 {
        inv = inv.wrapping_mul(2u32.wrapping_sub(n[0].wrapping_mul(inv)));
    }
    let n0inv = inv.wrapping_neg();
    // R^2 mod n, by doubling 1 a total of 2*32*s times
    let mut r2 = vec![0u32; s];
    r2[0] = 1;
    for _ in 0..(64 * s) {
        let top = r2[s - 1] >> 31;
        for i in (1..s).rev() {
            r2[i] = r2[i] << 1 | r2[i - 1] >> 31;
        }
        r2[0] <<= 1;
        if top == 1 || ge(&r2, n) {
            sub_in_place(&mut r2, n);
        }
    }
    let mut one = vec![0u32; s];
    one[0] = 1;
    let xm = mont_mul(base, &r2, n, n0inv);
    let mut acc = mont_mul(&one, &r2, n, n0inv);
    for byte in exp_be {
        for bit in (0..8).rev() {
            acc = mont_mul(&acc, &acc, n, n0inv);
            if byte >> bit & 1 == 1 {
                acc = mont_mul(&acc, &xm, n, n0inv);
            }
        }
    }
    mont_mul(&acc, &one, n, n0inv)
}

/// SHA256withRSA signature of `message`, using a PEM private key.
pub fn sign_sha256(private_key_pem: &str, message: &[u8]) -> Result<Vec<u8>, String> {
    let der = b64_decode_pem(private_key_pem);
    let (n_be, d_be) = read_private_key(&der).ok_or("Couldn't read your Minecraft key")?;
    let n_be: Vec<u8> = n_be.into_iter().skip_while(|b| *b == 0).collect();
    let k = n_be.len();
    // EMSA-PKCS1-v1_5: 00 01 FF..FF 00 DigestInfo(SHA-256) hash
    let prefix: [u8; 19] = [0x30, 0x31, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01, 0x05, 0x00, 0x04, 0x20];
    if k < 11 + prefix.len() + 32 {
        return Err("Your Minecraft key is too small".into());
    }
    let mut em = vec![0u8, 1];
    em.resize(k - prefix.len() - 32 - 1, 0xff);
    em.push(0);
    em.extend_from_slice(&prefix);
    em.extend_from_slice(&sha256(message));

    let limbs = (k + 3) / 4;
    let n = to_limbs(&n_be, limbs);
    let m = to_limbs(&em, limbs);
    let s = mod_pow(&m, &d_be, &n);
    let mut out = vec![0u8; k];
    for i in 0..k {
        out[k - 1 - i] = (s[i / 4] >> (8 * (i % 4))) as u8;
    }
    Ok(out)
}
