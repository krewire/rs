#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode { Colored, Plain, Json, Agent }

pub fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for ch in chars.by_ref() { if ch.is_ascii_alphabetic() { break; } }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strip_works() {
        assert_eq!(strip_ansi("\x1b[32mok\x1b[0m"), "ok");
    }
}
