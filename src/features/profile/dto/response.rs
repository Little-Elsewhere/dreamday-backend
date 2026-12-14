use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::features::auth::Account;

#[derive(Serialize)]
pub(crate) struct MeResponse {
    pub(crate) id: Uuid,
    pub(crate) email: String,
    pub(crate) display_name: String,
    pub(crate) avatar_url: Option<String>,
    pub(crate) created_at: DateTime<Utc>,
}

impl MeResponse {
    pub(crate) fn new(account: Account, media_public_url: &str) -> MeResponse {
        MeResponse {
            avatar_url: avatar_url(account.avatar_key.as_deref(), media_public_url),
            id: account.id,
            email: account.email,
            display_name: account.display_name,
            created_at: account.created_at,
        }
    }
}

#[derive(Serialize)]
pub(crate) struct PublicProfile {
    pub(crate) display_name: String,
    pub(crate) avatar_url: Option<String>,
}

impl PublicProfile {
    pub(crate) fn new(account: Account, media_public_url: &str) -> PublicProfile {
        PublicProfile {
            avatar_url: avatar_url(account.avatar_key.as_deref(), media_public_url),
            display_name: account.display_name,
        }
    }
}

fn avatar_url(avatar_key: Option<&str>, media_public_url: &str) -> Option<String> {
    avatar_key.map(|key| format!("{media_public_url}/{key}"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn user_profile_s14_a_public_profile_has_only_the_name_and_the_avatar() {
        let profile = PublicProfile {
            display_name: "An".to_string(),
            avatar_url: Some("https://media.example/avatars/a.webp".to_string()),
        };

        assert_eq!(
            serde_json::to_value(profile).unwrap(),
            json!({ "display_name": "An", "avatar_url": "https://media.example/avatars/a.webp" })
        );
    }

    #[test]
    fn the_avatar_url_is_the_public_media_url_plus_the_key() {
        assert_eq!(
            avatar_url(Some("avatars/a.webp"), "https://media.example/public"),
            Some("https://media.example/public/avatars/a.webp".to_string())
        );
        assert_eq!(avatar_url(None, "https://media.example/public"), None);
    }
}
