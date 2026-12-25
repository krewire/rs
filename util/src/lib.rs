pub fn slugify(input: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = true;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Money {
    pub amount_minor: i64,
    pub currency: String,
}

impl Money {
    pub fn add(&self, other: &Money) -> Result<Money, String> {
        if self.currency != other.currency {
            return Err(format!("currency mismatch: {} vs {}", self.currency, other.currency));
        }
        Ok(Money { amount_minor: self.amount_minor + other.amount_minor, currency: self.currency.clone() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn util_works() {
        assert_eq!(slugify("Hello Krewire! "), "hello-krewire");
        let a = Money { amount_minor: 100, currency: "USD".into() };
        let b = Money { amount_minor: 50, currency: "USD".into() };
        assert_eq!(a.add(&b).unwrap().amount_minor, 150);
    }
}
