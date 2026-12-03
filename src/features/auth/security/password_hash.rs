use argon2::Argon2;
use argon2::password_hash::PasswordHasher;

use crate::features::auth::error::AuthError;
use crate::features::auth::model::Password;

pub(crate) async fn hash_password(password: Password) -> Result<String, AuthError> {
    let hash = tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_str().as_bytes())
            .map(|hash| hash.to_string())
    })
    .await??;
    Ok(hash)
}
