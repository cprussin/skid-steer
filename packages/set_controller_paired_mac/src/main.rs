//! Meant to change the MAC address a `DualShock` 4 is paired to. It only prints
//! the address so far.
use {anyhow::Context, clap::Parser, hidapi::HidApi};

const VENDOR: u16 = 0x054c;
const PRODUCT: u16 = 0x09cc;
const MAC_REPORT_ID: u8 = 0x12;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {}

fn main() -> anyhow::Result<()> {
    Cli::parse();
    let api = HidApi::new()?;
    let device = api
        .open(VENDOR, PRODUCT)
        .context("Cannot open DualShock 4 (2nd Generation) controller")?;
    let mut buf: [u8; 16] = [0; 16];
    buf[0] = MAC_REPORT_ID;
    device.get_feature_report(&mut buf)?;
    println!(
        "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
        buf[15], buf[14], buf[13], buf[12], buf[11], buf[10]
    );
    Ok(())
}
