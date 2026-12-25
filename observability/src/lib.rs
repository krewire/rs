use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthReport {
    pub ok: bool,
    pub checks: BTreeMap<String, bool>,
}

#[derive(Default)]
pub struct HealthRegistry {
    checks: BTreeMap<String, bool>,
}

impl HealthRegistry {
    pub fn record(&mut self, name: impl Into<String>, ok: bool) { self.checks.insert(name.into(), ok); }
    pub fn report(&self) -> HealthReport {
        let ok = self.checks.values().all(|&v| v);
        HealthReport { ok, checks: self.checks.clone() }
    }
}

#[derive(Default)]
pub struct Counter(pub u64);

impl Counter {
    pub fn inc(&mut self, by: u64) -> u64 { self.0 += by; self.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn health_and_counter() {
        let mut h = HealthRegistry::default();
        h.record("db", true);
        h.record("cache", false);
        assert!(!h.report().ok);
        let mut c = Counter::default();
        assert_eq!(c.inc(2), 2);
    }
}
