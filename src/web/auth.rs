//! Anmeldung des Live-Webservers: Passwort-Hash, Sitzungskennungen, Begrenzung falscher Versuche.

use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};

const ROUNDS: u32 = 100_000;

pub fn random_hex(bytes: usize) -> String {
    let mut b = vec![0u8; bytes];
    getrandom::getrandom(&mut b).expect("Zufallszahlen nicht verfügbar");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Salz und Hash eines neuen Passworts.
pub fn new_password(pw: &str) -> (String, String) {
    let salt = random_hex(16);
    let hash = hash_password(&salt, pw);
    (salt, hash)
}

/// SHA-256, 100 000-mal verkettet mit dem Salz. Kein Ersatz für ein Passwortverfahren wie Argon2,
/// bremst aber das Raten merklich; das Passwort steht nie im Klartext in der Bibliothek.
pub fn hash_password(salt: &str, pw: &str) -> String {
    let mut h = Sha256::digest([salt.as_bytes(), b":", pw.as_bytes()].concat());
    for _ in 0..ROUNDS {
        h = Sha256::digest([&h[..], salt.as_bytes()].concat());
    }
    h.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn ct_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut d = (a.len() != b.len()) as u8;
    for i in 0..a.len().max(b.len()) {
        d |= a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0);
    }
    d == 0
}

pub fn verify(salt: &str, hash: &str, pw: &str) -> bool {
    !hash.is_empty() && ct_eq(&hash_password(salt, pw), hash)
}

/// Pro Adresse höchstens 5 falsche Anmeldungen in 5 Minuten, danach eine Minute Sperre.
#[derive(Default)]
pub struct Limiter {
    map: HashMap<IpAddr, (u32, Instant, Option<Instant>)>,
}

impl Limiter {
    pub fn blocked(&mut self, ip: IpAddr, now: Instant) -> bool {
        match self.map.get(&ip) {
            Some((_, _, Some(until))) if now < *until => true,
            _ => false,
        }
    }
    pub fn fail(&mut self, ip: IpAddr, now: Instant) {
        let e = self.map.entry(ip).or_insert((0, now, None));
        if now.duration_since(e.1) > Duration::from_secs(300) || e.2.is_some_and(|u| now >= u) {
            *e = (0, now, None);
        }
        e.0 += 1;
        if e.0 >= 5 {
            e.2 = Some(now + Duration::from_secs(60));
        }
        if self.map.len() > 4096 {
            self.map.retain(|_, v| now.duration_since(v.1) < Duration::from_secs(300));
        }
    }
    pub fn ok(&mut self, ip: IpAddr) {
        self.map.remove(&ip);
    }
}

/// Angemeldete Browser (Cookie-Kennungen).
#[derive(Default)]
pub struct Tokens {
    map: HashMap<String, Instant>,
}

impl Tokens {
    pub fn grant(&mut self, now: Instant) -> String {
        self.map.retain(|_, t| *t > now);
        let t = random_hex(32);
        self.map.insert(t.clone(), now + Duration::from_secs(12 * 3600));
        t
    }
    pub fn valid(&self, t: &str, now: Instant) -> bool {
        self.map.get(t).is_some_and(|e| *e > now)
    }
    pub fn revoke_all(&mut self) {
        self.map.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_roundtrip() {
        let (s, h) = new_password("geheim");
        assert!(verify(&s, &h, "geheim"));
        assert!(!verify(&s, &h, "Geheim"));
        assert!(!verify(&s, "", ""));
        assert_ne!(new_password("geheim").1, h, "Salz unterscheidet");
    }

    #[test]
    fn limiter_blocks_after_five_failures_and_recovers() {
        let mut l = Limiter::default();
        let ip: IpAddr = "10.0.0.2".parse().unwrap();
        let t0 = Instant::now();
        for _ in 0..4 {
            l.fail(ip, t0);
            assert!(!l.blocked(ip, t0));
        }
        l.fail(ip, t0);
        assert!(l.blocked(ip, t0));
        assert!(!l.blocked("10.0.0.3".parse().unwrap(), t0));
        assert!(!l.blocked(ip, t0 + Duration::from_secs(61)));
    }

    #[test]
    fn tokens_expire() {
        let mut t = Tokens::default();
        let now = Instant::now();
        let k = t.grant(now);
        assert!(t.valid(&k, now));
        assert!(!t.valid("x", now));
        assert!(!t.valid(&k, now + Duration::from_secs(13 * 3600)));
    }
}
