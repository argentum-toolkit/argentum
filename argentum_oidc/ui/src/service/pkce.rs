use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::{RngExt, distr::Alphanumeric};
use sha2::{Digest, Sha256};
use web_sys::{Storage, window};

const CODE_VERIFIER_KEY_PREFIX: &str = "oauth_code_verifier:";

pub fn start_pkce_flow() -> Result<(String, String), String> {
    let mut rng = rand::rng();
    let state: String = (&mut rng)
        .sample_iter(Alphanumeric)
        .take(32)
        .map(char::from)
        .collect();
    let code_verifier: String = (&mut rng)
        .sample_iter(Alphanumeric)
        .take(64)
        .map(char::from)
        .collect();
    let code_challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(code_verifier.as_bytes()));

    let storage = session_storage()?;
    storage
        .set_item(
            &format!("{CODE_VERIFIER_KEY_PREFIX}{state}"),
            &code_verifier,
        )
        .map_err(|e| format!("Can't save OAuth transaction: {e:?}"))?;

    Ok((state, code_challenge))
}

pub fn take_code_verifier(expected_state: &str) -> Result<String, String> {
    let storage = session_storage()?;
    let verifier_key = format!("{CODE_VERIFIER_KEY_PREFIX}{expected_state}");
    let code_verifier = storage
        .get_item(&verifier_key)
        .map_err(|e| format!("Can't read PKCE verifier: {e:?}"))?;
    storage
        .remove_item(&verifier_key)
        .map_err(|e| format!("Can't clear OAuth transaction: {e:?}"))?;

    code_verifier.ok_or_else(|| "OAuth state validation failed or PKCE verifier is missing".into())
}

fn session_storage() -> Result<Storage, String> {
    window()
        .ok_or_else(|| "Browser window is unavailable".to_string())?
        .session_storage()
        .map_err(|e| format!("Can't access browser session storage: {e:?}"))?
        .ok_or_else(|| "Browser session storage is unavailable".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_challenge_uses_sha256_and_base64url_without_padding() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));

        assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }
}
