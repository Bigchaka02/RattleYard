# 0002. Recognise Rattle from the program file

## Context

GitHub does not know the language. It reports Rattle projects as Rust, HTML or Shell. Apps written in Rattle's Rust dialect have no `.rt` file at all.

## Decision

Look at the released program. Rattle has its own linker with a fixed layout, and programs that join Rattle with C or Rust code carry `.rattle.*` sections.

Status: built (step 2), in `crates/core/src/rattle.rs`.

## Consequences

- Checked on 16 real programs and 6 controls with no mistakes.
- It exposed three "Rattle tools" that are written in Rust.
- A native program is known from its first 480 bytes, so stripping does not hide it. A mixed one is known by its `.rattle.text` section.
- The registry must download the Linux x86-64 file. It reuses the answer until the version or files change.
- An app with no such download, or only in a format the registry cannot open, is refused.
- It shows what compiled a program. It does not show that the program is safe.
- Someone could forge it on purpose.
