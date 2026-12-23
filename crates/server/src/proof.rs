//! What worlds and players show each other, so that nobody in between can pass for either of them. What exactly is signed is in
//! `hm_protocol`, see [`hm_protocol::oath`].

use ring::{
    hmac, pbkdf2,
    signature::{ED25519, Ed25519KeyPair, KeyPair, UnparsedPublicKey},
};
use sha2::{Digest, Sha256};
use std::{
    num::NonZeroU32,
    sync::{Arc, OnceLock},
};

/// How slow it is to try a password: about a fifth of a second.
const ROUNDS: NonZeroU32 = NonZeroU32::new(600_000).unwrap();

/// Random, and kept in the save. Whoever has that is the host of this world.
pub type WorldSeed = [u8; 32];

pub struct WorldKey(Ed25519KeyPair);

impl WorldKey {
    pub fn new(seed: &WorldSeed) -> Self {
        Self(Ed25519KeyPair::from_seed_unchecked(seed).expect("any 32 bytes are a seed"))
    }

    /// What tells this world from all others.
    pub fn number(&self) -> [u8; 32] {
        self.0.public_key().as_ref().try_into().expect("keys have 32 bytes")
    }

    pub fn sign(&self, words: &[u8]) -> Vec<u8> {
        self.0.sign(words).as_ref().to_vec()
    }
}

/// Whether the owner of `key` has signed these words.
pub fn has_signed(key: &[u8; 32], words: &[u8], signature: &[u8]) -> bool {
    UnparsedPublicKey::new(&ED25519, key).verify(words, signature).is_ok()
}

/// The password of a world. Never kept as it was typed.
#[derive(Clone)]
pub struct Password {
    digest: [u8; 32],
    watchword: Arc<OnceLock<Watchword>>,
}

impl Password {
    pub fn new(typed: &str) -> Self {
        Self {
            digest: Sha256::digest(typed).into(),
            watchword: Arc::default(),
        }
    }

    pub fn is(&self, typed: &str) -> bool {
        // Digests, so how long this takes says nothing about the password.
        self.digest == *Sha256::digest(typed)
    }

    /// Slow the first time.
    pub fn key(&self, world: &[u8; 32]) -> Watchword {
        self.watchword
            .get_or_init(|| Watchword::from_digest(&self.digest, world))
            .clone()
    }
}

/// Shows that somebody knows the password, without telling it to whoever asks.
#[derive(Clone)]
pub struct Watchword(hmac::Key);

impl Watchword {
    /// Slow, so that trying many is.
    pub fn new(typed: &str, world: &[u8; 32]) -> Self {
        Self::from_digest(&Sha256::digest(typed).into(), world)
    }

    fn from_digest(digest: &[u8; 32], world: &[u8; 32]) -> Self {
        let mut key = [0; 32];
        pbkdf2::derive(pbkdf2::PBKDF2_HMAC_SHA256, ROUNDS, world, digest, &mut key);
        Self(hmac::Key::new(hmac::HMAC_SHA256, &key))
    }

    /// See [`hm_protocol::watchword`].
    pub fn say(&self, words: &[u8]) -> Vec<u8> {
        hmac::sign(&self.0, words).as_ref().to_vec()
    }

    pub fn is(&self, words: &[u8], said: &[u8]) -> bool {
        hmac::verify(&self.0, words, said).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwords_and_watchwords() {
        let (world, other) = ([1; 32], [2; 32]);
        let p = Password::new("moss");
        assert!(p.is("moss") && !p.is("Moss"));
        let said = Watchword::new("moss", &world).say(b"words");
        assert!(p.key(&world).is(b"words", &said));
        assert!(!p.key(&world).is(b"other words", &said));
        assert!(
            !Watchword::new("moss", &other).is(b"words", &said),
            "of no use elsewhere"
        );
        assert!(!Watchword::new("fern", &world).is(b"words", &said));
    }

    #[test]
    fn worlds_sign() {
        let world = WorldKey::new(&[3; 32]);
        let signature = world.sign(b"words");
        assert!(has_signed(&world.number(), b"words", &signature));
        assert!(!has_signed(&world.number(), b"word", &signature));
        assert!(!has_signed(&WorldKey::new(&[4; 32]).number(), b"words", &signature));
    }
}
