//! Whether a program was compiled by Rattle, read from the file itself.
//! GitHub does not know the language, and an app written in Rattle's Rust
//! dialect has no `.rt` file, so nothing else tells for sure. Nothing here
//! runs a program, and any bytes at all are a valid question.

use serde::{Deserialize, Serialize};

/// How Rattle built one program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Build {
    /// Compiled and linked by Rattle alone.
    Native,
    /// Compiled by Rattle and joined with C or Rust code by another linker.
    Mixed,
}

/// Bytes of a program [`detect`] needs to know a native one.
#[cfg(test)]
const NATIVE_PREFIX: usize = 480;

/// How Rattle built `program`, or `None` when it did not.
pub fn detect(program: &[u8]) -> Option<Build> {
    if program.get(..6)? != b"\x7fELF\x02\x01" || u16_at(program, 18)? != 62 {
        return None;
    }
    if is_native(program) == Some(true) {
        Some(Build::Native)
    } else if has_section(program, b".rattle.text") == Some(true) {
        Some(Build::Mixed)
    } else {
        None
    }
}

/// Rattle's own linker writes one fixed layout: seven program headers right
/// after the file header, and its build id right after them. It is there in
/// a stripped file too, which can have no section names left. The first four
/// say what to load, and a project's own tool may arrange those anew, as
/// Bob's does since 1.2.1: they may be any mix, and the rest must be Rattle's.
fn is_native(elf: &[u8]) -> Option<bool> {
    const LOAD: u32 = 1;
    const DYNAMIC: u32 = 2;
    const NOTE: u32 = 4;
    const PHDR: u32 = 6;
    const GNU_STACK: u32 = 0x6474_e551;
    const R: u32 = 4;
    const RW: u32 = 6;
    /// The headers that say what to load, and those after them.
    const LOADED: usize = 4;
    const REST: [(u32, u32); 3] = [(DYNAMIC, R), (GNU_STACK, RW), (NOTE, R)];
    const HEADERS: usize = LOADED + REST.len();
    const HEADERS_AT: usize = 64;
    const HEADER_SIZE: usize = 56;
    const NOTE_AT: usize = 456;
    // namesz 4, descsz 8, NT_GNU_BUILD_ID.
    const BUILD_ID: &[u8] = b"\x04\0\0\0\x08\0\0\0\x03\0\0\0GNU\0";

    let header = u16_at(elf, 16)? == 3
        && u64_at(elf, 32)? == HEADERS_AT as u64
        && usize::from(u16_at(elf, 54)?) == HEADER_SIZE
        && usize::from(u16_at(elf, 56)?) == HEADERS;
    if !header {
        return Some(false);
    }
    for i in 0..HEADERS {
        let at = HEADERS_AT + i * HEADER_SIZE;
        let (kind, flags) = (u32_at(elf, at)?, u32_at(elf, at + 4)?);
        let as_rattle_does = match i.checked_sub(LOADED) {
            None => matches!(kind, PHDR | LOAD),
            Some(i) => (kind, flags) == REST[i],
        };
        if !as_rattle_does {
            return Some(false);
        }
    }
    let note = HEADERS_AT + (HEADERS - 1) * HEADER_SIZE;
    Some(
        u64_at(elf, note + 8)? == NOTE_AT as u64
            && u64_at(elf, note + 32)? == 24
            && elf.get(NOTE_AT..NOTE_AT + BUILD_ID.len())? == BUILD_ID
            && elf.len() >= NOTE_AT + 24,
    )
}

/// Whether a program or library has a section of this name. Object files,
/// which are not programs yet, do not count.
fn has_section(elf: &[u8], name: &[u8]) -> Option<bool> {
    if !matches!(u16_at(elf, 16)?, 2 | 3) {
        return Some(false);
    }
    let table = usize::try_from(u64_at(elf, 40)?).ok()?;
    let size = usize::from(u16_at(elf, 58)?);
    let count = usize::from(u16_at(elf, 60)?);
    if size < 64 {
        return Some(false);
    }
    let section = |i: usize| table.checked_add(i.checked_mul(size)?);
    let names = section(usize::from(u16_at(elf, 62)?))?;
    let from = usize::try_from(u64_at(elf, names.checked_add(24)?)?).ok()?;
    let len = usize::try_from(u64_at(elf, names.checked_add(32)?)?).ok()?;
    let names = elf.get(from..from.checked_add(len)?)?;
    Some((0..count).map_while(section).any(|at| {
        u32_at(elf, at)
            .and_then(|start| names.get(start as usize..))
            .and_then(|rest| rest.strip_prefix(name))
            .is_some_and(|rest| rest.first() == Some(&0))
    }))
}

fn bytes_at<const N: usize>(bytes: &[u8], at: usize) -> Option<[u8; N]> {
    bytes.get(at..at.checked_add(N)?)?.try_into().ok()
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    bytes_at(bytes, at).map(u16::from_le_bytes)
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    bytes_at(bytes, at).map(u32::from_le_bytes)
}

fn u64_at(bytes: &[u8], at: usize) -> Option<u64> {
    bytes_at(bytes, at).map(u64::from_le_bytes)
}

/// One program in a download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Program {
    pub name: String,
    /// `None`: not compiled by Rattle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<Build>,
    /// In bytes. 0: not recorded.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub size: u64,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

impl Program {
    /// The program `name`, whose file holds `bytes`.
    pub fn read(name: String, bytes: &[u8]) -> Program {
        Program {
            name,
            build: detect(bytes),
            size: bytes.len() as u64,
        }
    }
}

/// What the registry builder found in the file an app installs on Linux
/// x86-64, the only system Rattle compiles for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Download {
    pub file: String,
    /// The programs it puts on PATH.
    pub programs: Vec<Program>,
}

/// A whole download, in one word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Every program was compiled and linked by Rattle.
    Native,
    /// Every program was compiled by Rattle, at least one of them joined with
    /// C or Rust code.
    Mixed,
    /// Some programs are not Rattle's.
    Partly,
}

impl Kind {
    /// How the app was built, for a fact on its page.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Native => "Rattle, native",
            Kind::Mixed => "Rattle with C or Rust code",
            Kind::Partly => "Only partly Rattle",
        }
    }
}

impl Download {
    /// `None` when no program in it is Rattle's; the registry refuses those.
    pub fn kind(&self) -> Option<Kind> {
        let has = |build| self.programs.iter().any(|p| p.build == build);
        match (has(Some(Build::Native)), has(Some(Build::Mixed)), has(None)) {
            (false, false, _) => None,
            (_, _, true) => Some(Kind::Partly),
            (_, true, false) => Some(Kind::Mixed),
            (true, false, false) => Some(Kind::Native),
        }
    }

    /// The programs `keep` picks, by name: "a, b and c".
    pub fn names(&self, keep: impl Fn(Option<Build>) -> bool) -> String {
        // From the app's archive, by way of an index.
        let names: Vec<String> = self
            .programs
            .iter()
            .filter(|p| keep(p.build))
            .map(|p| crate::api::clean(&p.name, 64))
            .collect();
        match names.split_last() {
            Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
            _ => names.concat(),
        }
    }

    /// A download of this kind, for tests.
    #[doc(hidden)]
    pub fn example(kind: Kind) -> Download {
        let program = |name: &str, build| Program {
            name: name.into(),
            build,
            size: 0,
        };
        Download {
            file: "tool-x86_64-linux.tar.gz".into(),
            programs: match kind {
                Kind::Native => vec![program("tool", Some(Build::Native))],
                Kind::Mixed => vec![program("tool", Some(Build::Mixed))],
                Kind::Partly => vec![program("tool", Some(Build::Native)), program("helper", None)],
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first 480 bytes of real programs; `rust-` ones are controls.
    fn prefixes() -> Vec<(String, Vec<u8>)> {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/elf");
        let mut found: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap())
            .map(|e| (e.file_name().into_string().unwrap(), std::fs::read(e.path()).unwrap()))
            .collect();
        found.sort();
        found
    }

    /// A program with these section names and nothing else.
    fn elf(kind: u16, sections: &[&str]) -> Vec<u8> {
        let mut names = vec![0];
        let mut starts = vec![0u32];
        for s in sections.iter().chain(&[".shstrtab"]) {
            starts.push(names.len() as u32);
            names.extend(s.bytes().chain([0]));
        }
        let table = 64 + names.len();
        let mut out = vec![0; 64];
        out[..6].copy_from_slice(b"\x7fELF\x02\x01");
        out[16..18].copy_from_slice(&kind.to_le_bytes());
        out[18..20].copy_from_slice(&62u16.to_le_bytes());
        out[40..48].copy_from_slice(&(table as u64).to_le_bytes());
        out[58..60].copy_from_slice(&64u16.to_le_bytes());
        out[60..62].copy_from_slice(&(starts.len() as u16).to_le_bytes());
        out[62..64].copy_from_slice(&(starts.len() as u16 - 1).to_le_bytes());
        out.extend(&names);
        for start in starts {
            let mut header = [0; 64];
            header[..4].copy_from_slice(&start.to_le_bytes());
            header[24..32].copy_from_slice(&64u64.to_le_bytes());
            header[32..40].copy_from_slice(&(names.len() as u64).to_le_bytes());
            out.extend(header);
        }
        out
    }

    #[test]
    fn real_programs_are_told_apart() {
        let all = prefixes();
        assert!(all.iter().filter(|(n, _)| !n.starts_with("rust-")).count() >= 3);
        assert!(all.iter().any(|(n, _)| n.starts_with("rust-")));
        for (name, bytes) in all {
            assert_eq!(bytes.len(), NATIVE_PREFIX, "{name}");
            let expected = (!name.starts_with("rust-")).then_some(Build::Native);
            assert_eq!(detect(&bytes), expected, "{name}");
        }
    }

    /// Bob 1.3 has its own four headers that say what to load, and no others.
    #[test]
    fn a_header_that_is_not_rattles_is_not_native() {
        let bob = include_bytes!("../tests/data/elf/bob-1.3");
        for header in 0..7 {
            let mut other = bob.to_vec();
            other[64 + header * 56..][..4].copy_from_slice(&0x6474_e552_u32.to_le_bytes());
            assert_eq!(detect(&other), None, "GNU_RELRO as header {header}");
        }
    }

    #[test]
    fn a_program_joined_with_other_code_is_mixed() {
        assert_eq!(detect(&elf(3, &[".text", ".rattle.text"])), Some(Build::Mixed));
        assert_eq!(detect(&elf(2, &[".rattle.text"])), Some(Build::Mixed));
        assert_eq!(detect(&elf(3, &[".text", ".rattle.text.cold", "x.rattle.text"])), None);
        assert_eq!(detect(&elf(1, &[".rattle.text"])), None, "an object file");
    }

    #[test]
    fn broken_files_are_not_rattles_and_never_panic() {
        assert_eq!(detect(b""), None);
        assert_eq!(detect(b"#!/bin/sh\n"), None);
        let native = prefixes().remove(0).1;
        for len in 0..native.len() {
            assert_eq!(detect(&native[..len]), None, "cut at {len}");
        }
        for good in [native, elf(3, &[".text", ".rattle.text"])] {
            for len in 0..good.len() {
                detect(&good[..len]);
            }
            for at in 0..good.len() {
                for byte in [0, 0x7f, 0xff] {
                    let mut bad = good.clone();
                    bad[at] = byte;
                    detect(&bad);
                    let end = (at + 8).min(bad.len());
                    bad[at..end].fill(byte);
                    detect(&bad);
                }
            }
        }
    }

    #[test]
    fn a_download_is_as_good_as_its_programs() {
        for kind in [Kind::Native, Kind::Mixed, Kind::Partly] {
            assert_eq!(Download::example(kind).kind(), Some(kind));
        }
        let mut d = Download::example(Kind::Partly);
        assert_eq!(d.names(|b| b.is_none()), "helper");
        assert_eq!(d.names(|_| true), "tool and helper");
        d.programs[0].build = None;
        assert_eq!(d.kind(), None);
        d.programs.clear();
        assert_eq!(d.kind(), None);
    }
}
