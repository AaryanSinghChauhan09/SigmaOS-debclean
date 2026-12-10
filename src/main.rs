// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! debclean — remove Debian build artifacts from a source tree.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_debclean::{
    applied_quilt_patches, apply, plan, render_plan, render_plan_json, scan, CleanOpts,
};

const USAGE: &str = "usage: debclean [options] [dir]\n\
\x20  Scans a Debian source tree for build artifacts (debhelper stamps,\n\
\x20  logs, substvars, files manifest, .deb/.changes/.dsc/.buildinfo\n\
\x20  outputs) and removes them. Default is dry-run; --yes applies.\n\
\x20options:\n\
\x20      --xclean          also remove .pc state, *.diff.gz, *.orig, *.rej\n\
\x20      --dry-run         plan only (default)\n\
\x20      --json            emit machine-readable JSON output\n\
\x20      --yes, -y         actually remove (default: dry-run)\n\
\x20      --force           allow removing .pc even when quilt patches are applied\n\
\x20      --keep-uploads    keep .dsc/.changes/.buildinfo outputs\n\
\x20  -h, --help            this help\n";

fn main() -> ExitCode {
    let mut root = PathBuf::from(".");
    let mut opts = CleanOpts::debclean();
    let mut apply_it = false;
    let mut json_out = false;
    let mut force = false;
    let mut positional = Vec::new();
    for a in env::args().skip(1) {
        match a.as_str() {
            "-h" | "--help" => {
                eprint!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "--xclean" => opts = CleanOpts::xclean(),
            "--dry-run" => apply_it = false,
            "--json" => json_out = true,
            "--yes" | "-y" => apply_it = true,
            "--force" => force = true,
            "--keep-uploads" => opts.include_uploads = false,
            s if s.starts_with('-') => {
                eprintln!("debclean: unknown option {s:?}");
                eprint!("{USAGE}");
                return ExitCode::from(2);
            }
            s => positional.push(s.to_string()),
        }
    }
    if let Some(p) = positional.first() {
        root = PathBuf::from(p);
    }

    let artifacts = match scan(&root) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("debclean: cannot scan {}: {e}", root.display());
            return ExitCode::from(1);
        }
    };
    let applied_patches = applied_quilt_patches(&root);
    let planned = plan(&artifacts, &opts);

    if apply_it && opts.include_pc && !applied_patches.is_empty() && !force {
        eprintln!(
            "debclean: refusing to remove .pc with {} applied quilt patch(es) ({}); run `quilt pop -a` or pass --force",
            applied_patches.len(),
            applied_patches.join(", ")
        );
        return ExitCode::from(1);
    }

    if !apply_it {
        if json_out {
            print!(
                "{}",
                render_plan_json(&root, &planned, &applied_patches, true)
            );
        } else if planned.is_empty() {
            println!("debclean: nothing to clean in {}", root.display());
        } else {
            print!("{}", render_plan(&planned));
            eprintln!(
                "debclean: dry-run — {} artifact(s); re-run with --yes to remove",
                planned.len()
            );
        }
        return ExitCode::SUCCESS;
    }

    if planned.is_empty() {
        if json_out {
            print!(
                "{}",
                render_plan_json(&root, &planned, &applied_patches, false)
            );
        } else {
            println!("debclean: nothing to clean in {}", root.display());
        }
        return ExitCode::SUCCESS;
    }

    match apply(&root, &planned) {
        Ok(removed) => {
            if json_out {
                print!(
                    "{}",
                    render_plan_json(&root, &planned, &applied_patches, false)
                );
            } else {
                println!("debclean: removed {} artifact(s)", removed.len());
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("debclean: removal failed: {e}");
            ExitCode::from(1)
        }
    }
}
