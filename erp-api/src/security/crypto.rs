use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::RngExt;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// 256-bit random token, URL-safe. Sent to the browser or by email; only its hash is stored.
pub fn random_token() -> String {
    let mut bytes = [0u8; 32];
    rand::fill(&mut bytes[..]);
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn sha256(data: &[u8]) -> Vec<u8> {
    Sha256::digest(data).to_vec()
}

pub fn token_hash(token: &str) -> Vec<u8> {
    sha256(token.as_bytes())
}

/// Six-digit one-time code, uniformly distributed.
pub fn otp_code() -> String {
    let n: u32 = rand::rng().random_range(0..1_000_000);
    format!("{n:06}")
}

/// The code is bound to its challenge so a stored hash cannot be reused elsewhere.
pub fn otp_hash(challenge_token_hash: &[u8], code: &str) -> Vec<u8> {
    let mut h = Sha256::new();
    h.update(challenge_token_hash);
    h.update(b":");
    h.update(code.as_bytes());
    h.finalize().to_vec()
}

pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && bool::from(a.ct_eq(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_unique_and_long() {
        let a = random_token();
        let b = random_token();
        assert_ne!(a, b);
        assert_eq!(a.len(), 43);
    }

    #[test]
    fn otp_is_six_digits() {
        for _ in 0..200 {
            let c = otp_code();
            assert_eq!(c.len(), 6);
            assert!(c.chars().all(|ch| ch.is_ascii_digit()));
        }
    }

    #[test]
    fn otp_hash_depends_on_challenge() {
        assert_ne!(otp_hash(b"a", "123456"), otp_hash(b"b", "123456"));
        assert!(constant_time_eq(&otp_hash(b"a", "1"), &otp_hash(b"a", "1")));
    }
}
