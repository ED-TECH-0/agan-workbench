use anyhow::{Context, Result, bail, ensure};
use clap::ValueEnum;
use serde_json::{Value, json};
use std::{env, time::Duration};
use url::{Host, Url};

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Provider {
    Local,
    Openai,
    Openrouter,
}

pub struct Client {
    base: String,
    key: Option<String>,
    http: ureq::Agent,
}

fn local_url(raw: &str) -> Result<String> {
    let u = Url::parse(raw).context("invalid local URL")?;
    ensure!(
        u.scheme() == "http"
            && matches!(u.host(),Some(Host::Ipv4(ip)) if ip.is_loopback())
            && u.username().is_empty()
            && u.password().is_none()
            && u.query().is_none()
            && u.fragment().is_none()
            && matches!(u.path(), "/v1" | "/v1/"),
        "use an IPv4 loopback URL like http://127.0.0.1:11434/v1"
    );
    Ok(u.as_str().trim_end_matches('/').to_owned())
}

impl Client {
    pub fn new(provider: Provider, local: &str, consent: bool) -> Result<Self> {
        let (base, key) = match provider {
            Provider::Local => (local_url(local)?, env::var("AGAN_LOCAL_KEY").ok()),
            cloud => {
                ensure!(
                    consent,
                    "online requests require --allow-cloud for this invocation"
                );
                let (base, variable) = match cloud {
                    Provider::Openai => ("https://api.openai.com/v1", "AGAN_OPENAI_KEY"),
                    Provider::Openrouter => ("https://openrouter.ai/api/v1", "AGAN_OPENROUTER_KEY"),
                    _ => unreachable!(),
                };
                let key = env::var(variable)
                    .with_context(|| format!("set {variable} for the selected service"))?;
                ensure!(!key.trim().is_empty(), "empty provider key");
                (base.to_string(), Some(key))
            }
        };
        let http = ureq::Agent::config_builder()
            .proxy(None)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(120)))
            .build()
            .into();
        Ok(Self { base, key, http })
    }

    fn request(&self, body: Option<Value>) -> Result<Value> {
        let header = self.key.as_ref().map(|x| format!("Bearer {x}"));
        let result = if let Some(data) = body {
            let mut r = self.http.post(format!("{}/chat/completions", self.base));
            if let Some(h) = header {
                r = r.header("Authorization", h);
            }
            r.send_json(data)
        } else {
            let mut r = self.http.get(format!("{}/models", self.base));
            if let Some(h) = header {
                r = r.header("Authorization", h);
            }
            r.call()
        };
        let mut response = match result {
            Ok(r) => r,
            Err(ureq::Error::StatusCode(code)) => {
                bail!("provider HTTP {code} — check model, access and quota")
            }
            Err(_) => bail!("provider connection failed — check server, TLS and timeout"),
        };
        ensure!(
            response.status().is_success(),
            "provider redirected or rejected request"
        );
        response
            .body_mut()
            .with_config()
            .limit(1024 * 1024)
            .read_json()
            .map_err(|_| anyhow::anyhow!("invalid or oversized provider response"))
    }

    pub fn models(&self) -> Result<Vec<String>> {
        let data = self.request(None)?;
        let list = data["data"].as_array().context("expected model list")?;
        list.iter()
            .map(|v| {
                v["id"]
                    .as_str()
                    .map(str::to_owned)
                    .context("missing model id")
            })
            .collect()
    }
    pub fn chat(&self, model: &str, system: &str, user: &str) -> Result<String> {
        self.complete(
            model,
            &[
                json!({"role":"system","content":system}),
                json!({"role":"user","content":user}),
            ],
        )
    }
    pub fn complete(&self, model: &str, messages: &[Value]) -> Result<String> {
        ensure!(!model.trim().is_empty(), "empty model ID");
        let data = self.request(Some(json!({"model":model,"messages":messages})))?;
        let choice = &data["choices"][0];
        ensure!(
            choice["finish_reason"] == "stop",
            "provider did not finish normally"
        );
        Ok(choice["message"]["content"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .context("missing text response")?
            .to_owned())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loopback_only() {
        assert_eq!(
            local_url("http://127.0.0.1:8080/v1/").unwrap(),
            "http://127.0.0.1:8080/v1"
        );
        for s in [
            "http://example.org/v1",
            "http://127.0.0.1@example.com/v1",
            "http://user@127.0.0.1/v1",
            "http://127.0.0.1/v1?q=x",
            "file:///v1",
            "http://0.0.0.0/v1",
        ] {
            assert!(local_url(s).is_err());
        }
    }
}
