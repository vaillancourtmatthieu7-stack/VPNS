use anyhow::{bail, Result};
use std::os::fd::RawFd;

pub struct AndroidTun {
    fd: RawFd,
}

impl AndroidTun {
    pub fn from_fd(fd: RawFd) -> Result<Self> {
        if fd < 0 {
            bail!("FD TUN Android invalide");
        }
        Ok(Self { fd })
    }

    pub fn fd(&self) -> RawFd {
        self.fd
    }

    pub fn read_packet(&self, buffer: &mut [u8]) -> Result<usize> {
        if buffer.is_empty() {
            bail!("buffer TUN vide");
        }

        let n = unsafe {
            libc::read(
                self.fd,
                buffer.as_mut_ptr() as *mut libc::c_void,
                buffer.len(),
            )
        };

        if n < 0 {
            return Err(std::io::Error::last_os_error().into());
        }

        Ok(n as usize)
    }

    pub fn write_packet(&self, packet: &[u8]) -> Result<usize> {
        if packet.is_empty() {
            bail!("paquet TUN vide");
        }

        let n = unsafe {
            libc::write(
                self.fd,
                packet.as_ptr() as *const libc::c_void,
                packet.len(),
            )
        };

        if n < 0 {
            return Err(std::io::Error::last_os_error().into());
        }

        Ok(n as usize)
    }
}
