//! Encryption of protected sections with the system's CommonCrypto (pure Rust on other systems): the key comes from the password
//! through PBKDF2-SHA256, data is sealed with AES-256-CBC and authenticated with HMAC-SHA256.
//! Without the password nothing can be recovered.

const MAGIC: &[u8; 6] = b"NBENC1";
const ROUNDS: u32 = 600_000;

/// The three primitives, from CommonCrypto on the Mac and from pure Rust everywhere else.
/// Both produce the same bytes, so a library works on both.
#[cfg(target_os = "macos")]
mod prim {
    use std::ffi::c_void;
    extern "C" {
        fn CCKeyDerivationPBKDF(alg: u32, password: *const u8, password_len: usize, salt: *const u8, salt_len: usize, prf: u32, rounds: u32, out: *mut u8, out_len: usize) -> i32;
        fn CCCrypt(op: u32, alg: u32, options: u32, key: *const c_void, key_len: usize, iv: *const c_void, input: *const c_void, input_len: usize, out: *mut c_void, out_cap: usize, moved: *mut usize) -> i32;
        fn CCHmac(alg: u32, key: *const c_void, key_len: usize, data: *const c_void, data_len: usize, mac: *mut c_void);
        fn arc4random_buf(buf: *mut c_void, n: usize);
    }

    pub fn random(b: &mut [u8]) -> bool {
        // SAFETY: the buffer has exactly its length.
        unsafe { arc4random_buf(b.as_mut_ptr() as *mut c_void, b.len()) };
        true
    }

    pub fn pbkdf2(password: &str, salt: &[u8; 16], rounds: u32, out: &mut [u8; 64]) -> bool {
        // SAFETY: all pointers come with their lengths. PBKDF2 (2) with HMAC-SHA256 (3).
        let status = unsafe { CCKeyDerivationPBKDF(2, password.as_ptr(), password.len(), salt.as_ptr(), salt.len(), 3, rounds, out.as_mut_ptr(), out.len()) };
        status == 0
    }

    pub fn hmac(key: &[u8; 32], data: &[u8]) -> [u8; 32] {
        let mut out = [0u8; 32];
        // SAFETY: SHA-256 (2) writes 32 bytes.
        unsafe { CCHmac(2, key.as_ptr() as *const c_void, 32, data.as_ptr() as *const c_void, data.len(), out.as_mut_ptr() as *mut c_void) };
        out
    }

    pub fn aes(decrypt: bool, key: &[u8; 32], iv: &[u8], input: &[u8]) -> Option<Vec<u8>> {
        let mut out = vec![0u8; input.len() + 16];
        let mut moved = 0usize;
        // SAFETY: the output holds the input plus one block, the most PKCS7 can add.
        let status = unsafe { CCCrypt(decrypt as u32, 0, 1, key.as_ptr() as *const c_void, 32, iv.as_ptr() as *const c_void, input.as_ptr() as *const c_void, input.len(), out.as_mut_ptr() as *mut c_void, out.len(), &mut moved) };
        out.truncate(moved);
        (status == 0).then_some(out)
    }
}

#[cfg(not(target_os = "macos"))]
mod prim {
    use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, BlockEncryptMut, KeyIvInit};
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    pub fn random(b: &mut [u8]) -> bool {
        getrandom::getrandom(b).is_ok()
    }

    pub fn pbkdf2(password: &str, salt: &[u8; 16], rounds: u32, out: &mut [u8; 64]) -> bool {
        pbkdf2::pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, rounds, out);
        true
    }

    pub fn hmac(key: &[u8; 32], data: &[u8]) -> [u8; 32] {
        let mut m = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("key length");
        m.update(data);
        m.finalize().into_bytes().into()
    }

    pub fn aes(decrypt: bool, key: &[u8; 32], iv: &[u8], input: &[u8]) -> Option<Vec<u8>> {
        if decrypt {
            cbc::Decryptor::<aes::Aes256>::new_from_slices(key, iv).ok()?.decrypt_padded_vec_mut::<Pkcs7>(input).ok()
        } else {
            Some(cbc::Encryptor::<aes::Aes256>::new_from_slices(key, iv).ok()?.encrypt_padded_vec_mut::<Pkcs7>(input))
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Key {
    enc: [u8; 32],
    mac: [u8; 32],
    /// The salt it was derived with; tells keys apart.
    pub salt: [u8; 16],
}

fn try_random<const N: usize>() -> Option<[u8; N]> {
    let mut b = [0u8; N];
    prim::random(&mut b).then_some(b)
}

/// A fresh salt; `None` if the system has no random numbers (nothing may be encrypted then).
pub fn try_new_salt() -> Option<[u8; 16]> {
    try_random()
}

pub fn new_salt() -> [u8; 16] {
    try_new_salt().expect("no random numbers available")
}

impl Key {
    /// `None` if the system could not derive a key (nothing is then encrypted or opened with a wrong key).
    pub fn try_derive(password: &str, salt: [u8; 16]) -> Option<Key> {
        let mut out = [0u8; 64];
        if !prim::pbkdf2(password, &salt, ROUNDS, &mut out) {
            return None;
        }
        let mut k = Key { enc: [0; 32], mac: [0; 32], salt };
        k.enc.copy_from_slice(&out[..32]);
        k.mac.copy_from_slice(&out[32..]);
        Some(k)
    }

    pub fn derive(password: &str, salt: [u8; 16]) -> Key {
        Self::try_derive(password, salt).expect("key derivation failed")
    }

    fn mac(&self, data: &[u8]) -> [u8; 32] {
        prim::hmac(&self.mac, data)
    }

    fn aes(&self, decrypt: bool, iv: &[u8], input: &[u8]) -> Option<Vec<u8>> {
        prim::aes(decrypt, &self.enc, iv, input)
    }

    /// `None` if the system fails to encrypt: the caller keeps the data as it is and reports it.
    pub fn try_seal(&self, plain: &[u8]) -> Option<Vec<u8>> {
        let iv: [u8; 16] = try_random()?;
        let mut out = MAGIC.to_vec();
        out.extend(iv);
        out.extend(self.aes(false, &iv, plain)?);
        let mac = self.mac(&out);
        out.extend(mac);
        Some(out)
    }

    pub fn seal(&self, plain: &[u8]) -> Vec<u8> {
        self.try_seal(plain).expect("encryption failed")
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

    /// Fixed values from an independent PBKDF2/HMAC implementation: the same on every system.
    #[test]
    fn derives_the_same_key_everywhere() {
        let salt: [u8; 16] = std::array::from_fn(|i| i as u8);
        let key = Key::derive("geheim", salt);
        let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
        assert_eq!(hex(&key.enc), "ad8f54e4549cadae456e2bbfddb46078be8cf594ad6d971b87d5a8d78a93b6a7");
        assert_eq!(hex(&key.mac), "61762efc8a95e9047a8451708117607f0a16f3a36e7b97f457f4868cfe57f047");
        assert_eq!(hex(&key.mac(b"abc")), "54b7707dc6bca4864f492daa5c37d41efc0116409f69d331146c501979be4755");
    }
}
