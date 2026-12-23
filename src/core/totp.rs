//! Pure-Rust RFC 6238 TOTP (Google Authenticator) with RFC 3174 SHA-1,
//! RFC 2104 HMAC-SHA1, and RFC 4648 Base32 — zero extra crate dependencies.

const BASE32_ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Compute SHA-1 digest (20 bytes) per RFC 3174.
fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x67452301;
    let mut h1: u32 = 0xEFCDAB89;
    let mut h2: u32 = 0x98BADCFE;
    let mut h3: u32 = 0x10325476;
    let mut h4: u32 = 0xC3D2E1F0;

    let bit_len = (data.len() as u64) * 8;
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0x00);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }

        let (mut a, mut b, mut c, mut d, mut e) = (h0, h1, h2, h3, h4);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                _ => (b ^ c ^ d, 0xCA62C1D6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }

        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&h0.to_be_bytes());
    out[4..8].copy_from_slice(&h1.to_be_bytes());
    out[8..12].copy_from_slice(&h2.to_be_bytes());
    out[12..16].copy_from_slice(&h3.to_be_bytes());
    out[16..20].copy_from_slice(&h4.to_be_bytes());
    out
}

/// Compute HMAC-SHA1 (20 bytes) per RFC 2104.
fn hmac_sha1(key: &[u8], msg: &[u8]) -> [u8; 20] {
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        let hashed = sha1(key);
        k_block[..20].copy_from_slice(&hashed);
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }

    let mut inner = Vec::with_capacity(64 + msg.len());
    for &b in &k_block {
        inner.push(b ^ 0x36);
    }
    inner.extend_from_slice(msg);
    let inner_hash = sha1(&inner);

    let mut outer = Vec::with_capacity(64 + 20);
    for &b in &k_block {
        outer.push(b ^ 0x5c);
    }
    outer.extend_from_slice(&inner_hash);
    sha1(&outer)
}

/// Encode bytes to RFC 4648 uppercase Base32 without `=` padding.
pub fn base32_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity((data.len() * 8 + 4) / 5);
    let mut buffer: u32 = 0;
    let mut bits_left: usize = 0;

    for &byte in data {
        buffer = (buffer << 8) | byte as u32;
        bits_left += 8;
        while bits_left >= 5 {
            bits_left -= 5;
            let idx = ((buffer >> bits_left) & 0x1f) as usize;
            out.push(BASE32_ALPHABET[idx] as char);
        }
    }

    if bits_left > 0 {
        let idx = ((buffer << (5 - bits_left)) & 0x1f) as usize;
        out.push(BASE32_ALPHABET[idx] as char);
    }
    out
}

/// Decode RFC 4648 Base32 (case-insensitive, ignores spaces, hyphens, and `=` padding).
pub fn base32_decode(input: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits_left: usize = 0;

    for ch in input.chars() {
        if ch.is_ascii_whitespace() || ch == '-' || ch == '=' {
            continue;
        }
        let val = match ch.to_ascii_uppercase() {
            'A'..='Z' => (ch.to_ascii_uppercase() as u8) - b'A',
            '2'..='7' => (ch as u8) - b'2' + 26,
            _ => return Err(format!("Invalid Base32 character: '{}'", ch)),
        };
        buffer = (buffer << 5) | val as u32;
        bits_left += 5;
        if bits_left >= 8 {
            bits_left -= 8;
            out.push(((buffer >> bits_left) & 0xff) as u8);
        }
    }
    Ok(out)
}

/// Generate a 20-byte (160-bit) random secret encoded as a 32-char uppercase Base32 string.
pub fn generate_base32_secret() -> String {
    let mut raw = [0u8; 20];
    let u1 = uuid::Uuid::new_v4();
    let u2 = uuid::Uuid::new_v4();
    raw[..16].copy_from_slice(u1.as_bytes());
    raw[16..20].copy_from_slice(&u2.as_bytes()[..4]);
    base32_encode(&raw)
}

/// Generate a 6-digit zero-padded RFC 6238 TOTP code for a given 30-second time step.
pub fn generate_totp_at_step(secret: &[u8], step: u64) -> String {
    let hash = hmac_sha1(secret, &step.to_be_bytes());
    let offset = (hash[19] & 0x0f) as usize;
    let bin = ((hash[offset] & 0x7f) as u32) << 24
        | (hash[offset + 1] as u32) << 16
        | (hash[offset + 2] as u32) << 8
        | (hash[offset + 3] as u32);
    let otp = bin % 1_000_000;
    format!("{:06}", otp)
}

fn eq_ct(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Verify a 6-digit TOTP code with ±1 step (±30s) clock skew and replay protection.
/// Returns `Some(matched_step)` if valid and strictly newer than `last_used_step`.
pub fn verify_totp(secret_b32: &str, code: &str, now_unix: u64, last_used_step: i64) -> Option<u64> {
    let cleaned: String = code.chars().filter(|c| !c.is_ascii_whitespace() && *c != '-').collect();
    if cleaned.len() != 6 || !cleaned.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let secret = base32_decode(secret_b32).ok()?;
    let current_step = now_unix / 30;
    let candidates = [
        current_step.saturating_sub(1),
        current_step,
        current_step.saturating_add(1),
    ];

    let mut matched: Option<u64> = None;
    for step in candidates {
        let expected = generate_totp_at_step(&secret, step);
        if eq_ct(expected.as_bytes(), cleaned.as_bytes()) && (step as i64) > last_used_step {
            matched = Some(step);
        }
    }
    matched
}

fn percent_encode_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push('%');
                out.push(char::from(b"0123456789ABCDEF"[(b >> 4) as usize]));
                out.push(char::from(b"0123456789ABCDEF"[(b & 0x0f) as usize]));
            }
        }
    }
    out
}

/// Build standard `otpauth://totp/...` URI compatible with Google Authenticator, Authy, 1Password, etc.
pub fn build_otpauth_uri(issuer: &str, account: &str, secret_b32: &str) -> String {
    let clean_issuer = {
        let t = issuer.trim();
        if t.is_empty() { "PadiBase" } else { t }
    };
    let clean_account = {
        let t = account.trim();
        if t.is_empty() { "user" } else { t }
    };
    let enc_issuer = percent_encode_component(clean_issuer);
    let enc_account = percent_encode_component(clean_account);
    format!(
        "otpauth://totp/{}:{}?secret={}&issuer={}&algorithm=SHA1&digits=6&period=30",
        enc_issuer, enc_account, secret_b32, enc_issuer
    )
}
