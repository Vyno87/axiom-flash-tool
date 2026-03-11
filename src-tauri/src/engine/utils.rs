use std::fs::File;
use std::path::Path;
use memmap2::Mmap;
use crate::engine::comm::Result;
use crate::engine::comm::CommunicationError;

/// A wrapper around memmap2::Mmap to provide safe, read-only access to files
pub struct MappedFile {
    mmap: Mmap,
    #[allow(dead_code)]
    file: File,
}

impl MappedFile {
    /// Create a new MappedFile from a path. 
    /// 
    /// # Safety
    /// This method uses `unsafe` to map the file into memory. It is the caller's 
    /// responsibility to ensure the file is not modified while the mapping is active.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path_ref = path.as_ref();
        if path_ref.is_dir() {
            return Err(CommunicationError::FileSystem(format!("Cannot map a directory: {}", path_ref.display())));
        }

        let file = File::open(path_ref).map_err(|e| CommunicationError::FileSystem(format!("Failed to open file: {}", e)))?;
        let mmap = unsafe { Mmap::map(&file).map_err(|e| CommunicationError::FileSystem(format!("Failed to map file: {}", e)))? };
        
        Ok(Self {
            mmap,
            file,
        })
    }

    /// Get the data as a slice
    #[allow(dead_code)]
    pub fn data(&self) -> &[u8] {
        &self.mmap
    }

    /// Get the length of the file
    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.mmap.len()
    }

    /// Read a chunk of data from an offset
    pub fn read_at(&self, offset: usize, length: usize) -> Result<&[u8]> {
        if offset + length > self.mmap.len() {
            return Err(CommunicationError::Custom("Read out of bounds in MappedFile".to_string()));
        }
        Ok(&self.mmap[offset..offset + length])
    }
}
