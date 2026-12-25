use std::collections::HashMap;

pub struct MemoryRepository<T> {
    items: HashMap<String, T>,
}

impl<T> Default for MemoryRepository<T> {
    fn default() -> Self { Self { items: HashMap::new() } }
}

impl<T: Clone> MemoryRepository<T> {
    pub fn put(&mut self, id: impl Into<String>, item: T) { self.items.insert(id.into(), item); }
    pub fn get(&self, id: &str) -> Option<T> { self.items.get(id).cloned() }
    pub fn delete(&mut self, id: &str) -> bool { self.items.remove(id).is_some() }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repo_crud() {
        let mut repo = MemoryRepository::default();
        repo.put("1", "alpha");
        assert_eq!(repo.get("1"), Some("alpha"));
        assert_eq!(repo.len(), 1);
        assert!(repo.delete("1"));
    }
}
