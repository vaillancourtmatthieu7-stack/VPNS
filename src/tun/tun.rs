use anyhow::Result;

pub trait TunDevice {
    fn read_packet(&mut self) -> Result<Vec<u8>>;
    fn write_packet(&mut self, packet: &[u8]) -> Result<()>;
}
