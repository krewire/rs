use std::collections::HashMap;

pub fn topo_sort(nodes: &[(&str, &[&str])]) -> Result<Vec<String>, String> {
    let map: HashMap<&str, &[&str]> = nodes.iter().copied().collect();
    let mut state: HashMap<&str, u8> = HashMap::new();
    let mut order = Vec::new();
    fn visit<'a>(
        id: &'a str,
        map: &HashMap<&'a str, &'a [&'a str]>,
        state: &mut HashMap<&'a str, u8>,
        order: &mut Vec<String>,
    ) -> Result<(), String> {
        match state.get(id).copied() {
            Some(2) => return Ok(()),
            Some(1) => return Err(format!("cycle detected at {id}")),
            _ => {}
        }
        state.insert(id, 1);
        if let Some(deps) = map.get(id) {
            for &dep in *deps { visit(dep, map, state, order)?; }
        }
        state.insert(id, 2);
        order.push(id.to_string());
        Ok(())
    }
    for &(id, _) in nodes { visit(id, &map, &mut state, &mut order)?; }
    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dag_and_cycle() {
        let out = topo_sort(&[("app", &["core"]), ("core", &[])]).unwrap();
        assert_eq!(out, vec!["core", "app"]);
        assert!(topo_sort(&[("a", &["b"]), ("b", &["a"])]).is_err());
    }
}
