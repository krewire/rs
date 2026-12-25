#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleState { Created, Booted, Stopped }

pub struct Application {
    pub name: String,
    pub state: LifecycleState,
    providers: Vec<String>,
}

impl Application {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), state: LifecycleState::Created, providers: Vec::new() }
    }
    pub fn register(&mut self, provider: impl Into<String>) { self.providers.push(provider.into()); }
    pub fn boot(&mut self) { self.state = LifecycleState::Booted; }
    pub fn shutdown(&mut self) { self.state = LifecycleState::Stopped; }
    pub fn providers(&self) -> &[String] { &self.providers }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn app_lifecycle() {
        let mut app = Application::new("demo");
        app.register("http");
        app.boot();
        assert_eq!(app.state, LifecycleState::Booted);
        app.shutdown();
        assert_eq!(app.state, LifecycleState::Stopped);
    }
}
