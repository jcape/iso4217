---
name: dependency-checks
description: >-
  How to run `cargo deny check` and resolve what it reports: workspace duplicates, license issues and duplicate versions. Use after every change that touches a `Cargo.toml` or `Cargo.lock`, before adding or updating a dependency, before changing `deny.toml`, and when cargo-deny fails.
---

# Dependency checks (cargo-deny)

Run `cargo deny check` after every change that touches a `Cargo.toml` or `Cargo.lock`, and resolve failures before finishing:

- **Workspace duplicates** (`workspace-duplicate`: a crate is declared directly in more than one member): fix automatically. Move the requirement into the root `[workspace.dependencies]`, keeping any features common to all users there, and replace each member's entry with `foo.workspace = true` (adding member-specific `features = [...]` alongside if needed). Dev and build dependencies count too.
- **License issues**: read the "Licensing" entry under "Repository settings" in `AGENTS.md` first, since it says what the repository's own code must stay compatible with. If there is none, treat the repository as proprietary. Never resolve a license issue by just adding the license to `[licenses] allow`. Find which crate pulls it in (`cargo tree -i <crate>`) and work out what the license would require of us, in particular copyleft obligations (GPL/AGPL/LGPL/MPL/EPL and similar), source-disclosure or network-use clauses, attribution/notice requirements, and patent or field-of-use terms. Then suggest a resolution to the user: a permissively licensed alternative, disabling the feature that pulls the crate in, an `[[licenses.exceptions]]` entry scoped to that one crate when its obligations are compatible with the repository's licensing, or allowing the license globally only when it is permissive. Do not change `deny.toml` for licenses without the user's approval.
- **Duplicate versions** (`multiple-versions`, the same crate at two versions in `Cargo.lock`): first check with `cargo tree -d -i <crate>@<version>` whether the older version can be removed by updating the crate that depends on it (`cargo update -p <dep>`, or raising a requirement in `Cargo.toml`), and do so if it works. If no released version of the depending crates unifies them, ask the user whether to add the crate to `[bans] skip` in `deny.toml` rather than adding it unprompted.
