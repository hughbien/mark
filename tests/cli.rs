use assert_cmd::cargo::cargo_bin_cmd;
use predicates::str::contains;

use mark_core::DEFAULT_NAME;

#[test]
fn greets_the_default_recipient() {
    cargo_bin_cmd!()
        .assert()
        .success()
        .stdout(format!("Hello {DEFAULT_NAME}!\n"))
        .stderr("");
}

#[test]
fn accepts_a_name_with_spaces() {
    cargo_bin_cmd!()
        .arg("Ada Lovelace")
        .assert()
        .success()
        .stdout("Hello Ada Lovelace!\n")
        .stderr("");
}

#[test]
fn accepts_a_name_starting_with_a_dash_after_the_separator() {
    cargo_bin_cmd!()
        .args(["--", "-Ada"])
        .assert()
        .success()
        .stdout("Hello -Ada!\n")
        .stderr("");
}

#[test]
fn help_and_version_go_to_stdout() {
    for flag in ["-h", "--help"] {
        cargo_bin_cmd!()
            .arg(flag)
            .assert()
            .success()
            .stdout(contains(concat!("Usage: ", env!("CARGO_PKG_NAME"))))
            .stdout(contains("[NAME]"))
            .stderr("");
    }
    for flag in ["-V", "--version"] {
        cargo_bin_cmd!()
            .arg(flag)
            .assert()
            .success()
            .stdout(concat!(
                env!("CARGO_PKG_NAME"),
                " ",
                env!("CARGO_PKG_VERSION"),
                "\n"
            ))
            .stderr("");
    }
}

#[test]
fn invalid_arguments_report_usage_errors_on_stderr() {
    for args in [&["--unknown"][..], &[""], &["Ada", "Grace"]] {
        cargo_bin_cmd!()
            .args(args)
            .assert()
            .code(2)
            .stdout("")
            .stderr(contains("error:"));
    }
}
