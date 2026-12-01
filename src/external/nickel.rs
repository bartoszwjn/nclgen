use std::{
    ffi::OsString,
    path::Path,
    process::{Command, Stdio},
};

use anyhow::Context;

pub(crate) fn exec<'a>(
    subcommand: &str,
    import_paths: impl IntoIterator<Item = &'a Path>,
    inputs: impl IntoIterator<Item = &'a Path>,
    apply_contracts: impl IntoIterator<Item = &'a Path>,
    field: Option<&str>,
) -> anyhow::Result<Vec<u8>> {
    let mut command = Command::new(nickel_cmd());
    command.arg(subcommand);

    for import_path in import_paths {
        command.arg("--import-path");
        command.arg(import_path);
    }

    for apply_contract in apply_contracts {
        command.arg("--apply-contract");
        command.arg(apply_contract);
    }

    if let Some(field) = field {
        command.arg("--field");
        command.arg(field);
    }

    for input in inputs {
        command.arg(input);
    }

    command.stderr(Stdio::inherit());

    let output = command
        .output()
        .with_context(|| format!("failed to run {:?} {}", command.get_program(), subcommand))?;

    if !output.status.success() {
        anyhow::bail!("nickel {} failed ({})", subcommand, output.status);
    }

    Ok(output.stdout)
}

fn nickel_cmd() -> OsString {
    if let Some(cmd) = std::env::var_os("NCLGEN_NICKEL_PATH") {
        cmd
    } else {
        "nickel".into()
    }
}
