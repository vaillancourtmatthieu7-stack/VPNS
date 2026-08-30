use anyhow::Result;

/// Point d'entrée du client VPNS.
pub fn run() -> Result<()> {
    println!("VPNS REAL CLIENT");
    println!("TUN -> encrypted transport -> server");
    Ok(())
}
