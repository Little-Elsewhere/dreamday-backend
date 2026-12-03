use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, TimeDelta, Utc};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::features::auth::db::users as db;
use crate::features::auth::model::{NewEmailToken, TokenPurpose};

const EMAIL_TOKEN_LIFETIME: TimeDelta = TimeDelta::minutes(15);

pub async fn issue_verification_token(
    conn: &mut PgConnection,
    user_id: Uuid,
    now: DateTime<Utc>,
) -> Result<String, sqlx::Error> {
    db::revoke_email_tokens(conn, user_id, TokenPurpose::VerifyEmail, now).await?;
    let (token, token_hash) = generate_token();
    let email_token = NewEmailToken {
        user_id,
        purpose: TokenPurpose::VerifyEmail,
        token_hash,
        created_at: now,
        expires_at: now + EMAIL_TOKEN_LIFETIME,
    };
    db::insert_email_token(conn, &email_token).await?;
    Ok(token)
}

fn generate_token() -> (String, Vec<u8>) {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("the operating system provides random bytes");
    let token = URL_SAFE_NO_PAD.encode(bytes);
    let hash = Sha256::digest(token.as_bytes()).to_vec();
    (token, hash)
}
