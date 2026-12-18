use std::fmt;

pub const DEFAULT_URL: &str = "https://api.trafikinfo.trafikverket.se/v2/data.json";

#[derive(Clone)]
pub struct Config {
    pub api_key: Option<String>,
    pub database_url: String,
    pub bind_addr: String,
    pub operator: String,
    pub fetch_interval_secs: u64,
    pub trust_forwarded_for: bool,
    pub trafikverket_url: String,
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("api_key", &self.api_key.as_ref().map(|_| "<redacted>"))
            .field("database_url", &self.database_url)
            .field("bind_addr", &self.bind_addr)
            .field("operator", &self.operator)
            .field("fetch_interval_secs", &self.fetch_interval_secs)
            .field("trust_forwarded_for", &self.trust_forwarded_for)
            .field("trafikverket_url", &self.trafikverket_url)
            .finish()
    }
}

impl Config {
    pub fn from_env() -> Self {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Self {
        let nonempty = |k: &str| {
            get(k)
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
        };
        Config {
            api_key: nonempty("TRAFIKVERKET_API_KEY"),
            database_url: nonempty("DATABASE_URL")
                .unwrap_or_else(|| "sqlite://data/trainlookup.db".into()),
            bind_addr: nonempty("BIND_ADDR").unwrap_or_else(|| "127.0.0.1:8090".into()),
            operator: nonempty("OPERATOR").unwrap_or_else(|| "Mälartåg".into()),
            fetch_interval_secs: nonempty("FETCH_INTERVAL_SECS")
                .and_then(|v| v.parse().ok())
                .filter(|v| *v > 0)
                .unwrap_or(60),
            trust_forwarded_for: nonempty("TRUST_FORWARDED_FOR")
                .map(|v| matches!(v.to_ascii_lowercase().as_str(), "true" | "1" | "yes"))
                .unwrap_or(true),
            trafikverket_url: nonempty("TRAFIKVERKET_URL").unwrap_or_else(|| DEFAULT_URL.into()),
        }
    }

    /// Config for tests: no key, in-memory database.
    pub fn for_test() -> Self {
        Self::from_lookup(|k| (k == "DATABASE_URL").then(|| "sqlite::memory:".to_string()))
    }

    pub fn collector_enabled(&self) -> bool {
        self.api_key.is_some()
    }

    /// Removes the API key from a string (error messages etc).
    pub fn scrub(&self, s: &str) -> String {
        match &self.api_key {
            Some(k) if !k.is_empty() => s
                .replace(&crate::collector::query::xml_escape(k), "***")
                .replace(k.as_str(), "***"),
            _ => s.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let c = Config::from_lookup(|_| None);
        assert!(c.api_key.is_none());
        assert_eq!(c.bind_addr, "127.0.0.1:8090");
        assert_eq!(c.operator, "Mälartåg");
        assert_eq!(c.fetch_interval_secs, 60);
        assert!(c.trust_forwarded_for);
        assert!(!c.collector_enabled());
    }

    #[test]
    fn empty_key_is_none_and_scrub_works() {
        let c = Config::from_lookup(|k| (k == "TRAFIKVERKET_API_KEY").then(|| "  ".to_string()));
        assert!(c.api_key.is_none());
        let c =
            Config::from_lookup(|k| (k == "TRAFIKVERKET_API_KEY").then(|| "sekret".to_string()));
        assert_eq!(c.scrub("fel sekret här"), "fel *** här");
        assert!(!format!("{c:?}").contains("sekret"));
    }
}
