use anyhow::{anyhow, Result};
use chrono::Utc;
use hmac::{Hmac, Mac};
use reqwest::Client;
use sha2::{Digest, Sha256};

use super::env::Env;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone)]
pub struct S3ObjectInfo {
    pub key: String,
    pub size: u64,
    pub last_modified: String,
}

#[derive(Clone)]
pub struct S3Client {
    pub endpoint: String,
    pub bucket: String,
    pub region: String,
    pub access_key: String,
    pub secret_key: String,
    pub force_path_style: bool,
    pub prefix: String,
    http: Client,
}

impl S3Client {
    pub fn is_s3_driver() -> bool {
        Env::get_or("STORAGE_DRIVER", "local")
            .trim()
            .eq_ignore_ascii_case("s3")
    }

    pub fn from_env() -> Option<Self> {
        if !Self::is_s3_driver() {
            return None;
        }
        let endpoint = Env::get_or("S3_ENDPOINT", "").trim().trim_end_matches('/').to_string();
        let bucket = Env::get_or("S3_BUCKET", "").trim().to_string();
        let region = Env::get_or("S3_REGION", "us-east-1").trim().to_string();
        let access_key = Env::get("S3_ACCESS_KEY")
            .or_else(|| Env::get("AWS_ACCESS_KEY_ID"))
            .unwrap_or_default()
            .trim()
            .to_string();
        let secret_key = Env::get("S3_SECRET_KEY")
            .or_else(|| Env::get("AWS_SECRET_ACCESS_KEY"))
            .unwrap_or_default()
            .trim()
            .to_string();

        if endpoint.is_empty() || bucket.is_empty() || access_key.is_empty() || secret_key.is_empty() {
            return None;
        }

        let force_path_style = !matches!(
            Env::get_or("S3_FORCE_PATH_STYLE", "true").trim().to_ascii_lowercase().as_str(),
            "false" | "0" | "no" | "off"
        );
        let prefix = Env::get_or("S3_PREFIX", "")
            .trim()
            .trim_matches('/')
            .to_string();

        let cache_key = format!(
            "{}|{}|{}|{}|{}|{}|{}",
            endpoint, bucket, region, access_key, secret_key, force_path_style, prefix
        );

        static S3_CLIENT_CACHE: std::sync::LazyLock<std::sync::RwLock<Option<(String, S3Client)>>> =
            std::sync::LazyLock::new(|| std::sync::RwLock::new(None));

        if let Ok(guard) = S3_CLIENT_CACHE.read() {
            if let Some((ref k, ref c)) = *guard {
                if k == &cache_key {
                    return Some(c.clone());
                }
            }
        }

        let http = Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .ok()?;

        let client = Self {
            endpoint,
            bucket,
            region: if region.is_empty() { "us-east-1".to_string() } else { region },
            access_key,
            secret_key,
            force_path_style,
            prefix,
            http,
        };

        if let Ok(mut guard) = S3_CLIENT_CACHE.write() {
            *guard = Some((cache_key, client.clone()));
        }

        Some(client)
    }

    fn full_key(&self, key: &str) -> String {
        let clean = key.trim_start_matches('/');
        if self.prefix.is_empty() {
            clean.to_string()
        } else if clean.is_empty() {
            self.prefix.clone()
        } else {
            format!("{}/{}", self.prefix, clean)
        }
    }

    fn build_url_and_uri(&self, key: &str, query: &str) -> Result<(String, String, String)> {
        let fk = self.full_key(key);
        let encoded_key = uri_encode_path(&fk);
        let (scheme, rest) = self
            .endpoint
            .split_once("://")
            .ok_or_else(|| anyhow!("Invalid S3_ENDPOINT (missing http:// or https://)"))?;
        let base_host = rest.trim_end_matches('/');

        let (host, canonical_uri, full_url) = if self.force_path_style {
            let uri = if encoded_key.is_empty() {
                format!("/{}", self.bucket)
            } else {
                format!("/{}/{}", self.bucket, encoded_key)
            };
            let url = if query.is_empty() {
                format!("{}://{}{}", scheme, base_host, uri)
            } else {
                format!("{}://{}{}?{}", scheme, base_host, uri, query)
            };
            (base_host.to_string(), uri, url)
        } else {
            let host = format!("{}.{}", self.bucket, base_host);
            let uri = if encoded_key.is_empty() {
                "/".to_string()
            } else {
                format!("/{}", encoded_key)
            };
            let url = if query.is_empty() {
                format!("{}://{}{}", scheme, host, uri)
            } else {
                format!("{}://{}{}?{}", scheme, host, uri, query)
            };
            (host, uri, url)
        };

        Ok((host, canonical_uri, full_url))
    }

    fn sign_headers(
        &self,
        method: &str,
        host: &str,
        canonical_uri: &str,
        canonical_query: &str,
        payload: &[u8],
    ) -> (String, String, String) {
        let now = Utc::now();
        let amz_date = now.format("%Y%m%dT%H%M%SZ").to_string();
        let date_stamp = now.format("%Y%m%d").to_string();
        let payload_hash = hex::encode(Sha256::digest(payload));

        let canonical_headers = format!(
            "host:{}\nx-amz-content-sha256:{}\nx-amz-date:{}\n",
            host, payload_hash, amz_date
        );
        let signed_headers = "host;x-amz-content-sha256;x-amz-date";
        let canonical_request = format!(
            "{}\n{}\n{}\n{}\n{}\n{}",
            method, canonical_uri, canonical_query, canonical_headers, signed_headers, payload_hash
        );

        let credential_scope = format!("{}/{}/s3/aws4_request", date_stamp, self.region);
        let string_to_sign = format!(
            "AWS4-HMAC-SHA256\n{}\n{}\n{}",
            amz_date,
            credential_scope,
            hex::encode(Sha256::digest(canonical_request.as_bytes()))
        );

        let k_date = hmac_sha256(format!("AWS4{}", self.secret_key).as_bytes(), date_stamp.as_bytes());
        let k_region = hmac_sha256(&k_date, self.region.as_bytes());
        let k_service = hmac_sha256(&k_region, b"s3");
        let k_signing = hmac_sha256(&k_service, b"aws4_request");
        let signature = hex::encode(hmac_sha256(&k_signing, string_to_sign.as_bytes()));

        let auth = format!(
            "AWS4-HMAC-SHA256 Credential={}/{}, SignedHeaders={}, Signature={}",
            self.access_key, credential_scope, signed_headers, signature
        );

        (amz_date, payload_hash, auth)
    }

    pub async fn put_object(&self, key: &str, bytes: &[u8], content_type: &str) -> Result<()> {
        let (host, uri, url) = self.build_url_and_uri(key, "")?;
        let (amz_date, payload_hash, auth) = self.sign_headers("PUT", &host, &uri, "", bytes);

        let resp = self
            .http
            .put(&url)
            .header("Host", &host)
            .header("x-amz-date", &amz_date)
            .header("x-amz-content-sha256", &payload_hash)
            .header("Authorization", &auth)
            .header("Content-Type", content_type)
            .body(bytes.to_vec())
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(anyhow!("S3 PUT failed ({}): {}", status, text));
        }
        Ok(())
    }

    pub async fn get_object(&self, key: &str) -> Result<Option<(Vec<u8>, Option<String>)>> {
        let (host, uri, url) = self.build_url_and_uri(key, "")?;
        let (amz_date, payload_hash, auth) = self.sign_headers("GET", &host, &uri, "", b"");

        let resp = self
            .http
            .get(&url)
            .header("Host", &host)
            .header("x-amz-date", &amz_date)
            .header("x-amz-content-sha256", &payload_hash)
            .header("Authorization", &auth)
            .send()
            .await?;

        if resp.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(anyhow!("S3 GET failed ({}): {}", status, text));
        }
        let ct = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(String::from);
        let bytes = resp.bytes().await?.to_vec();
        Ok(Some((bytes, ct)))
    }

    pub async fn get_object_stream(
        &self,
        key: &str,
    ) -> Result<Option<(axum::body::Body, Option<String>, Option<u64>)>> {
        let (host, uri, url) = self.build_url_and_uri(key, "")?;
        let (amz_date, payload_hash, auth) = self.sign_headers("GET", &host, &uri, "", b"");

        let resp = self
            .http
            .get(&url)
            .header("Host", &host)
            .header("x-amz-date", &amz_date)
            .header("x-amz-content-sha256", &payload_hash)
            .header("Authorization", &auth)
            .send()
            .await?;

        if resp.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(anyhow!("S3 GET failed ({}): {}", status, text));
        }
        let ct = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(String::from);
        let len = resp.content_length();
        let stream = futures::stream::unfold(resp, |mut resp| async move {
            match resp.chunk().await {
                Ok(Some(chunk)) => Some((Ok::<_, std::io::Error>(chunk), resp)),
                Ok(None) => None,
                Err(e) => Some((Err(std::io::Error::other(e)), resp)),
            }
        });
        let body = axum::body::Body::from_stream(stream);
        Ok(Some((body, ct, len)))
    }

    pub async fn delete_object(&self, key: &str) -> Result<()> {
        let (host, uri, url) = self.build_url_and_uri(key, "")?;
        let (amz_date, payload_hash, auth) = self.sign_headers("DELETE", &host, &uri, "", b"");

        let resp = self
            .http
            .delete(&url)
            .header("Host", &host)
            .header("x-amz-date", &amz_date)
            .header("x-amz-content-sha256", &payload_hash)
            .header("Authorization", &auth)
            .send()
            .await?;

        if !resp.status().is_success() && resp.status() != reqwest::StatusCode::NOT_FOUND {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(anyhow!("S3 DELETE failed ({}): {}", status, text));
        }
        Ok(())
    }

    pub async fn list_objects(&self, sub_prefix: Option<&str>) -> Result<Vec<S3ObjectInfo>> {
        let effective_prefix = match (self.prefix.is_empty(), sub_prefix.map(str::trim).filter(|s| !s.is_empty())) {
            (true, None) => String::new(),
            (true, Some(sp)) => format!("{}/", sp.trim_matches('/')),
            (false, None) => format!("{}/", self.prefix),
            (false, Some(sp)) => format!("{}/{}/", self.prefix, sp.trim_matches('/')),
        };

        // AWS SigV4 requires sorted canonical query parameters
        let canonical_query = if effective_prefix.is_empty() {
            "list-type=2".to_string()
        } else {
            format!("list-type=2&prefix={}", uri_encode_component(&effective_prefix))
        };

        let (host, uri, url) = self.build_url_and_uri("", &canonical_query)?;
        let (amz_date, payload_hash, auth) =
            self.sign_headers("GET", &host, &uri, &canonical_query, b"");

        let resp = self
            .http
            .get(&url)
            .header("Host", &host)
            .header("x-amz-date", &amz_date)
            .header("x-amz-content-sha256", &payload_hash)
            .header("Authorization", &auth)
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(anyhow!("S3 LIST failed ({}): {}", status, text));
        }

        let xml = resp.text().await?;
        Ok(parse_s3_list_xml(&xml, &self.prefix))
    }
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC can take key of any size");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn uri_encode_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn uri_encode_path(input: &str) -> String {
    input
        .split('/')
        .map(uri_encode_component)
        .collect::<Vec<_>>()
        .join("/")
}

fn extract_xml_tag(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    let start = block.find(&open)? + open.len();
    let end = block[start..].find(&close)?;
    Some(block[start..start + end].trim().to_string())
}

fn parse_s3_list_xml(xml: &str, strip_prefix: &str) -> Vec<S3ObjectInfo> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<Contents>") {
        let after = &rest[start + "<Contents>".len()..];
        let Some(end) = after.find("</Contents>") else {
            break;
        };
        let block = &after[..end];
        if let Some(mut key) = extract_xml_tag(block, "Key") {
            if !strip_prefix.is_empty() {
                let pfx = format!("{}/", strip_prefix);
                if let Some(stripped) = key.strip_prefix(&pfx) {
                    key = stripped.to_string();
                }
            }
            let size = extract_xml_tag(block, "Size")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            let last_modified = extract_xml_tag(block, "LastModified").unwrap_or_default();
            if !key.is_empty() && !key.ends_with('/') {
                out.push(S3ObjectInfo {
                    key,
                    size,
                    last_modified,
                });
            }
        }
        rest = &after[end + "</Contents>".len()..];
    }
    out
}
