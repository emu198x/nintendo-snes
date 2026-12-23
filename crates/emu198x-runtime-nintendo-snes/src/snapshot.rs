//! Postcard-encoded snapshot envelope for the Super NES.
//!
//! Serialises the live machine, mid-DMA included: the scheduler's frames
//! are part of it, so a restore resumes at the exact master clock. A
//! borrowing envelope for encode, an owning one for decode.

use emu198x_common_nintendo_snes::{InputDevices, MultiPlayer5, Snes};
use emu198x_shell::{MachineCore, MachineError, MachineTime};
use serde::{Deserialize, Serialize};

use crate::runtime::SnesRuntime;

/// V2 retains the IPL even without a cartridge. V1 can be recovered exactly
/// only when its machine carries the firmware bytes.
const SNAPSHOT_VERSION: u16 = 2;

/// V3 is V2 followed by the MultiPlayer 5. It is written only while one is
/// plugged in, so every other save stays readable by older releases.
const MULTIPLAYER5_VERSION: u16 = 3;

#[derive(Serialize)]
struct SnesSnapshotRefV2<'a> {
    version: u16,
    time: u64,
    model_id: &'a str,
    ipl: Option<&'a [u8]>,
    machine: Option<&'a Snes>,
}

#[derive(Deserialize)]
struct SnesSnapshotV2 {
    version: u16,
    time: u64,
    model_id: String,
    ipl: Option<Vec<u8>>,
    machine: Option<Snes>,
}

#[derive(Deserialize)]
struct SnesSnapshotV1 {
    version: u16,
    time: u64,
    model_id: String,
    machine: Option<Snes>,
}

pub(crate) fn encode(runtime: &SnesRuntime) -> Result<Vec<u8>, MachineError> {
    let adapter = match runtime.input_devices() {
        InputDevices::Controllers => None,
        InputDevices::MultiPlayer5 => Some(
            runtime
                .machine()
                .and_then(|m| m.multiplayer5.clone())
                .unwrap_or_default(),
        ),
    };
    let snapshot = SnesSnapshotRefV2 {
        version: if adapter.is_some() {
            MULTIPLAYER5_VERSION
        } else {
            SNAPSHOT_VERSION
        },
        time: runtime.time().get(),
        model_id: runtime.model_id(),
        ipl: runtime.snapshot_ipl(),
        machine: runtime.machine().map(|m| m.state()),
    };
    let mut bytes = postcard::to_allocvec(&snapshot).map_err(invalid_decode)?;
    if let Some(adapter) = adapter {
        bytes = postcard::to_extend(&adapter, bytes).map_err(invalid_decode)?;
    }
    Ok(bytes)
}

fn invalid_decode(reason: impl std::fmt::Display) -> MachineError {
    MachineError::InvalidSnapshot {
        reason: format!("snapshot codec: {reason}"),
    }
}

pub(crate) fn decode(runtime: &mut SnesRuntime, bytes: &[u8]) -> Result<(), MachineError> {
    let (version, _) = postcard::take_from_bytes::<u16>(bytes).map_err(invalid_decode)?;
    let (time, model_id, mut machine, ipl, adapter) = match version {
        1 => {
            let saved: SnesSnapshotV1 = postcard::from_bytes(bytes).map_err(invalid_decode)?;
            debug_assert_eq!(saved.version, 1);
            let Some(machine) = saved.machine else {
                return Err(invalid_decode(
                    "blank v1 saves omit the IPL and cannot be restored exactly",
                ));
            };
            let ipl = machine.apu.ipl.clone();
            (saved.time, saved.model_id, Some(machine), Some(ipl), None)
        }
        SNAPSHOT_VERSION | MULTIPLAYER5_VERSION => {
            let (saved, rest) =
                postcard::take_from_bytes::<SnesSnapshotV2>(bytes).map_err(invalid_decode)?;
            debug_assert_eq!(saved.version, version);
            let adapter = (version == MULTIPLAYER5_VERSION)
                .then(|| postcard::from_bytes::<MultiPlayer5>(rest))
                .transpose()
                .map_err(invalid_decode)?;
            (
                saved.time,
                saved.model_id,
                saved.machine,
                saved.ipl,
                adapter,
            )
        }
        _ => {
            return Err(MachineError::InvalidSnapshot {
                reason: format!(
                    "unsupported snapshot version {version}; expected 1 to {MULTIPLAYER5_VERSION}"
                ),
            });
        }
    };
    if model_id != runtime.model_id() {
        return Err(MachineError::InvalidSnapshot {
            reason: format!(
                "snapshot model {model_id} does not match runtime model {}",
                runtime.model_id()
            ),
        });
    }
    let ipl: Option<[u8; 64]> = ipl
        .map(|rom| {
            rom.try_into().map_err(|rom: Vec<u8>| {
                invalid_decode(format!("IPL must contain 64 bytes, found {}", rom.len()))
            })
        })
        .transpose()?;
    if let Some(machine) = &machine {
        machine
            .validate_board(runtime.model().machine_region())
            .map_err(invalid_decode)?;
        let expected = ipl
            .as_ref()
            .unwrap_or(&emu198x_common_nintendo_snes::ipl::CLEAN_ROOM);
        if machine.apu.ipl.as_slice() != expected {
            return Err(invalid_decode("envelope IPL does not match machine IPL"));
        }
    }
    let devices = match adapter {
        Some(_) => InputDevices::MultiPlayer5,
        None => InputDevices::Controllers,
    };
    if let Some(machine) = &mut machine {
        machine.multiplayer5 = adapter;
    }
    let machine = machine
        .map(|state| crate::SnesMachine::from_state(runtime.model(), state))
        .transpose()
        .map_err(invalid_decode)?;
    // Everything above is fallible; installation is atomic after validation.
    runtime.set_time(MachineTime::new(time));
    runtime.set_machine(machine);
    runtime.set_input_devices(devices);
    runtime.set_snapshot_ipl(ipl);
    Ok(())
}

#[cfg(test)]
#[path = "snapshot_tests.rs"]
mod tests;
