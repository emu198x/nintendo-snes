# nintendo-snes

The Nintendo SNES family: shared SNES wiring, the NTSC and PAL consoles, and the headless runtime.

| Crate | Registry |
|---|---|
| [`emu198x-common-nintendo-snes`](crates/emu198x-common-nintendo-snes) | [crates.io](https://crates.io/crates/emu198x-common-nintendo-snes) |
| [`emu198x-machine-nintendo-snes-ntsc`](crates/emu198x-machine-nintendo-snes-ntsc) | [crates.io](https://crates.io/crates/emu198x-machine-nintendo-snes-ntsc) |
| [`emu198x-machine-nintendo-snes-pal`](crates/emu198x-machine-nintendo-snes-pal) | [crates.io](https://crates.io/crates/emu198x-machine-nintendo-snes-pal) |
| [`emu198x-runtime-nintendo-snes`](crates/emu198x-runtime-nintendo-snes) | [crates.io](https://crates.io/crates/emu198x-runtime-nintendo-snes) |

Part of [Emu198x](https://github.com/emu198x/emu198x), a family of
cycle-accurate retro-computing emulators. Used by the Emu198x SNES binary and the browser fleet.

The runtime recognises the sound CPU's boot ROM in MAME's `snes` set by
checksum, so it finds it in the ROM directory as zips or loose files under any
name.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
