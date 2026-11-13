use assert_cmd::cargo::*;
use predicates::prelude::*;

#[test]
fn scenario1() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = cargo_bin_cmd!("termgloss");

    cmd.arg("tests/input.typ").arg("-o").arg("-");
    cmd.assert()
        .success()
        .stdout(predicate::str::diff(include_str!("expected.typ")));

    Ok(())
}

#[test]
fn split_at_commas() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = cargo_bin_cmd!("termgloss");

    cmd.arg("tests/input2.typ")
        .arg("--split-at-commas")
        .arg("--confer=Siehe")
        .arg("-o")
        .arg("-");
    cmd.assert()
        .success()
        .stdout(predicate::str::diff(include_str!("expected2.typ")));

    Ok(())
}
