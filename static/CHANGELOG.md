# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.3](https://github.com/jcape/iso4217/compare/iso4217-static-v0.3.2...iso4217-static-v0.3.3) - 2026-12-30

### Added

- add `Currency::from_bytes()`

## [0.3.2](https://github.com/jcape/iso4217/compare/iso4217-static-v0.3.1...iso4217-static-v0.3.2) - 2026-12-19

### Other

- *(deps)* update iso3166-static requirement from 0.4.2 to 0.5.0

## [0.3.1](https://github.com/jcape/iso4217/compare/iso4217-static-v0.3.0...iso4217-static-v0.3.1) - 2026-10-07

### Other

- fix more links
- run taplo on ci and pre-commit
- fix README links

## [0.3.0](https://github.com/jcape/iso4217/compare/iso4217-static-v0.2.4...iso4217-static-v0.3.0) - 2026-10-07

### Added

- implement `core::error::Error`
- use jiff instead of chrono

### Other

- add taplo configuration and format files

## [0.2.4](https://github.com/jcape/iso4217/compare/iso4217-static-v0.2.3...iso4217-static-v0.2.4) - 2026-09-14

### Fixed

- *(docs)* fix unnecessary link issue
- update syn to 3, stronger clippy lints

## [0.2.3](https://github.com/jcape/iso4217/compare/iso4217-static-v0.2.2...iso4217-static-v0.2.3) - 2026-03-01

### Added

- implement serde

### Fixed

- correct alloc inclusion

## [0.2.2](https://github.com/jcape/iso4217/compare/iso4217-static-v0.2.1...iso4217-static-v0.2.2) - 2026-01-15

### Added

- add zerocopy feature

### Other

- fix links
- fix currency link in readme
- document zerocopy feature
- flesh out the readme a bit more, doc features
- cleanup imports in examples.
- fix msrv image in static readme.

## [0.2.1](https://github.com/jcape/iso4217/compare/iso4217-static-v0.2.0...iso4217-static-v0.2.1) - 2026-01-12

### Other

- fix package descriptions
- use for-the-badge for crates, only show crates.io, docs.rs, and msrv

## [0.2.0](https://github.com/jcape/iso4217/compare/iso4217-static-v0.1.0...iso4217-static-v0.2.0) - 2026-01-12

### Other

- add examples to readme, fix us currency from us alpha2
- use tryfrom instead of const
