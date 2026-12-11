use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApiVersion {
    pub major: u16,
    pub minor: u16,
}

pub const LOADER_API: ApiVersion = ApiVersion { major: 1, minor: 0 };

impl FromStr for ApiVersion {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bad = || format!("invalid api version {s:?}");
        let (a, b) = s.trim().split_once('.').ok_or_else(bad)?;
        Ok(ApiVersion {
            major: a.parse().map_err(|_| bad())?,
            minor: b.parse().map_err(|_| bad())?,
        })
    }
}

pub fn is_compatible(loader: ApiVersion, module: ApiVersion) -> bool {
    loader.major == module.major && module.minor <= loader.minor
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(major: u16, minor: u16) -> ApiVersion {
        ApiVersion { major, minor }
    }

    #[test]
    fn parses_major_minor() {
        assert_eq!("1.2".parse::<ApiVersion>().unwrap(), v(1, 2));
    }

    #[test]
    fn rejects_garbage() {
        for s in ["1", "a.b", ""] {
            assert!(s.parse::<ApiVersion>().is_err(), "{s:?}");
        }
    }

    #[test]
    fn same_major_lower_or_equal_minor_ok() {
        assert!(is_compatible(v(1, 2), v(1, 0)));
        assert!(is_compatible(v(1, 2), v(1, 2)));
    }

    #[test]
    fn higher_minor_rejected() {
        assert!(!is_compatible(v(1, 2), v(1, 3)));
    }

    #[test]
    fn other_major_rejected() {
        assert!(!is_compatible(v(1, 2), v(2, 0)));
    }
}
