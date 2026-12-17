//! Encryption of protected sections with the system's CommonCrypto: the key comes from the password
//! through PBKDF2-SHA256, data is sealed with AES-256-CBC and authenticated with HMAC-SHA256.
//! Without the password nothing can be recovered.

use std::ffi::c_void;

const MAGIC: &[u8; 6] = b"NBENC1";
const ROUNDS: u32 = 600_000;

extern "C" {
    fn CCKeyDerivationPBKDF(alg: u32, password: *const u8, password_len: usize, salt: *const u8, salt_len: usize, prf: u32, rounds: u32, out: *mut u8, out_len: usize) -> i32;
    fn CCCrypt(op: u32, alg: u32, options: u32, key: *const c_void, key_len: usize, iv: *const c_void, input: *const c_void, input_len: usize, out: *mut c_void, out_cap: usize, moved: *mut usize) -> i32;
    fn CCHmac(alg: u32, key: *const c_void, key_len: usize, data: *const c_void, data_len: usize, mac: *mut c_void);
    fn arc4random_buf(buf: *mut c_void, n: usize);
}

#[derive(Clone, PartialEq)]
pub struct Key {
    enc: [u8; 32],
    mac: [u8; 32],
    /// The salt it was derived with; tells keys apart.
    pub salt: [u8; 16],
}

fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    // SAFETY: the buffer has exactly N bytes.
    unsafe { arc4random_buf(b.as_mut_ptr() as *mut c_void, N) };
    b
}

pub fn new_salt() -> [u8; 16] {
    random()
}

impl Key {
    pub fn derive(password: &str, salt: [u8; 16]) -> Key {
        let mut out = [0u8; 64];
        // SAFETY: all pointers come with their lengths. PBKDF2 (2) with HMAC-SHA256 (3).
        let status = unsafe { CCKeyDerivationPBKDF(2, password.as_ptr(), password.len(), salt.as_ptr(), salt.len(), 3, ROUNDS, out.as_mut_ptr(), out.len()) };
        assert_eq!(status, 0, "key derivation failed");
        let mut k = Key { enc: [0; 32], mac: [0; 32], salt };
        k.enc.copy_from_slice(&out[..32]);
        k.mac.copy_from_slice(&out[32..]);
        k
    }

    fn mac(&self, data: &[u8]) -> [u8; 32] {
        let mut out = [0u8; 32];
        // SAFETY: SHA-256 (2) writes 32 bytes.
        unsafe { CCHmac(2, self.mac.as_ptr() as *const c_void, 32, data.as_ptr() as *const c_void, data.len(), out.as_mut_ptr() as *mut c_void) };
        out
    }

    fn aes(&self, decrypt: bool, iv: &[u8], input: &[u8]) -> Option<Vec<u8>> {
        let mut out = vec![0u8; input.len() + 16];
        let mut moved = 0usize;
        // SAFETY: the output holds the input plus one block, the most PKCS7 can add.
        let status = unsafe {
            CCCrypt(decrypt as u32, 0, 1, self.enc.as_ptr() as *const c_void, 32, iv.as_ptr() as *const c_void, input.as_ptr() as *const c_void, input.len(), out.as_mut_ptr() as *mut c_void, out.len(), &mut moved)
        };
        out.truncate(moved);
        (status == 0).then_some(out)
    }

    pub fn seal(&self, plain: &[u8]) -> Vec<u8> {
        let iv: [u8; 16] = random();
        let mut out = MAGIC.to_vec();
        out.extend(iv);
        out.extend(self.aes(false, &iv, plain).expect("encryption failed"));
        let mac = self.mac(&out);
        out.extend(mac);
        out
    }

    /// `None` if the key is wrong or the data was changed.
    pub fn open(&self, data: &[u8]) -> Option<Vec<u8>> {
        if !is_sealed(data) || data.len() < 6 + 16 + 16 + 32 {
            return None;
        }
        let (body, mac) = data.split_at(data.len() - 32);
        let diff = self.mac(body).iter().zip(mac).fold(0u8, |d, (a, b)| d | (a ^ b));
        if diff != 0 {
            return None;
        }
        self.aes(true, &body[6..22], &body[22..])
    }
}

pub fn is_sealed(data: &[u8]) -> bool {
    data.starts_with(MAGIC)
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn to_b64(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = c.iter().enumerate().fold(0u32, |n, (i, &b)| n | (b as u32) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= c.len() { B64[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    out
}

pub fn from_b64(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.bytes() {
        let Some(v) = B64.iter().position(|&x| x == c) else { continue };
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seals_and_opens() {
        let salt = new_salt();
        let key = Key::derive("geheim", salt);
        let sealed = key.seal("Äpfel und Birnen".as_bytes());
        assert!(!sealed.windows(5).any(|w| w == b"Birne"));
        assert_eq!(key.open(&sealed).unwrap(), "Äpfel und Birnen".as_bytes());
        assert!(Key::derive("Geheim", salt).open(&sealed).is_none());
        let mut changed = sealed.clone();
        changed[30] ^= 1;
        assert!(key.open(&changed).is_none());
        for n in 0..20 {
            let d: Vec<u8> = (0..n).collect();
            assert_eq!(from_b64(&to_b64(&d)), d);
        }
        assert_eq!(to_b64(b"Man"), "TWFu");
        assert_eq!(to_b64(b"Ma"), "TWE=");
    }
}
