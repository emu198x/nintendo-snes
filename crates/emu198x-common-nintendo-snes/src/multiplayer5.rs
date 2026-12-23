//! The MultiPlayer 5: an adapter in controller port 2 for up to five players.
//!
//! Port 1 keeps its own pad. The adapter has four connectors, numbered 2 to
//! 5, and sends two of them at a time down port 2's two data lines. Bit 7 of
//! `$4201` picks the pair: 1 for connectors 2 and 3, 0 for 4 and 5. The latch
//! reaches all four pads; reads clock only the pair picked.
//!
//! While the latch is high the second data line reads 1. Released, it goes
//! back to pad data, whose identifying bits are 0. A game finds the adapter
//! by that difference.
//!
//! This models the adapter with its switch at 5P. At 2P it passes connector 2
//! straight through, which is the same as having no adapter.
//!
//! Source: Nintendo, *Super NES Development Manual*, Book II, section 4,
//! chapters 9 ("MultiPlayer 5 Specifications") and 10 ("MultiPlayer 5
//! Supplied BIOS"). That the first data line reads 0 while the latch is high
//! comes from the Super Famicom Development Wiki, "Controllers"; the manual
//! says only that devices sending data then do not work with the adapter.

use serde::{Deserialize, Serialize};

use crate::pad::Pad;

/// What is plugged into the controller ports.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputDevices {
    /// A standard pad in each port.
    #[default]
    Controllers,
    /// A pad in port 1 and a MultiPlayer 5 with four pads in port 2.
    MultiPlayer5,
}

/// The adapter's pads on connectors 3, 4 and 5. Connector 2's is the
/// console's own second pad.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MultiPlayer5 {
    pub pads: [Pad; 3],
}

impl Default for MultiPlayer5 {
    fn default() -> Self {
        Self {
            pads: [Pad::new(true), Pad::new(true), Pad::new(true)],
        }
    }
}

impl MultiPlayer5 {
    pub(crate) fn latch(&mut self, level: bool) {
        for pad in &mut self.pads {
            pad.latch(level);
        }
    }

    /// Clock port 2: bit 0 is the first data line, bit 1 the second.
    pub(crate) fn data(&mut self, pad2: &mut Pad, latched: bool, first_pair: bool) -> u8 {
        if latched {
            return 0b10;
        }
        let [pad3, pad4, pad5] = &mut self.pads;
        let (low, high) = if first_pair {
            (pad2, pad3)
        } else {
            (pad4, pad5)
        };
        low.data() | high.data() << 1
    }
}
