# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [2.1.1](https://github.com/rusty-projects/dlt_log-rs/compare/v2.1.0...v2.1.1) - 2026-12-30

### Other

- *(deps)* update devcontainer and CI tools ([#196](https://github.com/rusty-projects/dlt_log-rs/pull/196))
- raise minimum Rust version to 1.88 ([#197](https://github.com/rusty-projects/dlt_log-rs/pull/197))
- *(deps)* Bump the "devcontainer" group with 1 update across multiple ecosystems ([#192](https://github.com/rusty-projects/dlt_log-rs/pull/192))
- *(deps)* Bump release-plz/action from 0.5.148 to 0.5.149 in the github-actions group ([#195](https://github.com/rusty-projects/dlt_log-rs/pull/195))
- *(deps)* Bump filelock from 4.2.12 to 4.3.0 in /.devcontainer ([#193](https://github.com/rusty-projects/dlt_log-rs/pull/193))

## [2.1.0](https://github.com/rusty-projects/dlt_log-rs/compare/v2.0.0...v2.1.0) - 2026-12-03

### Added

- skip disabled levels, send text as UTF-8 ([#190](https://github.com/rusty-projects/dlt_log-rs/pull/190))
- send buffered messages on flush ([#184](https://github.com/rusty-projects/dlt_log-rs/pull/184))

### Fixed

- prevent use after free when logging at exit ([#189](https://github.com/rusty-projects/dlt_log-rs/pull/189))

### Other

- do not flood the daemon in log_exit ([#191](https://github.com/rusty-projects/dlt_log-rs/pull/191))
- use version 2 in usage example ([#188](https://github.com/rusty-projects/dlt_log-rs/pull/188))

## [2.0.0](https://github.com/rusty-projects/dlt_log-rs/compare/v1.1.1...v2.0.0) - 2026-12-03

### Added

- [**breaking**] add DltError independent of DLT version ([#180](https://github.com/rusty-projects/dlt_log-rs/pull/180))
- [**breaking**] add InitializeError::AlreadyInitialized ([#181](https://github.com/rusty-projects/dlt_log-rs/pull/181))

### Fixed

- [**breaking**] accept unknown DLT return values ([#179](https://github.com/rusty-projects/dlt_log-rs/pull/179))

### Other

- *(deps)* Bump release-plz/action from 0.5.146 to 0.5.148 in the github-actions group across 1 directory ([#175](https://github.com/rusty-projects/dlt_log-rs/pull/175))
- *(deps)* Bump the "devcontainer" group with 3 updates across multiple ecosystems ([#177](https://github.com/rusty-projects/dlt_log-rs/pull/177))
- cache devcontainer image layers ([#178](https://github.com/rusty-projects/dlt_log-rs/pull/178))
- *(deps)* Bump the "devcontainer" group with 1 update across multiple ecosystems ([#170](https://github.com/rusty-projects/dlt_log-rs/pull/170))
- *(deps)* Bump virtualenv from 21.14.7 to 21.14.13 in /.devcontainer ([#171](https://github.com/rusty-projects/dlt_log-rs/pull/171))
- *(deps)* Bump filelock from 4.1.1 to 4.2.1 in /.devcontainer ([#172](https://github.com/rusty-projects/dlt_log-rs/pull/172))
- *(deps)* Bump release-plz/action from 0.5.142 to 0.5.146 in the github-actions group ([#173](https://github.com/rusty-projects/dlt_log-rs/pull/173))

## [1.1.1](https://github.com/rusty-projects/dlt_log-rs/compare/v1.1.0...v1.1.1) - 2026-10-18

### Other

- list supported DLT versions, tested in CI ([#168](https://github.com/rusty-projects/dlt_log-rs/pull/168))

## [1.1.0](https://github.com/rusty-projects/dlt_log-rs/compare/v1.0.1...v1.1.0) - 2026-10-18

### Added

- implement Display and Error for InitializeError ([#163](https://github.com/rusty-projects/dlt_log-rs/pull/163))

### Fixed

- keep first logger intact on repeated init ([#136](https://github.com/rusty-projects/dlt_log-rs/pull/136))
- show file name of non-static log records ([#135](https://github.com/rusty-projects/dlt_log-rs/pull/135))
- *(deps)* correct Dependabot group config ([#129](https://github.com/rusty-projects/dlt_log-rs/pull/129))

### Other

- fail without DLT daemon if required ([#165](https://github.com/rusty-projects/dlt_log-rs/pull/165))
- use README as crate documentation ([#164](https://github.com/rusty-projects/dlt_log-rs/pull/164))
- document the DLT message length limit ([#162](https://github.com/rusty-projects/dlt_log-rs/pull/162))
- avoid copying messages without NUL bytes ([#161](https://github.com/rusty-projects/dlt_log-rs/pull/161))
- use unique markers in log integration tests ([#160](https://github.com/rusty-projects/dlt_log-rs/pull/160))
- log from multiple threads concurrently ([#159](https://github.com/rusty-projects/dlt_log-rs/pull/159))
- harden GitHub Actions workflows ([#158](https://github.com/rusty-projects/dlt_log-rs/pull/158))
- lint all targets and cancel outdated runs ([#157](https://github.com/rusty-projects/dlt_log-rs/pull/157))
- remove extern crate from example ([#156](https://github.com/rusty-projects/dlt_log-rs/pull/156))
- *(deps)* Bump the "devcontainer" group with 2 updates across multiple ecosystems ([#130](https://github.com/rusty-projects/dlt_log-rs/pull/130))
- run pre-commit hooks on all files ([#134](https://github.com/rusty-projects/dlt_log-rs/pull/134))
- drop onCreateCommand from devcontainer ([#133](https://github.com/rusty-projects/dlt_log-rs/pull/133))
- drop devcontainerId from volume names ([#132](https://github.com/rusty-projects/dlt_log-rs/pull/132))
- persist Claude and gh logins in devcontainer ([#131](https://github.com/rusty-projects/dlt_log-rs/pull/131))
- *(deps)* bump release-plz/action from 0.5.139 to 0.5.142 ([#121](https://github.com/rusty-projects/dlt_log-rs/pull/121))
- unify repo automation conventions ([#127](https://github.com/rusty-projects/dlt_log-rs/pull/127))

## [1.0.1](https://github.com/rusty-projects/dlt_log-rs/compare/v1.0.0...v1.0.1) - 2026-10-04

### Other

- Bind DLT daemon to localhost ([#117](https://github.com/rusty-projects/dlt_log-rs/pull/117))
- Pin devcontainer base image and Python tools ([#116](https://github.com/rusty-projects/dlt_log-rs/pull/116))
- Document risks of logging untrusted data ([#112](https://github.com/rusty-projects/dlt_log-rs/pull/112))
- Avoid leaking DLT context on init errors ([#113](https://github.com/rusty-projects/dlt_log-rs/pull/113))
- Update package index before apt install in release ([#115](https://github.com/rusty-projects/dlt_log-rs/pull/115))
- Use crates.io trusted publishing for releases ([#114](https://github.com/rusty-projects/dlt_log-rs/pull/114))
- Escape NUL bytes in log messages ([#111](https://github.com/rusty-projects/dlt_log-rs/pull/111))
- Move agent instructions to AGENTS.md ([#110](https://github.com/rusty-projects/dlt_log-rs/pull/110))
- Ci security hardening ([#109](https://github.com/rusty-projects/dlt_log-rs/pull/109))
- Update Rust toolchain and fix release CI ([#108](https://github.com/rusty-projects/dlt_log-rs/pull/108))
- Bump ghcr.io/devcontainers/features/rust from 1.5.1 to 1.6.0 ([#105](https://github.com/rusty-projects/dlt_log-rs/pull/105))
- Bump release-plz/action from 0.5.136 to 0.5.139 ([#107](https://github.com/rusty-projects/dlt_log-rs/pull/107))
- Bump release-plz/action from 0.5.131 to 0.5.136 ([#103](https://github.com/rusty-projects/dlt_log-rs/pull/103))
- Update bindgen requirement from 0.72 to 0.73 ([#104](https://github.com/rusty-projects/dlt_log-rs/pull/104))
- Bump release-plz/action from 0.5.129 to 0.5.131 ([#98](https://github.com/rusty-projects/dlt_log-rs/pull/98))
- Update default rust version in devcontainer ([#101](https://github.com/rusty-projects/dlt_log-rs/pull/101))
- Use default rust version in coverage build ([#100](https://github.com/rusty-projects/dlt_log-rs/pull/100))
- Bump actions/checkout from 6 to 7 ([#97](https://github.com/rusty-projects/dlt_log-rs/pull/97))
- Bump ghcr.io/devcontainers/features/rust from 1.5.0 to 1.5.1 ([#99](https://github.com/rusty-projects/dlt_log-rs/pull/99))
- Rename coverage build ([#94](https://github.com/rusty-projects/dlt_log-rs/pull/94))
- Add devcontainer lock file and update CI config ([#93](https://github.com/rusty-projects/dlt_log-rs/pull/93))
- Bump release-plz/action from 0.5.128 to 0.5.129 ([#91](https://github.com/rusty-projects/dlt_log-rs/pull/91))
- Bump devcontainers/ci from 0.3.1900000449 to 0.3.1900000450 ([#92](https://github.com/rusty-projects/dlt_log-rs/pull/92))
- Bump devcontainers/ci from 0.3.1900000417 to 0.3.1900000449 ([#90](https://github.com/rusty-projects/dlt_log-rs/pull/90))
- Bump release-plz/action from 0.5.124 to 0.5.128 ([#85](https://github.com/rusty-projects/dlt_log-rs/pull/85))

## [1.0.0](https://github.com/rusty-projects/dlt_log-rs/compare/v0.1.7...v1.0.0) - 2026-03-14

### Other

- Prepare release 1.0.0: bump version, update Rust versions in CI and devcontainer

## [0.1.7](https://github.com/rusty-projects/dlt_log-rs/compare/v0.1.6...v0.1.7) - 2025-12-11

### Other

- Fix pre-commit on main ([#78](https://github.com/rusty-projects/dlt_log-rs/pull/78))
- Verify compatibility with rust 1.92 ([#77](https://github.com/rusty-projects/dlt_log-rs/pull/77))
- Add tests using dlt-receive ([#76](https://github.com/rusty-projects/dlt_log-rs/pull/76))
- Bump release-plz/action from 0.5.119 to 0.5.120 ([#74](https://github.com/rusty-projects/dlt_log-rs/pull/74))
- Added filename and code line inside log message ([#75](https://github.com/rusty-projects/dlt_log-rs/pull/75))
- Bump actions/checkout from 5 to 6 ([#71](https://github.com/rusty-projects/dlt_log-rs/pull/71))
- Bump release-plz/action from 0.5.118 to 0.5.119 ([#72](https://github.com/rusty-projects/dlt_log-rs/pull/72))
- Verify compatibility with 1.90 and 1.91 ([#70](https://github.com/rusty-projects/dlt_log-rs/pull/70))
- Bump release-plz/action from 0.5.110 to 0.5.118 ([#69](https://github.com/rusty-projects/dlt_log-rs/pull/69))
- Bump actions/checkout from 4 to 5 ([#65](https://github.com/rusty-projects/dlt_log-rs/pull/65))
- Add Rust pre-release versions (beta and nightly) to CI checks with strict compatibility requirements ([#61](https://github.com/rusty-projects/dlt_log-rs/pull/61))

## [0.1.6](https://github.com/rusty-projects/dlt_log-rs/compare/v0.1.5...v0.1.6) - 2025-08-07

### Other

- Add comprehensive GitHub Copilot instructions for DLT log Rust adapter ([#59](https://github.com/rusty-projects/dlt_log-rs/pull/59))
- Include Rust 1.89 in CI testing matrix ([#57](https://github.com/rusty-projects/dlt_log-rs/pull/57))
- Bump release-plz/action from 0.5.108 to 0.5.110 ([#55](https://github.com/rusty-projects/dlt_log-rs/pull/55))
- Bump ghcr.io/devcontainers/features/rust from 1.3.3 to 1.5.0 ([#53](https://github.com/rusty-projects/dlt_log-rs/pull/53))
- Include Rust 1.88 in testing matrix and update development environment ([#51](https://github.com/rusty-projects/dlt_log-rs/pull/51))
- Bump release-plz/action from 0.5.107 to 0.5.108 ([#49](https://github.com/rusty-projects/dlt_log-rs/pull/49))
- Update bindgen requirement from 0.71 to 0.72 ([#48](https://github.com/rusty-projects/dlt_log-rs/pull/48))
- Bump release-plz/action from 0.5.104 to 0.5.107 ([#45](https://github.com/rusty-projects/dlt_log-rs/pull/45))
- Update to rust 1.87 ([#46](https://github.com/rusty-projects/dlt_log-rs/pull/46))

## [0.1.5](https://github.com/rusty-projects/dlt_log-rs/compare/v0.1.4...v0.1.5) - 2025-04-19

### Other

- Add minimal rust version and check multiple rust versions in CI ([#42](https://github.com/rusty-projects/dlt_log-rs/pull/42))
- Bump ghcr.io/devcontainers/features/rust from 1.3.1 to 1.3.2 ([#40](https://github.com/rusty-projects/dlt_log-rs/pull/40))
- Bump release-plz/action from 0.5.94 to 0.5.104 ([#41](https://github.com/rusty-projects/dlt_log-rs/pull/41))
- Bump release-plz/action from 0.5.90 to 0.5.94 ([#33](https://github.com/rusty-projects/dlt_log-rs/pull/33))
- Bump devcontainers/ci from 0.3.1900000349 to 0.3.1900000417 ([#32](https://github.com/rusty-projects/dlt_log-rs/pull/32))
- Bump release-plz/action from 0.5.88 to 0.5.90 ([#30](https://github.com/rusty-projects/dlt_log-rs/pull/30))

## [0.1.4](https://github.com/rusty-projects/dlt_log-rs/compare/v0.1.3...v0.1.4) - 2025-01-25

### Other

- cross-compilation example with yocto ([#28](https://github.com/rusty-projects/dlt_log-rs/pull/28))
- Improve README and lib.rs documentation ([#27](https://github.com/rusty-projects/dlt_log-rs/pull/27))
- update DLT bindings and improve error handling ([#25](https://github.com/rusty-projects/dlt_log-rs/pull/25))

## [0.1.3](https://github.com/rusty-projects/dlt_log-rs/compare/v0.1.2...v0.1.3) - 2025-01-21

### Other

- Important notes ([#23](https://github.com/rusty-projects/dlt_log-rs/pull/23))

## [0.1.2](https://github.com/rusty-projects/dlt_log-rs/compare/v0.1.1...v0.1.2) - 2025-01-21

### Other

- Remove license-file entry from Cargo.toml ([#22](https://github.com/rusty-projects/dlt_log-rs/pull/22))
- update metadata and fix image link in README (#20)

## [0.1.1](https://github.com/rusty-projects/dlt_log-rs/compare/v0.1.0...v0.1.1) - 2025-01-21

### Other

- release v0.1.0 (#16)

## [0.1.0](https://github.com/rusty-projects/dlt_log-rs/releases/tag/v0.1.0) - 2025-01-21

### Other

- Add dependency installation step in release-plz workflow ([#18](https://github.com/rusty-projects/dlt_log-rs/pull/18))
- Remove commented Rust toolchain installation from CI ([#17](https://github.com/rusty-projects/dlt_log-rs/pull/17))
- Update CI workflows and add release-plz configuration ([#15](https://github.com/rusty-projects/dlt_log-rs/pull/15))
- Add contributing guide and update README formatting ([#14](https://github.com/rusty-projects/dlt_log-rs/pull/14))
- Add documentation ([#13](https://github.com/rusty-projects/dlt_log-rs/pull/13))
- Refactor CI workflow and improve code coverage checks ([#12](https://github.com/rusty-projects/dlt_log-rs/pull/12))
- Logging implementation ([#11](https://github.com/rusty-projects/dlt_log-rs/pull/11))
- Add DLT logging support and update devcontainer setup ([#10](https://github.com/rusty-projects/dlt_log-rs/pull/10))
- Change license to MIT ([#9](https://github.com/rusty-projects/dlt_log-rs/pull/9))
- Add DLT bindings and update devcontainer setup ([#8](https://github.com/rusty-projects/dlt_log-rs/pull/8))
- Add devcontainer commands for setup and post-start tasks ([#7](https://github.com/rusty-projects/dlt_log-rs/pull/7))
- Bump actions/checkout from 2 to 4 ([#5](https://github.com/rusty-projects/dlt_log-rs/pull/5))
- Replace Rust CI workflow with devcontainer integration ([#6](https://github.com/rusty-projects/dlt_log-rs/pull/6))
- Add Dependabot configuration for package updates ([#4](https://github.com/rusty-projects/dlt_log-rs/pull/4))
- Add GitHub Actions workflow for Rust CI ([#3](https://github.com/rusty-projects/dlt_log-rs/pull/3))
- Initialize Rust project with basic setup ([#2](https://github.com/rusty-projects/dlt_log-rs/pull/2))
- Add devcontainer and VSCode settings files ([#1](https://github.com/rusty-projects/dlt_log-rs/pull/1))
- Initial commit
