use crate::utils::*;
use anyhow::Result;
use predicates::prelude::*;

#[test]
fn clarifies_local_license_with_original_checksum() -> Result<()> {
    let text = include_str!("../../LICENSE-MIT").replace("Embark Studios", "José García");
    let package = Package::builder().file("LICENSE", &text).build()?;
    let digest = ring::digest::digest(&ring::digest::SHA256, text.as_bytes());
    let checksum = cargo_about::to_hex(digest.as_ref());

    CargoAbout::new(&package)?
        .arg("clarify")
        .arg("LICENSE")
        .arg("path")
        .arg(".")
        .assert()
        .success()
        .stdout(predicate::str::contains("license = 'MIT'"))
        .stdout(predicate::str::contains(format!("checksum = '{checksum}'")));

    Ok(())
}
