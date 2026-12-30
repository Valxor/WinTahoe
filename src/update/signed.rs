//! The signature of a release. `update.json` comes with `update.json.sig`: the hex ed25519 signature of its exact bytes, made
//! with the owner's private key (`winrust-sign`). The installer holds the public key only, so a file somebody swapped on the
//! way or on GitHub fails here and nothing is installed. Also a test target (no crate:: imports here).
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};

pub(crate) fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub(crate) fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

pub(crate) fn sha256_hex(data: &[u8]) -> String {
    hex(&Sha256::digest(data))
}

/// Whether `text` was signed by the owner of `key_hex`.
pub(crate) fn verify(text: &[u8], sig_hex: &str, key_hex: &str) -> Result<(), &'static str> {
    let key: [u8; 32] = unhex(key_hex.trim()).and_then(|k| k.try_into().ok()).ok_or("bad public key")?;
    let key = VerifyingKey::from_bytes(&key).map_err(|_| "bad public key")?;
    let sig: [u8; 64] = unhex(sig_hex.trim()).and_then(|s| s.try_into().ok()).ok_or("bad signature format")?;
    key.verify(text, &Signature::from_bytes(&sig)).map_err(|_| "the signature does not match")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn only_the_exact_text_signed_with_the_key_passes() {
        let k = SigningKey::from_bytes(&[7; 32]);
        let (text, public) = (b"{\"format\":1}", hex(k.verifying_key().as_bytes()));
        let sig = hex(&k.sign(text).to_bytes());
        assert!(verify(text, &format!("{sig}\r\n"), &format!("{public}\n")).is_ok());
        assert!(verify(b"{\"format\":2}", &sig, &public).is_err());
        assert!(verify(text, &sig, &hex(SigningKey::from_bytes(&[8; 32]).verifying_key().as_bytes())).is_err());
        assert!(verify(text, "", &public).is_err() && verify(text, &sig, "").is_err());
    }

    #[test]
    fn hex_goes_both_ways() {
        assert_eq!(unhex(&hex(&[0, 255, 16])), Some(vec![0, 255, 16]));
        assert_eq!((unhex("abc"), unhex("zz")), (None, None));
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }
}
