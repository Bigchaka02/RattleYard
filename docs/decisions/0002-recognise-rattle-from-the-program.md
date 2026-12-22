# 0002. Recognise Rattle from the program file

## Context

GitHub does not know the language. It reports Rattle projects as Rust, HTML or Shell. Apps written in Rattle's Rust dialect have no `.rt` file at all.

## Decision

Look at the released program. Rattle has its own linker with a fixed layout, and programs that join Rattle with C or Rust code carry `.rattle.*` sections.

## Consequences

- Checked on 16 real programs and 6 controls with no mistakes.
- It exposed three "Rattle tools" that are written in Rust.
- It shows what compiled a program. It does not show that the program is safe.
- Someone could forge it on purpose.
