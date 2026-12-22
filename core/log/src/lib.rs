use std::collections::BTreeMap;
use std::io::Write;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Debug = 10,
    Info = 20,
    Warn = 30,
    Error = 40,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

type Sink = Arc<dyn Fn(&str) + Send + Sync>;

#[derive(Clone)]
pub struct Logger {
    level: Level,
    service: String,
    fields: BTreeMap<String, String>,
    sink: Sink,
}

impl Logger {
    pub fn new(level: Level, service: impl Into<String>) -> Self {
        let stderr = Arc::new(Mutex::new(std::io::stderr()));
        let sink: Sink = Arc::new(move |line: &str| {
            if let Ok(mut err) = stderr.lock() {
                let _ = writeln!(err, "{line}");
            }
        });
        Self {
            level,
            service: service.into(),
            fields: BTreeMap::new(),
            sink,
        }
    }

    pub fn with_sink(
        level: Level,
        service: impl Into<String>,
        sink: impl Fn(&str) + Send + Sync + 'static,
    ) -> Self {
        Self {
            level,
            service: service.into(),
            fields: BTreeMap::new(),
            sink: Arc::new(sink),
        }
    }

    pub fn with_field(&self, key: impl Into<String>, value: impl Into<String>) -> Self {
        let mut next = self.clone();
        next.fields.insert(key.into(), value.into());
        next
    }

    pub fn emit(&self, level: Level, msg: &str, extra: &[(&str, &str)]) {
        if level < self.level {
            return;
        }
        let mut parts = vec![
            format!("\"level\":\"{}\"", level.as_str()),
            format!("\"service\":\"{}\"", escape_json(&self.service)),
            format!("\"msg\":\"{}\"", escape_json(msg)),
        ];
        for (k, v) in &self.fields {
            parts.push(format!("\"{}\":\"{}\"", escape_json(k), escape_json(v)));
        }
        for (k, v) in extra {
            parts.push(format!("\"{}\":\"{}\"", escape_json(k), escape_json(v)));
        }
        let line = format!("{{{}}}", parts.join(","));
        (self.sink)(&line);
    }

    pub fn debug(&self, msg: &str) {
        self.emit(Level::Debug, msg, &[]);
    }

    pub fn info(&self, msg: &str) {
        self.emit(Level::Info, msg, &[]);
    }

    pub fn warn(&self, msg: &str) {
        self.emit(Level::Warn, msg, &[]);
    }

    pub fn error(&self, msg: &str) {
        self.emit(Level::Error, msg, &[]);
    }
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < '\x20' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_levels_and_includes_fields() {
        let lines = Arc::new(Mutex::new(Vec::<String>::new()));
        let sink_lines = Arc::clone(&lines);
        let logger = Logger::with_sink(Level::Info, "api", move |line| {
            sink_lines.lock().unwrap().push(line.to_string());
        })
        .with_field("env", "test");

        logger.debug("ignored");
        logger.info("ready");

        let captured = lines.lock().unwrap();
        assert_eq!(captured.len(), 1);
        assert!(captured[0].contains("\"service\":\"api\""));
        assert!(captured[0].contains("\"env\":\"test\""));
        assert!(captured[0].contains("\"msg\":\"ready\""));
    }
}
