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

## See Also

- SigmaOS-quilt — patch-series state (.pc awareness)
- SigmaOS-dpkg-buildpackage — package build pipeline
- SigmaOS-dget — source fetcher
