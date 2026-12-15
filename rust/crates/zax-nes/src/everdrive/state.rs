//! The cart in a savestate (lot EVERDRIVE): everything the CPU could see next, the SD card left
//! out (it is the host's folder, as a real card stays what it is when a console is reset). The
//! file the MCU holds open is kept by its path and position and found again on the card.

use super::sd::{Entry, SdPath};
use super::{ArmReason, Deferred, EverDrive, Job, OpenFile};
use crate::state::{InvalidState, StateReader, StateWriter};

/// The block's own version, first in it.
const VERSION: u8 = 1;

fn write_path(writer: &mut StateWriter, path: &SdPath) {
    writer.write_string(&path.display());
}

fn read_path(reader: &mut StateReader) -> Result<SdPath, InvalidState> {
    SdPath::parse(reader.read_string()?.as_bytes())
        .map_err(|_| InvalidState::corrupt("An EverDrive path in the state is not valid."))
}

fn write_entry(writer: &mut StateWriter, entry: &Entry) {
    writer.write_string(&entry.name);
    writer.write_bool(entry.is_dir);
    writer.write_u64(entry.size);
    writer.write_u16(entry.date);
    writer.write_u16(entry.time);
}

fn read_entry(reader: &mut StateReader) -> Result<Entry, InvalidState> {
    Ok(Entry {
        name: reader.read_string()?,
        is_dir: reader.read_bool()?,
        size: reader.read_u64()?,
        date: reader.read_u16()?,
        time: reader.read_u16()?,
    })
}

impl EverDrive {
    /// The cart's block.
    #[must_use]
    pub fn save_state(&self) -> Vec<u8> {
        let mut writer = StateWriter::reusing(Vec::new());
        writer.write_u8(VERSION);
        writer.write_u8(match self.armed {
            None => 0,
            Some(ArmReason::Always) => 1,
            Some(ArmReason::Handshake) => 2,
            Some(ArmReason::Poll) => 3,
        });
        writer.write_bool(self.probing);
        writer.write_raw(&self.recent);
        writer.write_usize(self.recent_len);
        writer.write_blob(&self.to_cpu.iter().copied().collect::<Vec<_>>());
        writer.write_u8(self.last_out);
        writer.write_blob(&self.inbox.iter().copied().collect::<Vec<_>>());
        writer.write_bool(self.mcu_pending);
        writer.write_bool(self.fpga_pending);
        writer.write_bool(self.strobe);
        writer.write_u8(self.status);
        writer.write_i64(self.clock_shift);
        writer.write_raw(&self.config);
        writer.write_u32(self.fpga_requests);
        match &self.file {
            None => writer.write_bool(false),
            Some(file) => {
                writer.write_bool(true);
                write_path(&mut writer, &file.path);
                writer.write_u64(file.position);
                writer.write_bool(file.read);
                writer.write_bool(file.write);
                writer.write_bool(file.virtual_data.is_some());
            }
        }
        writer.write_usize(self.dir.len());
        for entry in &self.dir {
            write_entry(&mut writer, entry);
        }
        match &self.job {
            None => writer.write_u8(0),
            Some(Job::FileOut { remaining }) => {
                writer.write_u8(1);
                writer.write_u64(*remaining);
            }
            Some(Job::MemOut { address, remaining }) => {
                writer.write_u8(2);
                writer.write_u32(*address);
                writer.write_u32(*remaining);
            }
            Some(Job::FlashOut { remaining }) => {
                writer.write_u8(3);
                writer.write_u32(*remaining);
            }
            Some(Job::FileIn {
                remaining,
                buffer,
                error,
            }) => {
                writer.write_u8(4);
                writer.write_u64(*remaining);
                writer.write_blob(buffer);
                writer.write_u8(error.map_or(0, |error| error as u8));
            }
            Some(Job::MemIn {
                address,
                remaining,
                data,
                dma,
            }) => {
                writer.write_u8(5);
                writer.write_u32(*address);
                writer.write_u32(*remaining);
                writer.write_blob(data);
                writer.write_bool(*dma);
            }
            Some(Job::LinkIn { remaining }) => {
                writer.write_u8(6);
                writer.write_u32(*remaining);
            }
        }
        let triple = |writer: &mut StateWriter, tag: u8, a: u32, b: u32, c: u32| {
            writer.write_u8(tag);
            writer.write_u32(a);
            writer.write_u32(b);
            writer.write_u32(c);
        };
        match &self.deferred {
            None => writer.write_u8(0),
            Some(Deferred::FileToMem { address, length }) => {
                triple(&mut writer, 1, *address, *length, 0)
            }
            Some(Deferred::MemToFile { address, length }) => {
                triple(&mut writer, 2, *address, *length, 0)
            }
            Some(Deferred::MemSet {
                address,
                length,
                value,
            }) => triple(&mut writer, 3, *address, *length, u32::from(*value)),
            Some(Deferred::MemTest {
                address,
                length,
                value,
            }) => triple(&mut writer, 4, *address, *length, u32::from(*value)),
            Some(Deferred::MemCrc {
                address,
                length,
                crc,
            }) => triple(&mut writer, 5, *address, *length, *crc),
            Some(Deferred::MemOut { address, length }) => {
                triple(&mut writer, 6, *address, *length, 0)
            }
            Some(Deferred::FileRead { length }) => triple(&mut writer, 8, 0, *length, 0),
            Some(Deferred::MemIn { address, data }) => {
                writer.write_u8(7);
                writer.write_u32(*address);
                writer.write_blob(data);
            }
        }
        writer.into_vec()
    }

    /// Restores the cart from its block.
    ///
    /// # Errors
    /// [`InvalidState`] for a truncated or unknown block; the cart is then left as it was.
    pub fn load_state(&mut self, block: &[u8]) -> Result<(), InvalidState> {
        let mut copy = self.clone();
        copy.read_block(block)?;
        *self = copy;
        Ok(())
    }

    #[allow(clippy::too_many_lines)]
    fn read_block(&mut self, block: &[u8]) -> Result<(), InvalidState> {
        let bad = || InvalidState::corrupt("The EverDrive block of the state is not valid.");
        let mut reader = StateReader::new(block, 0)?;
        if reader.read_u8()? != VERSION {
            return Err(bad());
        }
        self.armed = match reader.read_u8()? {
            0 => None,
            1 => Some(ArmReason::Always),
            2 => Some(ArmReason::Handshake),
            3 => Some(ArmReason::Poll),
            _ => return Err(bad()),
        };
        self.probing = reader.read_bool()?;
        reader.read_into(&mut self.recent)?;
        self.recent_len = reader.read_index(5)?;
        self.to_cpu = reader.read_blob()?.into();
        self.last_out = reader.read_u8()?;
        self.inbox = reader.read_blob()?.into();
        self.mcu_pending = reader.read_bool()?;
        self.fpga_pending = reader.read_bool()?;
        self.strobe = reader.read_bool()?;
        self.status = reader.read_u8()?;
        self.clock_shift = reader.read_i64()?;
        reader.read_into(&mut self.config)?;
        self.fpga_requests = reader.read_u32()?;
        self.file = if reader.read_bool()? {
            let path = read_path(&mut reader)?;
            let position = reader.read_u64()?;
            let read = reader.read_bool()?;
            let write = reader.read_bool()?;
            let synthesised = reader.read_bool()?;
            Some(OpenFile {
                path,
                position,
                read,
                write,
                virtual_data: synthesised.then(|| self.registry()),
            })
        } else {
            None
        };
        let entries = reader.read_index(1 << 16)?;
        self.dir = (0..entries)
            .map(|_| read_entry(&mut reader))
            .collect::<Result<_, _>>()?;
        self.job = match reader.read_u8()? {
            0 => None,
            1 => Some(Job::FileOut {
                remaining: reader.read_u64()?,
            }),
            2 => Some(Job::MemOut {
                address: reader.read_u32()?,
                remaining: reader.read_u32()?,
            }),
            3 => Some(Job::FlashOut {
                remaining: reader.read_u32()?,
            }),
            4 => {
                let remaining = reader.read_u64()?;
                let buffer = reader.read_blob()?;
                let error = match reader.read_u8()? {
                    0 => None,
                    code => Some(fr_of(code).ok_or_else(bad)?),
                };
                Some(Job::FileIn {
                    remaining,
                    buffer,
                    error,
                })
            }
            5 => Some(Job::MemIn {
                address: reader.read_u32()?,
                remaining: reader.read_u32()?,
                data: reader.read_blob()?,
                dma: reader.read_bool()?,
            }),
            6 => Some(Job::LinkIn {
                remaining: reader.read_u32()?,
            }),
            _ => return Err(bad()),
        };
        let tag = reader.read_u8()?;
        self.deferred = if tag == 7 {
            Some(Deferred::MemIn {
                address: reader.read_u32()?,
                data: reader.read_blob()?,
            })
        } else if tag == 0 {
            None
        } else {
            let address = reader.read_u32()?;
            let length = reader.read_u32()?;
            let third = reader.read_u32()?;
            let value = u8::try_from(third).unwrap_or(0);
            Some(match tag {
                1 => Deferred::FileToMem { address, length },
                2 => Deferred::MemToFile { address, length },
                3 => Deferred::MemSet {
                    address,
                    length,
                    value,
                },
                4 => Deferred::MemTest {
                    address,
                    length,
                    value,
                },
                5 => Deferred::MemCrc {
                    address,
                    length,
                    crc: third,
                },
                6 => Deferred::MemOut { address, length },
                8 => Deferred::FileRead { length },
                _ => return Err(bad()),
            })
        };
        Ok(())
    }

    /// Back to a cart that has not heard from the game (a state without the cart's block).
    pub fn forget_session(&mut self) {
        self.armed = (self.mode == super::EverDriveMode::Always).then_some(ArmReason::Always);
        self.probing = false;
        self.recent_len = 0;
        self.to_cpu.clear();
        self.inbox.clear();
        self.mcu_pending = false;
        self.fpga_pending = false;
        self.status = 0;
        self.job = None;
        self.deferred = None;
        self.file = None;
        self.dir.clear();
    }
}

fn fr_of(code: u8) -> Option<super::sd::Fr> {
    use super::sd::Fr;
    [
        Fr::DiskErr,
        Fr::NotReady,
        Fr::NoFile,
        Fr::NoPath,
        Fr::InvalidName,
        Fr::Denied,
        Fr::Exist,
        Fr::InvalidObject,
    ]
    .into_iter()
    .find(|fr| *fr as u8 == code)
}
