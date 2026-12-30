---
name: markdown-style
description: >-
  Rules for laying out Markdown files: one line per paragraph, list item and heading, with no hard wrapping. Use before writing, changing or reviewing any `.md` file, such as `AGENTS.md`, a crate `README.md` or a skill's `SKILL.md`.
---

# Markdown layout

Markdown files are not hard-wrapped. Each paragraph, list item and heading is written on one line, however long it is. The editor soft-wraps long lines for display, so nobody needs to wrap them by hand.

A skill's front matter follows the same rule. Its `description` is one line under `description: >-`, so YAML reads it as one string either way.

## Editing

- Do not add line breaks to keep a line under a column limit. No column limit applies to Markdown.
- Do not reflow the text around an edit. Change only the words that need to change, so that the diff shows only them.
- When a new sentence is added to a paragraph, add it to the paragraph's line. Do not start a new line for it.

## Where line breaks stay

Line breaks stay only where Markdown needs them. They go between blocks, such as paragraphs, headings and code blocks, and between list items. A nested list item starts on its own line, with its indent.

Code blocks are kept exactly as written, line by line. A long shell command in a code block may still be split with a trailing `\`, since that break is part of the command.

## Why

markdownlint's `line-length` rule is off in `.markdownlint-cli2.jsonc`, so a long line never fails a lint. Hand-wrapped text has to be reflowed after every edit, which makes noisy diffs and hides the real change.

## Other files

The 100-column width in the `rust-style` skill is for `.rs` files only. Rust doc comments (`///`, `//!`) still wrap at 100 columns, since each of their lines is a line of source code that rustfmt and diffs see.
