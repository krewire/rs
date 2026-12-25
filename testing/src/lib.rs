pub struct FakeClock { now_ms: u64 }

impl FakeClock {
    pub fn new(start_ms: u64) -> Self { Self { now_ms: start_ms } }
    pub fn now(&self) -> u64 { self.now_ms }
    pub fn advance(&mut self, delta_ms: u64) { self.now_ms += delta_ms; }
}

pub fn assert_contains(haystack: &str, needle: &str) -> Result<(), String> {
    if haystack.contains(needle) { Ok(()) } else { Err(format!("{haystack:?} does not contain {needle:?}")) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_and_assert() {
        let mut clk = FakeClock::new(10);
        clk.advance(5);
        assert_eq!(clk.now(), 15);
        assert!(assert_contains("krewire rust", "rust").is_ok());
    }
}
