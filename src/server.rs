use anyhow::Result;

/// Point d'entrée du serveur VPNS.
pub fn run() -> Result<()> {
    println!("VPNS REAL SERVER");
    println!("transport -> decrypt -> routing -> Internet");
    Ok(())
}
