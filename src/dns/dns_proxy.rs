pub struct DnsConfig {
    pub enabled: bool,
    pub server: String,
}

impl DnsConfig {
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            server: String::new(),
        }
    }
}
