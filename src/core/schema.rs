use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CollectionType {
    Base,
    Auth,
    View,
}

impl Default for CollectionType {
    fn default() -> Self {
        CollectionType::Base
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    #[serde(alias = "string", alias = "varchar", alias = "char", alias = "uuid", alias = "text")]
    Text,
    #[serde(alias = "int", alias = "integer", alias = "bigint", alias = "smallint", alias = "tinyint", alias = "real", alias = "float", alias = "double", alias = "decimal", alias = "numeric")]
    Number,
    #[serde(alias = "boolean")]
    Bool,
    Email,
    Url,
    #[serde(alias = "datetime", alias = "timestamp", alias = "timestamptz", alias = "time")]
    Date,
    #[serde(alias = "enum")]
    Select,
    #[serde(alias = "jsonb")]
    Json,
    #[serde(alias = "blob", alias = "bytea", alias = "binary")]
    File,
    #[serde(alias = "fk", alias = "foreign_key")]
    Relation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaField {
    pub name: String,
    #[serde(rename = "type")]
    pub field_type: FieldType,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub unique: bool,
    #[serde(default)]
    pub options: serde_json::Value,
}

fn default_realtime() -> bool {
    true
}

fn default_true() -> bool {
    true
}

fn default_identity_fields() -> Vec<String> {
    vec!["email".to_string(), "username".to_string()]
}

fn default_otp_duration() -> u64 {
    180
}

fn default_otp_length() -> usize {
    6
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordAuthOptions {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(
        rename = "identityFields",
        alias = "identity_fields",
        default = "default_identity_fields"
    )]
    pub identity_fields: Vec<String>,
}

impl Default for PasswordAuthOptions {
    fn default() -> Self {
        Self {
            enabled: true,
            identity_fields: default_identity_fields(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OtpAuthOptions {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_otp_duration")]
    pub duration: u64,
    #[serde(default = "default_otp_length")]
    pub length: usize,
}

impl Default for OtpAuthOptions {
    fn default() -> Self {
        Self {
            enabled: false,
            duration: default_otp_duration(),
            length: default_otp_length(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuth2ProviderConfig {
    pub name: String,
    #[serde(rename = "displayName", alias = "display_name", default)]
    pub display_name: String,
    #[serde(rename = "clientId", alias = "client_id", default)]
    pub client_id: String,
    #[serde(rename = "clientSecret", alias = "client_secret", default)]
    pub client_secret: String,
    #[serde(rename = "authUrl", alias = "auth_url", default)]
    pub auth_url: String,
    #[serde(rename = "tokenUrl", alias = "token_url", default)]
    pub token_url: String,
    #[serde(rename = "userApiUrl", alias = "user_api_url", default)]
    pub user_api_url: String,
    #[serde(default)]
    pub scopes: String,
    #[serde(default = "default_true")]
    pub pkce: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OAuth2AuthOptions {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub providers: Vec<OAuth2ProviderConfig>,
}

fn default_mfa_duration() -> u64 {
    1800
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfaAuthOptions {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_mfa_duration")]
    pub duration: u64,
    #[serde(rename = "skipForOAuth2", alias = "skip_for_oauth2", default = "default_true")]
    pub skip_for_oauth2: bool,
}

impl Default for MfaAuthOptions {
    fn default() -> Self {
        Self {
            enabled: false,
            duration: default_mfa_duration(),
            skip_for_oauth2: true,
        }
    }
}

fn default_totp_issuer() -> String {
    "PadiBase".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TotpAuthOptions {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_totp_issuer")]
    pub issuer: String,
}

impl Default for TotpAuthOptions {
    fn default() -> Self {
        Self {
            enabled: false,
            issuer: default_totp_issuer(),
        }
    }
}

fn default_session_mode() -> String {
    "multi".to_string()
}

pub fn normalize_session_mode(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "single" => "single",
        "single_per_device" | "per_device" | "single-per-device" => "single_per_device",
        _ => "multi",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthOptions {
    #[serde(rename = "allowRegister", alias = "allow_register", default = "default_true")]
    pub allow_register: bool,
    #[serde(rename = "requireEmailVerification", alias = "require_email_verification", default)]
    pub require_email_verification: bool,
    #[serde(rename = "sendWelcomeEmail", alias = "send_welcome_email", default)]
    pub send_welcome_email: bool,
    #[serde(rename = "sessionMode", alias = "session_mode", default = "default_session_mode")]
    pub session_mode: String,
    #[serde(default)]
    pub password: PasswordAuthOptions,
    #[serde(default)]
    pub otp: OtpAuthOptions,
    #[serde(default)]
    pub totp: TotpAuthOptions,
    #[serde(default)]
    pub oauth2: OAuth2AuthOptions,
    #[serde(default)]
    pub mfa: MfaAuthOptions,
}

impl Default for AuthOptions {
    fn default() -> Self {
        Self {
            allow_register: true,
            require_email_verification: false,
            send_welcome_email: false,
            session_mode: default_session_mode(),
            password: PasswordAuthOptions::default(),
            otp: OtpAuthOptions::default(),
            totp: TotpAuthOptions::default(),
            oauth2: OAuth2AuthOptions::default(),
            mfa: MfaAuthOptions::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Collection {
    #[serde(default)]
    pub id: String,
    pub name: String,
    #[serde(rename = "type", alias = "collection_type", default)]
    pub collection_type: CollectionType,
    #[serde(default)]
    pub schema: Vec<SchemaField>,

    /// Whether realtime SSE broadcasting is enabled for this collection
    #[serde(default = "default_realtime")]
    pub realtime: bool,

    /// Whether auto load relations is enabled for this collection by default (default: false)
    #[serde(rename = "autoLoadRelations", alias = "auto_load_relations", default)]
    pub auto_load_relations: bool,

    /// Whether blameable behavior (tracking created_by and updated_by) is enabled
    #[serde(default)]
    pub blameable: bool,

    // API Rules
    #[serde(rename = "listRule", default)]
    pub list_rule: Option<String>,
    #[serde(rename = "allRule", default)]
    pub all_rule: Option<String>,
    #[serde(rename = "viewRule", default)]
    pub view_rule: Option<String>,
    #[serde(rename = "createRule", default)]
    pub create_rule: Option<String>,
    #[serde(rename = "updateRule", default)]
    pub update_rule: Option<String>,
    #[serde(rename = "deleteRule", default)]
    pub delete_rule: Option<String>,

    // API Resource & Projection Configuration (Unified Resource and per-endpoint overrides)
    #[serde(rename = "resourceFields", alias = "resource_fields", default)]
    pub resource_fields: Option<Vec<String>>,
    #[serde(rename = "resourceRelations", alias = "resource_relations", default)]
    pub resource_relations: Option<Vec<String>>,
    #[serde(rename = "resourceRelationFields", alias = "resource_relation_fields", default)]
    pub resource_relation_fields: Option<std::collections::HashMap<String, Vec<String>>>,
    #[serde(rename = "hideForeignKeys", alias = "hide_foreign_keys", default)]
    pub hide_foreign_keys: bool,

    #[serde(rename = "listFields", alias = "list_fields", default)]
    pub list_fields: Option<Vec<String>>,
    #[serde(rename = "allFields", alias = "all_fields", default)]
    pub all_fields: Option<Vec<String>>,
    #[serde(rename = "viewFields", alias = "view_fields", default)]
    pub view_fields: Option<Vec<String>>,

    #[serde(rename = "listRelations", alias = "list_relations", default)]
    pub list_relations: Option<Vec<String>>,
    #[serde(rename = "allRelations", alias = "all_relations", default)]
    pub all_relations: Option<Vec<String>>,
    #[serde(rename = "viewRelations", alias = "view_relations", default)]
    pub view_relations: Option<Vec<String>>,

    /// Per-auth-table authentication methods configuration (password, otp, oauth2, mfa)
    #[serde(rename = "authOptions", alias = "auth_options", default)]
    pub auth_options: Option<AuthOptions>,

    #[serde(default)]
    pub created: String,
    #[serde(default)]
    pub updated: String,
}

impl Collection {
    pub fn has_relations(&self) -> bool {
        self.schema
            .iter()
            .any(|f| matches!(f.field_type, FieldType::Relation))
    }

    pub fn new(name: String, collection_type: CollectionType) -> Self {
        let now = Utc::now().to_rfc3339();
        let id = generate_id();
        Self {
            id,
            name,
            collection_type,
            schema: Vec::new(),
            realtime: true,
            auto_load_relations: false,
            blameable: true,
            list_rule: None,
            all_rule: None,
            view_rule: None,
            create_rule: Some("@request.auth.id != \"\"".to_string()),
            update_rule: Some("@request.auth.id != \"\"".to_string()),
            delete_rule: Some("@request.auth.id != \"\"".to_string()),
            resource_fields: None,
            resource_relations: None,
            resource_relation_fields: None,
            hide_foreign_keys: false,
            list_fields: None,
            all_fields: None,
            view_fields: None,
            list_relations: None,
            all_relations: None,
            view_relations: None,
            auth_options: None,
            created: now.clone(),
            updated: now,
        }
    }

    pub fn effective_auth_options(&self) -> AuthOptions {
        self.auth_options.clone().unwrap_or_default()
    }

    pub fn effective_relation_fields(&self, relation_name: &str) -> Option<&[String]> {
        self.resource_relation_fields.as_ref().and_then(|m| {
            m.get(relation_name)
                .or_else(|| {
                    let stripped = relation_name.strip_suffix("_id").unwrap_or(relation_name);
                    m.get(stripped)
                })
                .map(|v| v.as_slice())
        })
    }

    pub fn effective_resource_fields(&self, action: Option<&str>) -> Option<&[String]> {
        if let Some(ref rf) = self.resource_fields {
            return Some(rf.as_slice());
        }
        match action {
            Some("list") => self.list_fields.as_deref(),
            Some("all") => self.all_fields.as_deref().or(self.list_fields.as_deref()),
            Some("view") => self.view_fields.as_deref().or(self.list_fields.as_deref()),
            _ => self.list_fields.as_deref(),
        }
    }

    pub fn effective_resource_relations(&self, action: Option<&str>) -> Option<&[String]> {
        if let Some(ref rr) = self.resource_relations {
            return Some(rr.as_slice());
        }
        match action {
            Some("list") => self.list_relations.as_deref(),
            Some("all") => self.all_relations.as_deref().or(self.list_relations.as_deref()),
            Some("view") => self.view_relations.as_deref().or(self.list_relations.as_deref()),
            _ => self.list_relations.as_deref(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Admin {
    pub id: String,
    pub email: String,
    #[serde(rename = "passwordHash")]
    pub password_hash: String,
    #[serde(rename = "tokenKey")]
    pub token_key: String,
    pub created: String,
    pub updated: String,
}

pub fn generate_id() -> String {
    let raw = Uuid::new_v4().simple().to_string();
    raw[..15].to_string()
}

/// Validates a SQL table or column identifier (ASCII letter/`_` start, alphanumeric/`_`, 1..=128 chars).
pub fn is_safe_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if s.len() > 128 || !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Validates a user-supplied SQL column type (e.g., `VARCHAR(255)`, `DECIMAL(10, 2)`, `DOUBLE PRECISION`).
pub fn is_safe_sql_type(s: &str) -> bool {
    let trimmed = s.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return false;
    }
    let upper = trimmed.to_ascii_uppercase();
    // Split optional trailing UNSIGNED
    let core = upper.strip_suffix(" UNSIGNED").unwrap_or(&upper).trim();
    if let Some(paren_start) = core.find('(') {
        if !core.ends_with(')') {
            return false;
        }
        let base = core[..paren_start].trim();
        let args = &core[paren_start + 1..core.len() - 1];
        if base.is_empty()
            || !base
                .chars()
                .all(|c| c.is_ascii_alphabetic() || c == ' ')
        {
            return false;
        }
        let mut parts = args.split(',');
        let Some(p1) = parts.next() else {
            return false;
        };
        let p1 = p1.trim();
        if p1.is_empty() || p1.len() > 6 || !p1.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
        if let Some(p2) = parts.next() {
            let p2 = p2.trim();
            if p2.is_empty() || p2.len() > 6 || !p2.chars().all(|c| c.is_ascii_digit()) {
                return false;
            }
        }
        if parts.next().is_some() {
            return false;
        }
        true
    } else {
        core.chars()
            .all(|c| c.is_ascii_alphabetic() || c == ' ')
    }
}
