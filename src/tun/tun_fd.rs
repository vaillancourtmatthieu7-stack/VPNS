use anyhow::{Context, Result};
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{FromRawFd, RawFd};

use super::tun::TunDevice;

/// TUN fourni par une couche externe, notamment Android VpnService.
///
/// Android crée le TUN avec VpnService.Builder.establish()
/// puis transmet son file descriptor au moteur Rust.
pub struct FdTun {
    file: File,
}

impl FdTun {
    /// Prend possession du FD fourni par l'appelant.
    ///
    /// Le FD doit être valide et ouvert en lecture/écriture.
    pub unsafe fn from_raw_fd(fd: RawFd) -> Result<Self> {
        if fd < 0 {
            anyhow::bail!("invalid TUN file descriptor: {}", fd);
        }

        Ok(Self {
            file: File::from_raw_fd(fd),
        })
    }

    pub fn from_fd(fd: RawFd) -> Result<Self> {
        unsafe { Self::from_raw_fd(fd) }
    }
}

impl TunDevice for FdTun {
    fn read_packet(&mut self) -> Result<Vec<u8>> {
        // IPv4/IPv6 packets are normally well below this size.
        let mut buffer = vec![0u8; 65535];

        let size = self
            .file
            .read(&mut buffer)
            .context("failed to read packet from TUN FD")?;

        buffer.truncate(size);
        Ok(buffer)
    }

    fn write_packet(&mut self, packet: &[u8]) -> Result<()> {
        self.file
            .write_all(packet)
            .context("failed to write packet to TUN FD")
    }
}
