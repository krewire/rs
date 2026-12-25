use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub topic: String,
    pub payload: String,
}

#[derive(Default)]
pub struct EventLog {
    events: HashMap<String, Vec<String>>,
}

impl EventLog {
    pub fn publish(&mut self, topic: impl Into<String>, payload: impl Into<String>) {
        self.events.entry(topic.into()).or_default().push(payload.into());
    }
    pub fn history(&self, topic: &str) -> &[String] {
        self.events.get(topic).map(Vec::as_slice).unwrap_or(&[])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn publish_and_read() {
        let mut log = EventLog::default();
        log.publish("user.created", "u1");
        assert_eq!(log.history("user.created"), &["u1"]);
    }
}
