---
name: rust-style
description: >-
  Rules for writing Rust code that passes a strict clippy configuration: lints, imports and naming paths, function parameters, test modules, blank lines and formatting. Use before writing, changing or reviewing any Rust (`.rs`) code, and when fixing clippy or rustfmt failures.
---

# Rust lint and style rules

These rules assume a strict workspace lint table in the root `Cargo.toml` (clippy `pedantic` plus many `restriction` lints, all `deny`; every crate opts in with `[lints] workspace = true`). That table is the full list of lints. Some rules below are enforced by no lint, so check for them by hand when writing or reviewing code.

## Lints and code rules

- All items, including private ones, need doc comments, and doc paragraphs must end with punctuation (`missing_docs`, `missing_docs_in_private_items`, `doc_paragraphs_missing_punctuation`).
- Public functions/methods need `#[inline]` (`missing_inline_in_public_items`); all types need `Debug` (`missing_debug_implementations`).
- No `unwrap()`, `todo!`, `unimplemented!`, `dbg!`, `println!`/`eprintln!` — log via `tracing`.
- No `unsafe`, no float arithmetic, no `#[allow(...)]` (`allow_attributes`; use `#[expect(...)]` if a lint must be suppressed).
- No `mod.rs` files (`mod_module_files`): use `foo.rs` alongside a `foo/` directory.
- No absolute paths like `std::foo::bar()` inline (`absolute_paths`) — import with `use`.
- Call functions and macros from other crates through their parent module, never as bare imported names: `use core::mem;` then `mem::size_of::<T>()`, not `use core::mem::size_of;` then `size_of()` (likewise `use tokio::signal::unix;` then `unix::signal(..)`, no `as` renames). For a macro at a crate root, write the crate path inline without a `use`: `tracing::info!(..)`, `#[yare::parameterized(..)]`. Calls through a crate root (`fastrand::u64(..)`) already satisfy this. Prelude macros (`assert_eq!`, `format!`) stay bare; derive macros follow the rule for types below. No clippy lint enforces this, so review for it.
- Types, traits, derive macros and constants are imported directly and used by their bare name, never qualified through their module: `use std::fs::File;` then `File`, not `use std::fs;` then `fs::File`, and `#[derive(Parser)]`, not `#[derive(clap::Parser)]` (a derive macro that shares a name with a trait, like `clap::Parser`, comes in with the trait's import). When the name would clash with a type already in scope (defined in the same module, imported elsewhere, or in the prelude, such as `Result`, `Error` or `Option`), alias the import by prefixing the parent module's name in UpperCamelCase: `use std::io::Result as IoResult;`, `use core::fmt::Result as FmtResult;`, `use std::io::Error as IoError;`. The `thiserror` derive is always imported as `use thiserror::Error as ThisError;`, then `#[derive(Debug, ThisError)]`, so it never reads as the `Error` trait. No clippy lint enforces this either.
- Crate-internal items use `pub(crate)`, not `pub` (`unreachable_pub`).
- Functions called from only one place are denied (`single_call_fn`) — inline them.
- Functions with more than seven parameters are denied (`too_many_arguments`, in `complexity`). Never get around it by packing parameters into tuples (`(id, heartbeat): (ApplId, Duration)`) or any other unnamed grouping. A tuple names nothing at the call site, so two values of the same type can be swapped without notice. Use a builder instead. Put the parameters in a struct with private fields, give it a builder with one named setter per parameter, and pass the built struct to the function. Keep the struct private to its module, or `pub(crate)` if another module builds it. Give each optional parameter a default in the builder so that callers set only what they need.
- Tests must live in a `#[cfg(test)]` module at the end of the file, without a `test_` name prefix.

## Public API layout

- A public item whose signature uses a type from another crate either re-exports that type (`pub use other_crate::ExternalThing;`) or wraps it in a newtype, so that users never need to add the other crate themselves. Wrap it when the wrapper adds something, such as limiting the arithmetic allowed on a value (`pub struct BlockHeight(NonZeroU64);` to rule out off-by-one errors) or a trait impl the foreign type lacks, such as serde. Otherwise re-export it.
- Re-export the important public types from the crate root, so that users write `thecrate::SomeType`, not `thecrate::module::SomeType`. Rename a type on export when its bare name is too generic to stand at the root: `pub use crate::module::{Error as SomeError, SomeType};`.
- Group related free functions in a `pub mod` and call them through it (`foonary::frobnicate()`), as the parent-module rule above asks of callers. Do not give them a name prefix (`foonary_frobnicate`), and do not rename them with `as` when re-exporting. Types still go at the crate root, even when their functions live in a module.
- End a lock guard's or other RAII value's life by closing a `{}` scope around the work that needs it, not by calling `drop(guard)`. Bind each guard to its own `let`, inside that scope:

  ```rust,ignore
  fn record(counter: &Mutex<u64>) {
      {
          let mut count = counter.lock();
          *count += 1;
      }

      tracing::debug!("count updated");
  }
  ```

## Style

Prefer turbofish over annotating the binding when a call needs a type hint — write `let x = s.parse::<Foo>()?` and `.collect::<Vec<_>>()`, not `let x: Foo = s.parse()?`.

## Blank lines

Follow every line that closes a block (`}`, or `};`, `});` and the like) with a blank line, unless the next non-whitespace character is another closing brace (the block is the last element of its enclosing block); `} else {` and similar continuations are one line. Likewise, separate each group of related statements, such as creating and then configuring one object, from the lines around it with a blank line, except where the neighbouring line is an opening or closing brace. Match arms (and `tokio::select!` branches) are all or nothing: if any arm of a `match` is followed by a blank line, because its body is a block, then every arm except the last is followed by one, single-line arms included:

```rust,ignore
fn open(config: &Config) -> IoResult<Session> {
    let socket = UdpSocket::bind(config.listen_addr)?;
    socket.set_nonblocking(true)?;
    socket.connect(config.sequencer)?;

    let mut journal = Journal::open(&config.journal)?;
    journal.set_capacity(config.capacity);

    if config.verbose {
        tracing::info!(%config.listen_addr, "socket bound");
    }

    match journal.last() {
        Some(seq) if seq > config.start => {
            tracing::warn!(seq, "journal is ahead");
            journal.truncate(config.start)?;
        }

        Some(_) => tracing::debug!("journal is behind"),

        None => tracing::debug!("journal is empty"),
    }

    Ok(Session { socket, journal })
}
```

## Formatting and imports

Use a 100-column width. Module declarations and imports are grouped by kind and visibility, in this order, with a blank line between groups: `mod`, `pub(crate) mod`, `pub mod`, `use`, `pub(crate) use`, `pub use`. Imports use one `use` per crate (rust-analyzer `granularity.group = "crate"`), each visibility group a single block with no blank lines inside it, in rustfmt's sort order (`std`, external crates such as `tokio`, and `crate::`/`super::`/`self::` are not separated into groups; rust-analyzer `imports.group.enable = false`). Test modules follow the same rule. A local alias goes in its own crate's `use` (`use super::{Foo, Foo as F};`, not a separate `use Foo as F;`). `imports_granularity` is nightly-only, so it is not in a `rustfmt.toml`: after writing code, run the command below, then `cargo fmt --all` to confirm that stable agrees.

```sh
cargo +nightly fmt --all -- --config imports_granularity=Crate
```

Do not pass `group_imports=One`: it would merge the visibility groups, so keeping each group a single block is done by hand.
