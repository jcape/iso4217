---
name: new-crate
description: >-
  Steps for adding a crate (package) to a Cargo workspace: its name and directory, `Cargo.toml`, `README.md`, source root and workspace entries. Use before creating, renaming or moving a crate, or when working out which directory a workspace crate lives in.
---

# Adding a crate to the workspace

## Name and directory

Every crate name starts with the repository's crate prefix and a `-`. The prefix is the "Crate prefix" under "Repository settings" in `AGENTS.md`, written `<prefix>` below: replace it with that value. If `AGENTS.md` does not set one, ask the user for it rather than guessing.

Crate names map to directories: crate `<prefix>-foo-bar-baz` lives in `foo/bar/baz/` under the repository root (drop the `<prefix>-` and turn each remaining `-` into a `/`). For example, the ISO10383 repository's prefix is `iso10383`, so its [`iso10383-static`](https://github.com/jcape/iso10383/tree/main/static) crate is in `static/`.

## Steps

1. Create the directory with a `Cargo.toml`. Every `[package]` field except `name`, `description` and `readme` is inherited with `.workspace = true`, and the file has `[lints] workspace = true`. Copy the layout of an existing one in the workspace, or [`iso10383-static`'s](https://github.com/jcape/iso10383/blob/main/static/Cargo.toml) if there is none.
2. Write its `README.md`, following the `rust-docs` skill (`.agents/skills/rust-docs/SKILL.md`).
3. Write `src/lib.rs` or `src/main.rs`, following the `rust-style` skill (`.agents/skills/rust-style/SKILL.md`). It starts with the crate doc line and the `README.md` include:

   ```rust,ignore
   //! Parses and checks the order messages.

   #![cfg_attr(doc, doc = include_str!("../README.md"))]
   ```

4. Add the directory to the `members` list of `[workspace]` in the root `Cargo.toml`.
5. Once another crate depends on it, and not before, add a `<prefix>-foo-bar-baz = { path = "foo/bar/baz", version = "..." }` entry to `[workspace.dependencies]`. An unused entry triggers a cargo warning.
6. Update the crate list, and the number of crates, in the "Architecture" section of `AGENTS.md`.
7. Run `cargo deny check`, and resolve what it reports by following the `dependency-checks` skill (`.agents/skills/dependency-checks/SKILL.md`).
