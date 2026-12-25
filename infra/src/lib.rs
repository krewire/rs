use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanAction { Create, Noop, Delete }

pub fn diff_state(desired: &[&str], current: &[&str]) -> Vec<(String, PlanAction)> {
    let des: BTreeSet<&str> = desired.iter().copied().collect();
    let cur: BTreeSet<&str> = current.iter().copied().collect();
    let mut out = Vec::new();
    for &id in desired {
        out.push((id.to_string(), if cur.contains(id) { PlanAction::Noop } else { PlanAction::Create }));
    }
    for &id in current {
        if !des.contains(id) { out.push((id.to_string(), PlanAction::Delete)); }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diff_works() {
        assert_eq!(diff_state(&["a", "b"], &["b", "c"]), vec![
            ("a".into(), PlanAction::Create),
            ("b".into(), PlanAction::Noop),
            ("c".into(), PlanAction::Delete),
        ]);
    }
}
