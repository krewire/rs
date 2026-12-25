use std::collections::HashMap;

pub fn retry_sync<T, E, F: FnMut() -> Result<T, E>>(attempts: usize, mut f: F) -> Result<T, E> {
    let max = attempts.max(1);
    let mut i = 0;
    loop {
        i += 1;
        match f() {
            Ok(v) => return Ok(v),
            Err(e) if i >= max => return Err(e),
            Err(_) => {}
        }
    }
}

#[derive(Default)]
pub struct FeatureFlags {
    flags: HashMap<String, bool>,
}

impl FeatureFlags {
    pub fn set(&mut self, name: impl Into<String>, enabled: bool) { self.flags.insert(name.into(), enabled); }
    pub fn is_enabled(&self, name: &str) -> bool { self.flags.get(name).copied().unwrap_or(false) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn async_helpers() {
        let mut n = 0;
        let out: Result<&str, &str> = retry_sync(3, || { n += 1; if n < 3 { Err("e") } else { Ok("ok") } });
        assert_eq!(out, Ok("ok"));
        let mut flags = FeatureFlags::default();
        flags.set("beta", true);
        assert!(flags.is_enabled("beta"));
    }
}
