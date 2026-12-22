use krewire_errors::{ErrorCode, KrewireError};

pub fn require_non_empty<'a>(field: &str, value: &'a str) -> Result<&'a str, KrewireError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(KrewireError::new(
            ErrorCode::InvalidArgument,
            format!("{field} is required"),
        ));
    }
    Ok(trimmed)
}

pub fn min_length(field: &str, value: &str, min: usize) -> Result<(), KrewireError> {
    if value.chars().count() < min {
        return Err(KrewireError::new(
            ErrorCode::InvalidArgument,
            format!("{field} must be at least {min} characters"),
        ));
    }
    Ok(())
}

pub fn max_length(field: &str, value: &str, max: usize) -> Result<(), KrewireError> {
    if value.chars().count() > max {
        return Err(KrewireError::new(
            ErrorCode::InvalidArgument,
            format!("{field} must be at most {max} characters"),
        ));
    }
    Ok(())
}

pub fn email(field: &str, value: &str) -> Result<(), KrewireError> {
    let trimmed = value.trim();
    let Some((local, domain)) = trimmed.split_once('@') else {
        return Err(KrewireError::new(
            ErrorCode::InvalidArgument,
            format!("{field} must be a valid email address"),
        ));
    };
    if local.is_empty() || domain.is_empty() || !domain.contains('.') || trimmed.contains(' ') {
        return Err(KrewireError::new(
            ErrorCode::InvalidArgument,
            format!("{field} must be a valid email address"),
        ));
    }
    Ok(())
}

pub fn in_range(field: &str, value: i64, min: i64, max: i64) -> Result<(), KrewireError> {
    if value < min || value > max {
        return Err(KrewireError::new(
            ErrorCode::InvalidArgument,
            format!("{field} must be between {min} and {max}"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_common_rules() {
        assert_eq!(require_non_empty("name", "  ada  ").unwrap(), "ada");
        assert!(require_non_empty("name", "   ").is_err());
        assert!(min_length("pw", "secret", 4).is_ok());
        assert!(min_length("pw", "a", 4).is_err());
        assert!(max_length("code", "abc", 3).is_ok());
        assert!(max_length("code", "abcd", 3).is_err());
        assert!(email("email", "ada@example.com").is_ok());
        assert!(email("email", "bad-email").is_err());
        assert!(in_range("port", 8080, 1, 65535).is_ok());
        assert!(in_range("port", 0, 1, 65535).is_err());
    }
}
