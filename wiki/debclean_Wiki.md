# SigmaOS-debclean Component Wiki

debclean-compatible build-artifact cleaner: classifier (debhelper stamps/logs/substvars/files/.deb/.changes/.dsc/.buildinfo/.pc/diff.gz), dry-run plan, root-confined apply

## Overview

SigmaOS-debclean is a SigmaOS component. **Kind:** library · **Category:** packaging

**Provides:** `debclean`, `sigmaos-debclean`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** stable

**Test evidence:** cargo test: 9 unit tests + 4 AAA CLI integration tests green (xclean .orig/.rej/top-level .pc, quilt applied-patches safety guard, --dry-run --json); clippy -D warnings clean; fmt clean; tests/build-deb.sh: dpkg-deb pack + --help

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** Integrate with SigmaOS-dpkg-buildpackage clean hook

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
