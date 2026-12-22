//! The published dumps of the SNES sound CPU firmware, by chip, size and SHA-1.
//!
//! The names and checksums are those of MAME's ROM set `snes`. `emu198x-shell`
//! finds a chip by them whatever its file is called, on its own or in a set's
//! zip.

use emu198x_common_nintendo_snes::ipl;
use emu198x_shell::{DumpPart, KnownFirmware};

use crate::profiles::Model;

const KNOWN: &[KnownFirmware] = &[KnownFirmware::new(
    ipl::FIRMWARE_ID,
    &[DumpPart::whole(
        "spc700.rom",
        0x40,
        "97e352553e94242ae823547cd853eecda55c20f0",
    )],
)];

pub(crate) const fn known_firmware(model: Model) -> &'static [KnownFirmware] {
    match model {
        Model::SnesNtsc | Model::SnesPal | Model::SuperFamicom => KNOWN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dump_is_for_an_image_its_model_takes() {
        for model in Model::ALL {
            let sources = model.firmware_sources();
            for entry in known_firmware(model) {
                assert!(
                    sources.iter().any(|source| source.id == entry.id),
                    "{model:?}: {}",
                    entry.id
                );
                assert_eq!(entry.image_size(), 0x40, "{model:?}: {}", entry.id);
                for part in entry.parts {
                    assert!(part.offset + part.length <= part.size, "{}", part.chip);
                    assert_eq!(part.sha1.len(), 40, "{}", part.chip);
                }
            }
        }
    }
}
