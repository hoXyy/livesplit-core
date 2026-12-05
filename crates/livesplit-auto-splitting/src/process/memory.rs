//! Reading the memory of processes that auto splitters attach to.
//!
//! By default the runtime reads memory directly from its own process. A
//! frontend can provide its own [`MemoryReader`] through
//! [`Config::memory_reader`](crate::Config::memory_reader), for example to do
//! the reads in a separate, privileged helper process, so that the frontend
//! itself does not need elevated privileges.

use std::io;

use read_process_memory::{CopyAddress, ProcessHandle};

/// Opens processes for reading their memory. It is called whenever an auto
/// splitter attaches to a process.
pub trait MemoryReader: Send + Sync + 'static {
    /// Opens the process with the given process id for reading its memory.
    fn open(&self, pid: u32) -> io::Result<Box<dyn ProcessMemory>>;
}

/// The memory of a single process that was opened by a [`MemoryReader`].
pub trait ProcessMemory: Send + Sync {
    /// Fills the whole buffer with the memory starting at the given address.
    /// Returns an error if any part of it could not be read.
    fn read(&self, address: u64, buf: &mut [u8]) -> io::Result<()>;
}

/// The [`MemoryReader`] that is used by default. It reads the memory directly
/// from the current process using the operating system's APIs.
#[derive(Debug, Default, Copy, Clone)]
pub struct NativeMemoryReader;

impl MemoryReader for NativeMemoryReader {
    fn open(&self, pid: u32) -> io::Result<Box<dyn ProcessMemory>> {
        let handle: ProcessHandle = (pid as read_process_memory::Pid).try_into()?;
        Ok(Box::new(NativeProcessMemory(handle)))
    }
}

struct NativeProcessMemory(ProcessHandle);

impl ProcessMemory for NativeProcessMemory {
    fn read(&self, address: u64, buf: &mut [u8]) -> io::Result<()> {
        let address = usize::try_from(address)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "address out of range"))?;
        self.0.copy_address(address, buf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_reader_reads_own_memory() {
        let value: u64 = 0x0123_4567_89AB_CDEF;
        let memory = NativeMemoryReader.open(std::process::id()).unwrap();
        let mut buf = [0; 8];
        memory.read(&value as *const u64 as u64, &mut buf).unwrap();
        assert_eq!(u64::from_ne_bytes(buf), value);
    }
}
