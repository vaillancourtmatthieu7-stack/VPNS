pub const MAX_PACKET_SIZE: usize = 65535;

#[derive(Debug, Clone)]
pub struct PacketFrame {
    pub sequence: u64,
    pub payload: Vec<u8>,
}

impl PacketFrame {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.payload.len() > MAX_PACKET_SIZE {
            return Err("packet_too_large");
        }
        Ok(())
    }
}
