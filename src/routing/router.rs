use anyhow::Result;

pub struct Router;

impl Router {
    pub fn new() -> Self {
        Self
    }

    pub fn validate_packet(&self, packet: &[u8]) -> Result<()> {
        if packet.is_empty() {
            anyhow::bail!("empty packet");
        }

        if packet.len() > 65535 {
            anyhow::bail!("packet too large");
        }

        Ok(())
    }
}
