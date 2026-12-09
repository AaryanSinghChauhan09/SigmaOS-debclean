// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! debclean — remove Debian build artifacts from a source tree.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_debclean::{apply, plan, render_plan, scan, CleanOpts};

const USAGE: &str = "usage: debclean [options] [dir]\n\
\x20  Scans a Debian source tree for build artifacts (debhelper stamps,\n\
\x20  logs, substvars, files manifest, .deb/.changes/.dsc/.buildinfo\n\
\x20  outputs) and removes them. Default is dry-run; --yes applies.\n\
\x20options:\n\
\x20      --xclean          also remove .pc state and *.diff.gz (xclean)\n\
\x20      --yes             actually remove (default: dry-run)\n\
\x20      --keep-uploads    keep .dsc/.changes/.buildinfo outputs\n\
\x20  -h, --help            this help\n";

fn main() -> ExitCode {
    let mut root = PathBuf::from(".");
    let mut opts = CleanOpts::debclean();
    let mut apply_it = false;
    let mut positional = Vec::new();
    for a in env::args().skip(1) {
        match a.as_str() {
            "-h" | "--help" => {
                eprint!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "--xclean" => opts = CleanOpts::xclean(),
            "--yes" | "-y" => apply_it = true,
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
    let planned = plan(&artifacts, &opts);
    if planned.is_empty() {
        println!("debclean: nothing to clean in {}", root.display());
        return ExitCode::SUCCESS;
    }
    if !apply_it {
        print!("{}", render_plan(&planned));
        eprintln!(
            "debclean: dry-run — {} artifact(s); re-run with --yes to remove",
            planned.len()
        );
        return ExitCode::SUCCESS;
    }
    match apply(&root, &planned) {
        Ok(removed) => {
            println!("debclean: removed {} artifact(s)", removed.len());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("debclean: removal failed: {e}");
            ExitCode::from(1)
        }
    }
}
