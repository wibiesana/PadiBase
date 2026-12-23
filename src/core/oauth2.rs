//! OAuth2 provider presets, code exchange, and user profile normalization.

use serde_json::{json, Value};
use std::time::Duration;

use crate::core::env::Env;
use crate::core::schema::OAuth2ProviderConfig;

#[derive(Debug, Clone)]
pub struct ResolvedOAuth2Provider {
    pub name: String,
    pub display_name: String,
    pub client_id: String,
    pub client_secret: String,
    pub auth_url: String,
    pub token_url: String,
    pub user_api_url: String,
    pub scopes: String,
    pub pkce: bool,
}

#[derive(Debug, Clone)]
pub struct OAuth2UserInfo {
    pub provider_id: String,
    pub email: String,
    pub email_verified: bool,
    pub name: String,
    pub username: String,
    pub avatar_url: String,
    pub raw_user: Value,
}

fn non_empty_or<'a>(primary: &'a str, fallback: &'a str) -> String {
    let trimmed = primary.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn resolve_provider(cfg: &OAuth2ProviderConfig) -> ResolvedOAuth2Provider {
    let name_lower = cfg.name.trim().to_ascii_lowercase();
    let (def_display, def_auth, def_token, def_user, def_scopes) = match name_lower.as_str() {
        "apple" => (
            "Apple",
            "https://appleid.apple.com/auth/authorize",
            "https://appleid.apple.com/auth/token",
            "",
            "name email",
        ),
        "google" => (
            "Google",
            "https://accounts.google.com/o/oauth2/v2/auth",
            "https://oauth2.googleapis.com/token",
            "https://www.googleapis.com/oauth2/v2/userinfo",
            "openid email profile",
        ),
        "microsoft" => (
            "Microsoft",
            "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
            "https://login.microsoftonline.com/common/oauth2/v2.0/token",
            "https://graph.microsoft.com/v1.0/me",
            "openid email profile User.Read",
        ),
        "yandex" => (
            "Yandex",
            "https://oauth.yandex.com/authorize",
            "https://oauth.yandex.com/token",
            "https://login.yandex.ru/info?format=json",
            "login:email login:info login:avatar",
        ),
        "facebook" => (
            "Facebook",
            "https://www.facebook.com/v19.0/dialog/oauth",
            "https://graph.facebook.com/v19.0/oauth/access_token",
            "https://graph.facebook.com/me?fields=id,name,email,picture",
            "email public_profile",
        ),
        "github" => (
            "GitHub",
            "https://github.com/login/oauth/authorize",
            "https://github.com/login/oauth/access_token",
            "https://api.github.com/user",
            "read:user user:email",
        ),
        "gitlab" => (
            "GitLab",
            "https://gitlab.com/oauth/authorize",
            "https://gitlab.com/oauth/token",
            "https://gitlab.com/api/v4/user",
            "read_user openid email profile",
        ),
        "bitbucket" => (
            "Bitbucket",
            "https://bitbucket.org/site/oauth2/authorize",
            "https://bitbucket.org/site/oauth2/access_token",
            "https://api.bitbucket.org/2.0/user",
            "account email",
        ),
        "discord" => (
            "Discord",
            "https://discord.com/api/oauth2/authorize",
            "https://discord.com/api/oauth2/token",
            "https://discord.com/api/users/@me",
            "identify email",
        ),
        "twitter" => (
            "X/Twitter",
            "https://twitter.com/i/oauth2/authorize",
            "https://api.twitter.com/2/oauth2/token",
            "https://api.twitter.com/2/users/me?user.fields=profile_image_url",
            "tweet.read users.read",
        ),
        "spotify" => (
            "Spotify",
            "https://accounts.spotify.com/authorize",
            "https://accounts.spotify.com/api/token",
            "https://api.spotify.com/v1/me",
            "user-read-email user-read-private",
        ),
        "slack" => (
            "Slack",
            "https://slack.com/openid/connect/authorize",
            "https://slack.com/api/openid.connect.token",
            "https://slack.com/api/openid.connect.userInfo",
            "openid email profile",
        ),
        "twitch" => (
            "Twitch",
            "https://id.twitch.tv/oauth2/authorize",
            "https://id.twitch.tv/oauth2/token",
            "https://api.twitch.tv/helix/users",
            "user:read:email",
        ),
        "linkedin" => (
            "LinkedIn",
            "https://www.linkedin.com/oauth/v2/authorization",
            "https://www.linkedin.com/oauth/v2/accessToken",
            "https://api.linkedin.com/v2/userinfo",
            "openid profile email",
        ),
        "kakao" => (
            "Kakao",
            "https://kauth.kakao.com/oauth/authorize",
            "https://kauth.kakao.com/oauth/token",
            "https://kapi.kakao.com/v2/user/me",
            "profile_nickname profile_image account_email",
        ),
        _ => (cfg.name.trim(), "", "", "", ""),
    };

    ResolvedOAuth2Provider {
        name: name_lower,
        display_name: non_empty_or(&cfg.display_name, def_display),
        client_id: cfg.client_id.trim().to_string(),
        client_secret: cfg.client_secret.trim().to_string(),
        auth_url: non_empty_or(&cfg.auth_url, def_auth),
        token_url: non_empty_or(&cfg.token_url, def_token),
        user_api_url: non_empty_or(&cfg.user_api_url, def_user),
        scopes: non_empty_or(&cfg.scopes, def_scopes),
        pkce: cfg.pkce,
    }
}

/// Public provider representation safe to return from `GET .../auth-methods`.
/// Never exposes `clientSecret`.
pub fn public_provider_json(cfg: &OAuth2ProviderConfig) -> Value {
    let r = resolve_provider(cfg);
    json!({
        "name": r.name,
        "displayName": r.display_name,
        "clientId": r.client_id,
        "authUrl": r.auth_url,
        "scopes": r.scopes,
        "pkce": r.pkce,
    })
}

fn validate_provider_url(url: &str) -> Result<(), String> {
    let lower = url.trim().to_ascii_lowercase();
    if lower.starts_with("https://") {
        return Ok(());
    }
    if !Env::is_production()
        && (lower.starts_with("http://localhost") || lower.starts_with("http://127.0.0.1"))
    {
        return Ok(());
    }
    Err(format!("Invalid OAuth2 endpoint URL: '{}'", url))
}

fn encode_form_component(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => {
                out.push('%');
                out.push(char::from(b"0123456789ABCDEF"[(b >> 4) as usize]));
                out.push(char::from(b"0123456789ABCDEF"[(b & 0x0f) as usize]));
            }
        }
    }
    out
}

fn build_form_body(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(k, v)| format!("{}={}", encode_form_component(k), encode_form_component(v)))
        .collect::<Vec<_>>()
        .join("&")
}

fn val_to_string(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

pub async fn exchange_code_and_fetch_user(
    provider: &ResolvedOAuth2Provider,
    code: &str,
    redirect_url: &str,
    code_verifier: Option<&str>,
) -> Result<OAuth2UserInfo, String> {
    if provider.token_url.is_empty() || provider.user_api_url.is_empty() {
        return Err(format!(
            "OAuth2 provider '{}' is missing tokenUrl or userApiUrl.",
            provider.name
        ));
    }
    validate_provider_url(&provider.token_url)?;
    validate_provider_url(&provider.user_api_url)?;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent("PadiBase")
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {}", e))?;

    let mut form_pairs: Vec<(&str, &str)> = vec![
        ("grant_type", "authorization_code"),
        ("client_id", &provider.client_id),
        ("client_secret", &provider.client_secret),
        ("code", code),
        ("redirect_uri", redirect_url),
    ];
    if let Some(verifier) = code_verifier.map(str::trim).filter(|s| !s.is_empty()) {
        form_pairs.push(("code_verifier", verifier));
    }
    let body = build_form_body(&form_pairs);

    let token_resp = client
        .post(&provider.token_url)
        .header("Accept", "application/json")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .map_err(|e| format!("Failed to exchange OAuth2 code: {}", e))?;

    let token_status = token_resp.status();
    let token_json: Value = token_resp
        .json()
        .await
        .map_err(|e| format!("Invalid OAuth2 token response: {}", e))?;

    if !token_status.is_success() {
        let msg = token_json
            .get("error_description")
            .or_else(|| token_json.get("error"))
            .and_then(|v| v.as_str())
            .unwrap_or("OAuth2 token exchange failed.");
        return Err(msg.to_string());
    }

    let access_token = token_json
        .get("access_token")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "OAuth2 provider did not return an access_token.".to_string())?;

    let user_resp = client
        .get(&provider.user_api_url)
        .bearer_auth(access_token)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("Failed to fetch OAuth2 user profile: {}", e))?;

    let user_status = user_resp.status();
    let raw_user: Value = user_resp
        .json()
        .await
        .map_err(|e| format!("Invalid OAuth2 user profile response: {}", e))?;

    if !user_status.is_success() {
        return Err(format!(
            "OAuth2 user profile request failed with HTTP {}.",
            user_status.as_u16()
        ));
    }

    let provider_id = val_to_string(raw_user.get("id").or_else(|| raw_user.get("sub")));
    if provider_id.is_empty() {
        return Err("OAuth2 provider did not return a user ID.".to_string());
    }

    let mut email = val_to_string(raw_user.get("email"));
    let mut email_verified = raw_user
        .get("verified_email")
        .or_else(|| raw_user.get("email_verified"))
        .or_else(|| raw_user.get("verified"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    // GitHub may omit private email from `/user`; query `/user/emails` to retrieve primary verified email.
    if provider.name == "github" && email.is_empty() {
        if let Ok(emails_resp) = client
            .get("https://api.github.com/user/emails")
            .bearer_auth(access_token)
            .header("Accept", "application/json")
            .send()
            .await
        {
            if emails_resp.status().is_success() {
                if let Ok(Value::Array(items)) = emails_resp.json::<Value>().await {
                    let chosen = items
                        .iter()
                        .find(|it| {
                            it.get("primary").and_then(|v| v.as_bool()).unwrap_or(false)
                                && it.get("verified").and_then(|v| v.as_bool()).unwrap_or(false)
                        })
                        .or_else(|| {
                            items
                                .iter()
                                .find(|it| it.get("verified").and_then(|v| v.as_bool()).unwrap_or(false))
                        });
                    if let Some(entry) = chosen {
                        email = val_to_string(entry.get("email"));
                        email_verified = entry
                            .get("verified")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                    }
                }
            }
        }
    }

    let name = match provider.name.as_str() {
        "discord" => non_empty_or(
            &val_to_string(raw_user.get("global_name")),
            &val_to_string(raw_user.get("username")),
        ),
        _ => non_empty_or(
            &val_to_string(raw_user.get("name")),
            &val_to_string(raw_user.get("login")),
        ),
    };

    let username = match provider.name.as_str() {
        "github" => val_to_string(raw_user.get("login")),
        "discord" => val_to_string(raw_user.get("username")),
        _ => val_to_string(raw_user.get("preferred_username")),
    };

    let avatar_url = match provider.name.as_str() {
        "discord" => {
            let hash = val_to_string(raw_user.get("avatar"));
            if hash.is_empty() {
                String::new()
            } else {
                let ext = if hash.starts_with("a_") { "gif" } else { "png" };
                format!(
                    "https://cdn.discordapp.com/avatars/{}/{}.{}",
                    provider_id, hash, ext
                )
            }
        }
        _ => val_to_string(raw_user.get("avatar_url").or_else(|| raw_user.get("picture"))),
    };

    Ok(OAuth2UserInfo {
        provider_id,
        email,
        email_verified,
        name,
        username,
        avatar_url,
        raw_user,
    })
}
