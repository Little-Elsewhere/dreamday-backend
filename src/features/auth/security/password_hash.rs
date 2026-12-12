use std::sync::LazyLock;

use argon2::Argon2;
use argon2::password_hash::{Error as PasswordHashError, PasswordHasher, PasswordVerifier};

use crate::features::auth::error::AuthError;
use crate::features::auth::model::Password;
use crate::infra::cpu_limiter::CpuLimiter;

static DUMMY_PASSWORD_HASH: LazyLock<String> = LazyLock::new(|| {
    Argon2::default()
        .hash_password(b"dreamday-dummy-password")
        .expect("argon2 hashes a fixed password")
        .to_string()
});

pub(crate) async fn hash_password(
    limiter: &CpuLimiter,
    password: Password,
) -> Result<String, AuthError> {
    let hash = limiter
        .run(move || {
            Argon2::default()
                .hash_password(password.as_str().as_bytes())
                .map(|hash| hash.to_string())
        })
        .await??;
    Ok(hash)
}

pub(crate) async fn verify_password(
    limiter: &CpuLimiter,
    password: String,
    hash: Option<String>,
) -> Result<bool, AuthError> {
    let matches = limiter
        .run(move || {
            let has_account = hash.is_some();
            let hash = hash.unwrap_or_else(|| DUMMY_PASSWORD_HASH.clone());
            match Argon2::default().verify_password(password.as_bytes(), hash.as_str()) {
                Ok(()) => Ok(has_account),
                Err(PasswordHashError::PasswordInvalid) => Ok(false),
                Err(error) => Err(error),
            }
        })
        .await??;
    Ok(matches)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use tokio::sync::Semaphore;

    use super::*;

    fn limiter() -> CpuLimiter {
        CpuLimiter::new(Arc::new(Semaphore::new(1)), Duration::from_secs(5))
    }

    async fn hash(password: &str) -> String {
        hash_password(&limiter(), Password::parse(password).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn the_right_password_matches_its_hash() {
        let hash = hash("Dalat@2026").await;

        let matches = verify_password(&limiter(), "Dalat@2026".to_string(), Some(hash)).await;

        assert!(matches.unwrap());
    }

    #[tokio::test]
    async fn a_wrong_password_does_not_match() {
        let hash = hash("Dalat@2026").await;

        let matches = verify_password(&limiter(), "Wrong@2026".to_string(), Some(hash)).await;

        assert!(!matches.unwrap());
    }

    #[tokio::test]
    async fn no_password_matches_a_missing_account() {
        let matches =
            verify_password(&limiter(), "dreamday-dummy-password".to_string(), None).await;

        assert!(!matches.unwrap());
    }
}
