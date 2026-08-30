use anyhow::{bail, Result};

pub const MAX_FRAME_SIZE: usize = 65535;

pub fn encode_frame(sequence: u64, payload: &[u8]) -> Result<Vec<u8>> {
    if payload.len() > MAX_FRAME_SIZE {
        bail!("frame too large");
    }

    let mut out = Vec::with_capacity(12 + payload.len());
    out.extend_from_slice(&sequence.to_be_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(payload);

    Ok(out)
}

pub fn decode_header(data: &[u8]) -> Result<(u64, usize)> {
    if data.len() < 12 {
        bail!("incomplete frame header");
    }

    let mut seq = [0u8; 8];
    seq.copy_from_slice(&data[..8]);

    let mut len = [0u8; 4];
    len.copy_from_slice(&data[8..12]);

    let sequence = u64::from_be_bytes(seq);
    let payload_len = u32::from_be_bytes(len) as usize;

    if payload_len > MAX_FRAME_SIZE {
        bail!("frame too large");
    }

    Ok((sequence, payload_len))
}
