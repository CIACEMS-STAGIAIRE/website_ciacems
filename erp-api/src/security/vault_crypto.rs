//! Cryptography of the personal vault.
//!
//! - A random 256-bit data key encrypts every item (XChaCha20-Poly1305).
//! - The data key is stored wrapped by a key derived from the vault passphrase, and
//!   again by a key derived from the recovery code (Argon2id, with the server's
//!   VAULT_KEY as Argon2 secret: the database alone cannot be attacked offline).
//! - During a session, the data key is kept in memory wrapped by a key derived from the
//!   PIN, so the PIN alone reopens the vault after it locks itself.
//! - Every ciphertext is bound to its owner (and item) through associated data, so rows
//!   cannot be swapped between users or items.

use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{PasswordHasher as _, PasswordVerifier as _, phc::PasswordHash},
};
use chacha20poly1305::{
    Key, KeyInit, XChaCha20Poly1305, XNonce,
    aead::{Aead, Payload},
};
use uuid::Uuid;
use zeroize::Zeroizing;

pub type DataKey = Zeroizing<[u8; 32]>;

const NONCE_LEN: usize = 24;
pub const SALT_LEN: usize = 16;

/// Alphabet of recovery codes (Crockford base32: no I, L, O, U).
const CODE_ALPHABET: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

#[derive(Clone)]
pub struct VaultCrypto {
    secret: &'static [u8],
    /// Passphrase and recovery code: deliberately slow.
    strong: Params,
    /// PIN wrap kept in memory and PIN hash.
    quick: Params,
}

impl VaultCrypto {
    /// `memory_mib` sets the cost of the strong derivation (64 MiB in production).
    pub fn new(secret: Vec<u8>, memory_mib: u32) -> anyhow::Result<Self> {
        let secret: &'static [u8] = Box::leak(secret.into_boxed_slice());
        let strong = Params::new(memory_mib * 1024, 3, 1, Some(32)).map_err(|e| anyhow::anyhow!("argon2: {e}"))?;
        let quick_mib = memory_mib.min(19);
        let quick = Params::new(quick_mib * 1024, 2, 1, Some(32)).map_err(|e| anyhow::anyhow!("argon2: {e}"))?;
        Ok(Self { secret, strong, quick })
    }

    fn argon2(&self, params: Params) -> Argon2<'static> {
        Argon2::new_with_secret(self.secret, Algorithm::Argon2id, Version::V0x13, params).expect("secret length checked at startup")
    }

    fn derive(&self, input: &[u8], salt: &[u8], params: Params) -> DataKey {
        let mut out = Zeroizing::new([0u8; 32]);
        self.argon2(params).hash_password_into(input, salt, &mut out[..]).expect("valid argon2 parameters");
        out
    }

    pub fn derive_strong(&self, input: &[u8], salt: &[u8]) -> DataKey {
        self.derive(input, salt, self.strong.clone())
    }

    pub fn derive_quick(&self, input: &[u8], salt: &[u8]) -> DataKey {
        self.derive(input, salt, self.quick.clone())
    }

    pub fn hash_pin(&self, pin: &str) -> anyhow::Result<String> {
        Ok(self
            .argon2(self.quick.clone())
            .hash_password(pin.as_bytes())
            .map_err(|e| anyhow::anyhow!("argon2 hash: {e}"))?
            .to_string())
    }

    pub fn verify_pin(&self, pin: &str, stored: &str) -> bool {
        let Ok(parsed) = PasswordHash::new(stored) else { return false };
        self.argon2(self.quick.clone()).verify_password(pin.as_bytes(), &parsed).is_ok()
    }
}

pub fn random_key() -> DataKey {
    let mut k = Zeroizing::new([0u8; 32]);
    rand::fill(&mut k[..]);
    k
}

pub fn random_salt() -> [u8; SALT_LEN] {
    let mut s = [0u8; SALT_LEN];
    rand::fill(&mut s[..]);
    s
}

fn cipher(key: &[u8; 32]) -> XChaCha20Poly1305 {
    XChaCha20Poly1305::new(&Key::from(*key))
}

/// Encrypts and returns nonce || ciphertext.
pub fn seal(key: &[u8; 32], plaintext: &[u8], aad: &[u8]) -> Vec<u8> {
    let mut nonce = [0u8; NONCE_LEN];
    rand::fill(&mut nonce[..]);
    let ct = cipher(key)
        .encrypt(&XNonce::from(nonce), Payload { msg: plaintext, aad })
        .expect("encryption cannot fail for in-memory buffers");
    let mut out = Vec::with_capacity(NONCE_LEN + ct.len());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    out
}

/// Decrypts nonce || ciphertext. None when the key is wrong or the data was altered.
pub fn open(key: &[u8; 32], sealed: &[u8], aad: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    if sealed.len() < NONCE_LEN {
        return None;
    }
    let (nonce, ct) = sealed.split_at(NONCE_LEN);
    let nonce: [u8; NONCE_LEN] = nonce.try_into().ok()?;
    cipher(key).decrypt(&XNonce::from(nonce), Payload { msg: ct, aad }).ok().map(Zeroizing::new)
}

pub fn wrap(kek: &[u8; 32], data_key: &[u8; 32], aad: &[u8]) -> Vec<u8> {
    seal(kek, data_key, aad)
}

pub fn unwrap(kek: &[u8; 32], wrapped: &[u8], aad: &[u8]) -> Option<DataKey> {
    let plain = open(kek, wrapped, aad)?;
    let arr: [u8; 32] = plain.as_slice().try_into().ok()?;
    Some(Zeroizing::new(arr))
}

pub fn aad_wrap(purpose: &str, user_id: Uuid) -> Vec<u8> {
    format!("ciacems-vault:{purpose}:{user_id}").into_bytes()
}

pub fn aad_item(user_id: Uuid, item_id: Uuid) -> Vec<u8> {
    format!("ciacems-vault:item:{user_id}:{item_id}").into_bytes()
}

/// 25 characters in 5 groups (125 bits), e.g. 7KQ2M-…
pub fn recovery_code() -> Zeroizing<String> {
    let mut bytes = [0u8; 25];
    rand::fill(&mut bytes[..]);
    let chars: Vec<char> = bytes.iter().map(|b| CODE_ALPHABET[(*b & 31) as usize] as char).collect();
    let groups: Vec<String> = chars.chunks(5).map(|c| c.iter().collect()).collect();
    bytes.fill(0);
    Zeroizing::new(groups.join("-"))
}

/// Accepts the code as typed: case, spaces and dashes do not matter, and the letters
/// people confuse with digits are mapped back.
pub fn normalize_recovery_code(input: &str) -> Zeroizing<String> {
    Zeroizing::new(
        input
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| match c.to_ascii_uppercase() {
                'O' => '0',
                'I' | 'L' => '1',
                other => other,
            })
            .collect(),
    )
}

/// PIN: 6 to 12 digits, not a single repeated digit, not a plain sequence.
pub fn validate_pin(pin: &str) -> Result<(), &'static str> {
    if !(6..=12).contains(&pin.len()) || !pin.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Le code PIN doit contenir de 6 à 12 chiffres.");
    }
    let b = pin.as_bytes();
    if b.iter().all(|c| *c == b[0]) {
        return Err("Le code PIN ne doit pas répéter un seul chiffre.");
    }
    let up = b.windows(2).all(|w| w[1] == w[0] + 1);
    let down = b.windows(2).all(|w| w[0] == w[1] + 1);
    if up || down {
        return Err("Le code PIN ne doit pas être une suite (123456, 987654…).");
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------
// Files: encrypted in chunks so they never have to sit whole in memory.
//
// Each chunk of 64 KiB is sealed on its own. Its nonce is a random 19-byte prefix (one per
// file), the chunk number (4 bytes) and a final flag (1 byte): chunks cannot be reordered,
// dropped, duplicated or cut off at the end without decryption failing.

pub const FILE_CHUNK: usize = 64 * 1024;
pub const FILE_TAG: usize = 16;
pub const FILE_PREFIX_LEN: usize = 19;

pub fn file_prefix() -> [u8; FILE_PREFIX_LEN] {
    let mut p = [0u8; FILE_PREFIX_LEN];
    rand::fill(&mut p[..]);
    p
}

fn chunk_nonce(prefix: &[u8; FILE_PREFIX_LEN], index: u32, last: bool) -> XNonce {
    let mut n = [0u8; NONCE_LEN];
    n[..FILE_PREFIX_LEN].copy_from_slice(prefix);
    n[FILE_PREFIX_LEN..FILE_PREFIX_LEN + 4].copy_from_slice(&index.to_be_bytes());
    n[NONCE_LEN - 1] = u8::from(last);
    XNonce::from(n)
}

pub fn seal_chunk(key: &[u8; 32], prefix: &[u8; FILE_PREFIX_LEN], index: u32, last: bool, plain: &[u8], aad: &[u8]) -> Vec<u8> {
    cipher(key)
        .encrypt(&chunk_nonce(prefix, index, last), Payload { msg: plain, aad })
        .expect("encryption cannot fail for in-memory buffers")
}

pub fn open_chunk(key: &[u8; 32], prefix: &[u8; FILE_PREFIX_LEN], index: u32, last: bool, sealed: &[u8], aad: &[u8]) -> Option<Vec<u8>> {
    cipher(key).decrypt(&chunk_nonce(prefix, index, last), Payload { msg: sealed, aad }).ok()
}

/// Number of chunks of a stored file, from its size on disk.
pub fn file_chunks(stored_bytes: u64) -> u64 {
    stored_bytes.div_ceil((FILE_CHUNK + FILE_TAG) as u64)
}

pub fn aad_file(user_id: Uuid, file_id: Uuid) -> Vec<u8> {
    format!("ciacems-vault:file:{user_id}:{file_id}").into_bytes()
}

pub fn aad_file_meta(user_id: Uuid, file_id: Uuid) -> Vec<u8> {
    format!("ciacems-vault:filemeta:{user_id}:{file_id}").into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crypto() -> VaultCrypto {
        VaultCrypto::new(b"server-secret".to_vec(), 1).unwrap()
    }

    #[test]
    fn wrap_roundtrip_and_binding() {
        let c = crypto();
        let user = Uuid::new_v4();
        let dk = random_key();
        let salt = random_salt();
        let kek = c.derive_strong(b"une phrase secrete", &salt);
        let wrapped = wrap(&kek, &dk, &aad_wrap("pass", user));
        assert_eq!(*unwrap(&kek, &wrapped, &aad_wrap("pass", user)).unwrap(), *dk);
        // Wrong passphrase, other user, other purpose: refused.
        let bad = c.derive_strong(b"une autre phrase", &salt);
        assert!(unwrap(&bad, &wrapped, &aad_wrap("pass", user)).is_none());
        assert!(unwrap(&kek, &wrapped, &aad_wrap("pass", Uuid::new_v4())).is_none());
        assert!(unwrap(&kek, &wrapped, &aad_wrap("recovery", user)).is_none());
    }

    #[test]
    fn server_secret_is_part_of_the_key() {
        let salt = random_salt();
        let a = crypto().derive_strong(b"phrase", &salt);
        let b = VaultCrypto::new(b"other-secret".to_vec(), 1).unwrap().derive_strong(b"phrase", &salt);
        assert_ne!(*a, *b);
    }

    #[test]
    fn tampering_is_detected() {
        let k = random_key();
        let mut sealed = seal(&k, b"mot de passe banque", b"aad");
        assert_eq!(open(&k, &sealed, b"aad").unwrap().as_slice(), b"mot de passe banque");
        let last = sealed.len() - 1;
        sealed[last] ^= 1;
        assert!(open(&k, &sealed, b"aad").is_none());
    }

    #[test]
    fn pin_hash_and_rules() {
        let c = crypto();
        let h = c.hash_pin("482913").unwrap();
        assert!(c.verify_pin("482913", &h));
        assert!(!c.verify_pin("482914", &h));
        assert!(validate_pin("482913").is_ok());
        for bad in ["1234", "111111", "123456", "987654", "12a456", "1234567890123"] {
            assert!(validate_pin(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn recovery_codes() {
        let code = recovery_code();
        assert_eq!(code.len(), 29);
        assert_ne!(*code, *recovery_code());
        let typed = code.to_lowercase().replace('-', " ");
        assert_eq!(*normalize_recovery_code(&typed), code.replace('-', ""));
        assert_eq!(*normalize_recovery_code("oil-0"), "0110");
    }

    #[test]
    fn file_chunks_roundtrip_and_tamper() {
        let key = random_key();
        let prefix = file_prefix();
        let (user, file) = (Uuid::new_v4(), Uuid::new_v4());
        let aad = aad_file(user, file);
        let data: Vec<u8> = (0..FILE_CHUNK * 2 + 10).map(|i| (i % 251) as u8).collect();
        let chunks: Vec<&[u8]> = data.chunks(FILE_CHUNK).collect();
        let sealed: Vec<Vec<u8>> =
            chunks.iter().enumerate().map(|(i, c)| seal_chunk(&key, &prefix, i as u32, i == chunks.len() - 1, c, &aad)).collect();
        let stored: usize = sealed.iter().map(Vec::len).sum();
        assert_eq!(file_chunks(stored as u64), 3);
        let mut back = Vec::new();
        for (i, s) in sealed.iter().enumerate() {
            back.extend(open_chunk(&key, &prefix, i as u32, i == sealed.len() - 1, s, &aad).unwrap());
        }
        assert_eq!(back, data);
        // Cut off after the first chunk: it is not marked final, so it does not open as such.
        assert!(open_chunk(&key, &prefix, 0, true, &sealed[0], &aad).is_none());
        // Swapped chunks or another file: refused.
        assert!(open_chunk(&key, &prefix, 0, false, &sealed[1], &aad).is_none());
        assert!(open_chunk(&key, &prefix, 0, false, &sealed[0], &aad_file(user, Uuid::new_v4())).is_none());
    }
}
