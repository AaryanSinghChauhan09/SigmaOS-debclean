# SigmaOS-debclean

Category: packaging
Kind: library
Language: Rust

`debclean`-compatible build-artifact cleaner (devscripts). Scans a
Debian source tree and classifies generated artifacts:

- `debian/.debhelper/`, `debian/tmp/`, `debian/debhelper-build-stamp`,
  `debian/files`, `*.debhelper.log`/`*.substvars`/`*.debhelper`
- top-level `*.deb`, `*.buildinfo`, `*.changes`, `*.dsc`, `*.diff.gz`
- `debian/patches/.pc`/`debian/.pc` applied-patch state (opt-in)

Dry-run by default; `--yes` removes. `apply` re-verifies every path
stays under the scanned root (canonicalized) before deleting.
`--xclean` widens the set; `--keep-uploads` preserves
`.dsc`/`.changes`/`.buildinfo`.

## Usage

```sh
debclean [dir]            # dry-run plan
debclean --yes [dir]      # remove
debclean --xclean --yes   # aggressive clean
```

## Library

`classify`, `scan`, `plan`, `apply`, `render_plan`, `CleanOpts`,
`ArtifactKind`.

## Packaging

`scripts/build-deb.sh` builds the binary with cargo and packs it as
`sigmaos-debclean_<ver>_<arch>.deb` via `dpkg-deb` for the SigmaOS Debian
overlay (`SigmaOS-pkgs-deb`, suite `trixie-sigmaos`). The binary
installs as `/usr/bin/sigmaos-debclean` — deliberately **not**
`/usr/bin/debclean` — so it cannot collide with devscripts. Depends:
`libc6`. `tests/build-deb.sh` verifies the package. Flags: `--debug`,
`--output=DIR`, `--version=VER` (default `0.1.0-1` from `Cargo.toml`).

## See Also

- SigmaOS-quilt — patch-series state (.pc awareness)
- SigmaOS-dpkg-buildpackage — package build pipeline
- SigmaOS-dget — source fetcher
