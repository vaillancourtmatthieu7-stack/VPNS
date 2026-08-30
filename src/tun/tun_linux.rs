use anyhow::{bail, Result};

#[cfg(target_os = "linux")]
pub fn probe_tun() -> Result<()> {
    let path = "/dev/net/tun";

    match std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
    {
        Ok(_) => Ok(()),
        Err(e) => bail!("TUN unavailable: {}", e),
    }
}

#[cfg(not(target_os = "linux"))]
pub fn probe_tun() -> Result<()> {
    bail!("Linux /dev/net/tun backend unavailable on this target")
}
