# Who hands out the game's memory on Windows: four choices compared (read 2027-01-02)

**Research date: 2027-01-02.** Each licence below was read that day at its source. What we measured ourselves stands in
`docs/design/render-frame.md`, "Windows' memory manager"; no published comparison of speed for a program like ours was found.

## The question

In a game that had been open for 50 minutes, over 40 % of the main thread's time went into asking Windows for memory and giving it
back, twice as much as in a fresh one. Which memory manager does better, at which price?

## The choices

| Choice | Whose, licence | What it needs | Where it works |
|---|---|---|---|
| **Windows' newer heap** ("segment heap") | Part of Windows, nothing to ship | One line in the program's manifest | [Microsoft](https://learn.microsoft.com/en-us/windows/win32/sbscs/application-manifests): "This element is supported in Windows 10, version 2004 (build 19041) and later." |
| [mimalloc](https://github.com/microsoft/mimalloc) | Microsoft Corporation, Daan Leijen; [MIT](https://raw.githubusercontent.com/microsoft/mimalloc/main/LICENSE) | C source compiled into the game, through a Rust wrapper | Windows, Linux, macOS |
| [snmalloc](https://github.com/microsoft/snmalloc) | Microsoft Corporation; [MIT](https://raw.githubusercontent.com/microsoft/snmalloc/main/LICENSE), its Rust wrapper MIT too | C++ source and a C++ compiler in every build | Windows, Linux, macOS |
| [rpmalloc](https://github.com/EmbarkStudios/rpmalloc-rs) | Mattias Jansson, public domain or MIT; the Rust wrapper Embark Studios, MIT or Apache-2.0 | C source compiled into the game | The wrapper is tested on Windows, Linux and macOS, last changed in March 2025 |

None of them needs any particular graphics card or processor, and none ties us to a maker's hardware.

## The pick: Windows' newer heap

- **No foreign code.** The other three put a C or C++ library under every single allocation of the app, on every system we build for.
  For a few milliseconds on one system that is much to trust and to keep up to date.
- **It also serves what is not ours.** The graphics driver's and Windows' own parts that use the program's normal heap get it too. The
  other three serve Rust code only.
- **One line, and easily taken back.** A Windows older than version 2004 has no such heap and keeps the one it has. Microsoft's page
  doesn't say in words that the line is passed over there; that is how unknown lines of a manifest are treated as far as we know, and
  it has not been tried on such a PC.

**What it is not:** a cure. Asking for less memory in every picture helps on every system, and is looked for by itself
(`scripts/who-asks-for-memory.js`).

**When to look again:** if the newer heap turns out to take more memory on a small PC, or if Linux or a phone shows the same share of time
in its own memory manager. Then mimalloc is the first to try: it is the most used of the three from Rust.
