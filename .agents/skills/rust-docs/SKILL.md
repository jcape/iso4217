---
name: rust-docs
description: >-
  Rules for writing Rust documentation: doc comments, crate READMEs, `# Errors` sections, examples and doctests. Use before writing or changing any doc comment (`///`, `//!`) or crate `README.md`, including when adding or changing a Rust item, since every item needs a doc comment, and when reviewing documentation.
---

# Writing Rust documentation

These rules cover every doc comment (`///`, `//!`) and every crate `README.md`. Follow them when you write a new item, and rewrite an existing doc comment to match when you change the item it documents.

Each crate's `README.md` is included as its crate-level docs (`#![cfg_attr(doc, doc = include_str!("../README.md"))]`), so README content must be valid rustdoc (intra-doc links like ``[`init()`]`` resolve against the crate).

- Write for a fifth-grade reading level. Use short, common words and short sentences, one idea per sentence. Leave out jargon a reader would have to look up, but keep the standard term when the field has one (UDP, socket, mutex, sequence number, replica, busy-poll): name it, and say what it means in plain words the first time a page uses it if that helps.
- The first paragraph is one short sentence that reads like a sub-heading: at most 60 characters, and ideally under 50, ending with a period. It says what the item does (a function or method) or what it is (a type, constant or module), and nothing more. Start a function's summary with a verb in the third person ("Writes", "Returns", "Opens"). Rustdoc shows this sentence alone in item lists, and clap shows it as the short `--help` text, so it must make sense on its own. Leave out details such as units, defaults, limits, formats and examples; they go in the next paragraph.
- The second paragraph gives the details the summary left out, such as units, defaults, limits, formats, and what the item returns or changes.
- Every later paragraph explains why: why the item exists, why it works the way it does, and what would go wrong without it. Do not repeat the summary or walk through the code line by line; the reader can see the code. Keep the standard `# Errors`, `# Panics` and `# Examples` sections where they apply.
- A function or method that returns a `Result` has an `# Errors` section that lists, as a bullet list, every error it can return and what triggers each one:

  ```markdown
  # Errors

  - [`FrameError::Short`] when the buffer is too short to hold a frame header.
  - [`FrameError::Parse(_)`](FrameError::Parse) when the body cannot be parsed. See the inner
    error for the cause.
  - Any error returned by [`Journal::append`].
  ```

  - Give each variant its own item, linked with an intra-doc link. Rustdoc cannot resolve a link written with a pattern such as ``[`Error::Parse(_)`]``, so give the target explicitly: ``[`Error::Parse(_)`](Error::Parse)``.
  - Say what triggers it in terms the caller can see or check (an input, the state of a file or socket, the peer), not in terms of the function's own code.
  - For an error passed on unchanged from another call, write "Any error returned by" and link that call rather than repeating its list. For an error with no variants of its own, such as `std::io::Error`, name the `ErrorKind`s that the function itself causes, where it has any, and then the calls whose errors it passes on.
  - If the variant holds an inner error (a `#[source]` or `#[from]` field), say so, as in the example, so the caller knows where to look for the cause.
  - List the errors in the order that the function can meet them. Add a paragraph after the list only for what the list cannot say, such as the state the function leaves behind when it fails.
  - Each item may start with its link and continue with a "when" clause rather than a full sentence, as in the example; the grammar rule below does not apply to it. It still ends with a period, and any sentence that follows it in the same item is complete.
- Every paragraph after the first has at least two sentences, including the paragraphs under `# Errors` and `# Panics`. If a paragraph has only one thing to say, add the sentence that completes it (what follows from it, why it matters, or the case it does not cover), or merge it into the paragraph next to it. Never add a sentence only to reach the count. Code blocks, headings and list items are not paragraphs.
- Write every sentence and every paragraph with correct grammar:
  - Each sentence is complete. It has a subject and a verb that agree, and it ends with a period, question mark or exclamation mark. There are no sentence fragments, no run-on sentences, and no bare lists of facts joined by colons and semicolons. The one exception is a summary sentence that starts with a verb, such as a function's or a flag field's, which leaves its subject out by rustdoc custom ("Returns the next number.", "Tells whether the queue is full.").
  - Words are spelled correctly, and commas, apostrophes and articles (a, an, the) are used as in ordinary written English. Pronouns refer clearly to one noun, and tenses agree within a paragraph.
  - Each paragraph is about one topic. Its sentences follow from one another in a logical order, and the first sentence of the paragraph says what the paragraph is about.
- Be plain. No praise of the code ("elegant", "robust", "blazingly fast"), no flowery words, no sales talk, and no cliches ("under the hood", "out of the box", "heavy lifting").
- Give a method or function an `# Examples` section with a doctest when it takes only a few lines of setup, such as parsing a value or building a small struct. Skip the example when it would need a socket, a thread, a file on disk or a running service.
- Put larger examples, which show several items working together, in the module or type documentation instead of on each method.
- Doctests run only on the public items of library crates. In a binary crate, or on a private item, show the command line in a ```` ```sh ```` block, or mark a Rust example ```` ```rust,ignore ```` and say why it cannot run.
- Write doctests like the rest of the code: no `unwrap()` (end with `# Ok::<(), FooError>(())` and use `?`), keep `use` lines visible so the reader can see where each name comes from, and hide only boilerplate lines (start them with `#`). Run them with `cargo test --doc --workspace`, since `cargo nextest` does not run doctests.
