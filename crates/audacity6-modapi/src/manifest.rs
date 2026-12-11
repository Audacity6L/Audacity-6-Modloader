use serde::Deserialize;

use crate::version::ApiVersion;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModKind {
    Native,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReloadPolicy {
    Live,
    Restart,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub api: ApiVersion,
    pub kind: ModKind,
    pub entry: String,
    pub reload: ReloadPolicy,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestError {
    Toml(String),
    Missing(&'static str),
    BadId(String),
    UnsupportedType(String),
}

impl std::fmt::Display for ManifestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Toml(e) => write!(f, "invalid mod.toml: {e}"),
            Self::Missing(k) => write!(f, "missing field `{k}`"),
            Self::BadId(id) => write!(f, "invalid id {id:?} (allowed: [a-z0-9_-], 1-48 chars)"),
            Self::UnsupportedType(t) => write!(f, "unsupported type {t:?}"),
        }
    }
}

impl std::error::Error for ManifestError {}

#[derive(Deserialize)]
struct Raw {
    id: Option<String>,
    name: Option<String>,
    version: Option<String>,
    api: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    entry: Option<String>,
    reload: Option<String>,
    description: Option<String>,
}

pub fn valid_id(id: &str) -> bool {
    (1..=48).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

pub fn parse(text: &str) -> Result<Manifest, ManifestError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let raw: Raw = toml::from_str(text).map_err(|e| ManifestError::Toml(e.to_string()))?;
    let id = raw.id.ok_or(ManifestError::Missing("id"))?;
    let name = raw.name.ok_or(ManifestError::Missing("name"))?;
    let version = raw.version.ok_or(ManifestError::Missing("version"))?;
    let api = raw.api.ok_or(ManifestError::Missing("api"))?;
    let entry = raw.entry.ok_or(ManifestError::Missing("entry"))?;
    if !valid_id(&id) {
        return Err(ManifestError::BadId(id));
    }
    let api = api.parse::<ApiVersion>().map_err(ManifestError::Toml)?;
    let kind = match raw.kind.as_deref().unwrap_or("native") {
        "native" => ModKind::Native,
        other => return Err(ManifestError::UnsupportedType(other.to_string())),
    };
    let reload = match raw.reload.as_deref().unwrap_or("live") {
        "live" => ReloadPolicy::Live,
        "restart" => ReloadPolicy::Restart,
        other => return Err(ManifestError::Toml(format!("invalid reload {other:?}"))),
    };
    Ok(Manifest {
        id,
        name,
        version,
        api,
        kind,
        entry,
        reload,
        description: raw.description,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::version::ApiVersion;

    const FULL: &str = r#"
id = "hello-mod"
name = "Hello"
version = "0.1.0"
api = "1.0"
entry = "hello.dll"
description = "demo"
"#;

    #[test]
    fn full_manifest_parses_with_defaults() {
        let m = parse(FULL).unwrap();
        assert_eq!(m.id, "hello-mod");
        assert_eq!(m.name, "Hello");
        assert_eq!(m.version, "0.1.0");
        assert_eq!(m.api, ApiVersion { major: 1, minor: 0 });
        assert_eq!(m.kind, ModKind::Native);
        assert_eq!(m.entry, "hello.dll");
        assert_eq!(m.reload, ReloadPolicy::Live);
        assert_eq!(m.description.as_deref(), Some("demo"));
    }

    #[test]
    fn leading_bom_is_ignored() {
        let m = parse(&format!("\u{feff}{FULL}")).unwrap();
        assert_eq!(m.id, "hello-mod");
    }

    #[test]
    fn explicit_restart_and_native() {
        let m = parse(&format!("{FULL}reload = \"restart\"\ntype = \"native\"\n")).unwrap();
        assert_eq!(m.reload, ReloadPolicy::Restart);
    }

    #[test]
    fn bad_ids_rejected() {
        let long = "a".repeat(49);
        for id in ["", "Upper", "a b", "../x", "ä", long.as_str()] {
            let t = FULL.replace("hello-mod", id);
            assert_eq!(parse(&t).unwrap_err(), ManifestError::BadId(id.to_string()), "{id:?}");
        }
    }

    #[test]
    fn id_boundary_ok() {
        let id = "a".repeat(48);
        assert!(parse(&FULL.replace("hello-mod", &id)).is_ok());
        assert!(parse(&FULL.replace("hello-mod", "a_0-9")).is_ok());
    }

    #[test]
    fn unsupported_type() {
        let t = format!("{FULL}type = \"luau\"\n");
        assert_eq!(parse(&t).unwrap_err(), ManifestError::UnsupportedType("luau".into()));
    }

    #[test]
    fn missing_entry() {
        let t = FULL.replace("entry = \"hello.dll\"\n", "");
        assert_eq!(parse(&t).unwrap_err(), ManifestError::Missing("entry"));
    }

    #[test]
    fn broken_toml() {
        assert!(matches!(parse("id = = ["), Err(ManifestError::Toml(_))));
    }

    #[test]
    fn empty_is_error_not_panic() {
        assert!(parse("").is_err());
    }
}
