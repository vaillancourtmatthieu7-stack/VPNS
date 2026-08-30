pub struct ServerConfig {
    pub bind: String,
}

impl ServerConfig {
    pub fn new(bind: impl Into<String>) -> Self {
        Self {
            bind: bind.into(),
        }
    }
}
