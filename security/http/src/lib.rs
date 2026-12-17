use std::net::IpAddr;
use std::path::{Component, Path, PathBuf};

use krewire_errors::{ErrorCode, KrewireError};

pub fn safe_path(root: &Path, target: &Path) -> Result<PathBuf, KrewireError> {
    if target.is_absolute() {
        return Err(KrewireError::new(
            ErrorCode::Forbidden,
            "absolute target path is not allowed",
        ));
    }
    let mut rel = PathBuf::new();
    for comp in target.components() {
        match comp {
            Component::Normal(p) => rel.push(p),
            Component::CurDir => {}
            Component::ParentDir => {
                if !rel.pop() {
                    return Err(KrewireError::new(
                        ErrorCode::Forbidden,
                        format!("path escapes root: {}", target.display()),
                    ));
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(KrewireError::new(
                    ErrorCode::Forbidden,
                    "invalid path component",
                ));
            }
        }
    }
    Ok(root.join(rel))
}

pub fn is_private_host(host: &str) -> bool {
    let clean = host
        .trim_matches(|c| c == '[' || c == ']')
        .to_ascii_lowercase();
    if matches!(
        clean.as_str(),
        "localhost" | "127.0.0.1" | "::1" | "0.0.0.0" | "169.254.169.254"
    ) || clean.ends_with(".local")
        || clean.ends_with(".internal")
    {
        return true;
    }
    if let Ok(ip) = clean.parse::<IpAddr>() {
        return match ip {
            IpAddr::V4(v4) => {
                v4.is_loopback() || v4.is_private() || v4.is_link_local() || v4.is_unspecified()
            }
            IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified(),
        };
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guards_paths_and_hosts() {
        let joined = safe_path(Path::new("/var/app"), Path::new("sub/file.txt")).unwrap();
        assert_eq!(joined, PathBuf::from("/var/app/sub/file.txt"));
        assert!(safe_path(Path::new("/var/app"), Path::new("../etc/passwd")).is_err());
        assert!(is_private_host("127.0.0.1"));
        assert!(!is_private_host("go.krewire.com"));
    }
}
