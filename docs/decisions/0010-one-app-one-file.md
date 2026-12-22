# 0010. One app, one file

Status: built, in `83cacd2`.

## Context

Rattle compiles only for Linux on x86-64. A file for another system in the same release was built by something else: rjq's is built by rustc. Nobody has read it or scanned it, yet it would be offered. The website would also prefer an AppImage or a `.deb` that nobody looked at.

## Decision

Of an application's release, the index keeps the one Linux x86-64 file that was read and scanned, with its checksum files and its signature. Nothing else. Libraries are handled as upstream does.

## Consequences

- What is offered is exactly what was read, scanned and run in the sandbox, on every surface.
- No `.deb`, `.rpm` or AppImage of a listed app is offered.
- Nothing is offered for macOS, Windows or ARM64 until Rattle compiles for them.
- On another system a person is told that Rattle programs run on Linux x86-64, and on Windows through WSL2.
- A release can no longer be ambiguous because of files for other systems.
