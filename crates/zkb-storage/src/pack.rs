//! Pack file for compact attachment storage
//!
//! A single append-only binary file containing all attachment data.
//! Format: [Header:8] [Entry]* where each entry is [hash:32][size:8][data:N]

use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crate::error::{StorageError, StorageResult};

/// Pack file magic bytes + version
const MAGIC: &[u8; 7] = b"ZKBPACK";
const VERSION: u8 = 1;
const HEADER_SIZE: u64 = 8; // magic(7) + version(1)
#[allow(dead_code)] // documents the on-disk entry layout
const ENTRY_HEADER_SIZE: u64 = 40; // hash(32) + size(8)

/// Compact attachment storage
pub struct PackFile {
    path: PathBuf,
}

/// Result of compaction
#[derive(Debug)]
pub struct CompactResult {
    pub entries_before: u64,
    pub entries_after: u64,
    pub bytes_before: u64,
    pub bytes_after: u64,
    /// Mapping of content hash to new pack offset after compaction.
    pub new_offsets: HashMap<String, u64>,
}

impl PackFile {
    /// Open or create a pack file
    pub fn open(path: impl AsRef<Path>) -> StorageResult<Self> {
        let path = path.as_ref().to_path_buf();

        if !path.exists() {
            // Create with header
            let mut file = File::create(&path)?;
            file.write_all(MAGIC)?;
            file.write_all(&[VERSION])?;
            file.flush()?;
        } else {
            // Validate header
            let mut file = File::open(&path)?;
            let mut header = [0u8; 8];
            file.read_exact(&mut header)?;
            if &header[..7] != MAGIC {
                return Err(StorageError::InvalidPath(
                    "Invalid pack file: bad magic bytes".to_string(),
                ));
            }
            if header[7] != VERSION {
                return Err(StorageError::InvalidPath(format!(
                    "Unsupported pack version: {}",
                    header[7]
                )));
            }
        }

        Ok(Self { path })
    }

    /// Get the pack file path
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Append data to the pack file. Returns (offset, blake3_hash_hex).
    pub fn append(&self, data: &[u8]) -> StorageResult<(u64, String)> {
        let hash = blake3::hash(data);
        let hash_bytes = hash.as_bytes();
        let hash_hex = hash.to_hex().to_string();
        let size = data.len() as u64;

        let mut file = OpenOptions::new().append(true).open(&self.path)?;
        let offset = file.seek(SeekFrom::End(0))?;

        // Write entry header: hash(32) + size(8)
        file.write_all(hash_bytes)?;
        file.write_all(&size.to_be_bytes())?;

        // Write data
        file.write_all(data)?;
        file.flush()?;

        Ok((offset, hash_hex))
    }

    /// Read data at a given offset
    pub fn read_at(&self, offset: u64, size: u64) -> StorageResult<Vec<u8>> {
        let mut file = File::open(&self.path)?;
        file.seek(SeekFrom::Start(offset))?;

        // Read entry header
        let mut hash_bytes = [0u8; 32];
        file.read_exact(&mut hash_bytes)?;
        let mut size_bytes = [0u8; 8];
        file.read_exact(&mut size_bytes)?;
        let stored_size = u64::from_be_bytes(size_bytes);

        // Sanity check
        if stored_size != size {
            return Err(StorageError::ContentNotFound(format!(
                "Size mismatch at offset {}: expected {}, got {}",
                offset, size, stored_size
            )));
        }

        // Read data
        let mut data = vec![0u8; stored_size as usize];
        file.read_exact(&mut data)?;

        Ok(data)
    }

    /// Get the total file size
    pub fn file_size(&self) -> StorageResult<u64> {
        Ok(fs::metadata(&self.path)?.len())
    }

    /// Compact the pack file, keeping only entries whose hashes are in `valid_hashes`.
    /// Returns before/after statistics.
    pub fn compact(&self, valid_hashes: &HashSet<String>) -> StorageResult<CompactResult> {
        let file_size = self.file_size()?;
        let mut reader = BufReader::new(File::open(&self.path)?);

        // Skip header
        reader.seek(SeekFrom::Start(HEADER_SIZE))?;

        // Read all entries
        let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
        let mut entries_before = 0u64;

        while reader.stream_position()? < file_size {
            let mut hash_bytes = [0u8; 32];
            if reader.read_exact(&mut hash_bytes).is_err() {
                break;
            }

            let mut size_bytes = [0u8; 8];
            reader.read_exact(&mut size_bytes)?;
            let size = u64::from_be_bytes(size_bytes);

            let mut data = vec![0u8; size as usize];
            reader.read_exact(&mut data)?;

            entries_before += 1;
            let hash_hex = blake3::Hash::from_bytes(hash_bytes).to_hex().to_string();

            if valid_hashes.contains(&hash_hex) {
                entries.push((hash_hex, data));
            }
        }

        let bytes_before = file_size;

        // Write compacted file, tracking new offsets
        let temp_path = self.path.with_extension("pack.tmp");
        let mut new_offsets = HashMap::new();
        {
            let mut writer = BufWriter::new(File::create(&temp_path)?);
            writer.write_all(MAGIC)?;
            writer.write_all(&[VERSION])?;

            for (hash_hex, data) in &entries {
                let offset = writer.stream_position()?;
                let hash = blake3::Hash::from_hex(hash_hex)
                    .map_err(|e| StorageError::ContentNotFound(e.to_string()))?;
                writer.write_all(hash.as_bytes())?;
                writer.write_all(&(data.len() as u64).to_be_bytes())?;
                writer.write_all(data)?;
                new_offsets.insert(hash_hex.clone(), offset);
            }
            writer.flush()?;
        }

        // Atomic replace
        fs::rename(&temp_path, &self.path)?;

        let bytes_after = self.file_size()?;

        Ok(CompactResult {
            entries_before,
            entries_after: entries.len() as u64,
            bytes_before,
            bytes_after,
            new_offsets,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_create_and_read() {
        let dir = TempDir::new().unwrap();
        let pack_path = dir.path().join("test.pack");
        let pack = PackFile::open(&pack_path).unwrap();

        // Append data
        let data = b"Hello, World!";
        let (offset, hash) = pack.append(data).unwrap();
        assert_eq!(offset, HEADER_SIZE);
        assert!(!hash.is_empty());

        // Read back
        let read = pack.read_at(offset, data.len() as u64).unwrap();
        assert_eq!(read, data);
    }

    #[test]
    fn test_multiple_entries() {
        let dir = TempDir::new().unwrap();
        let pack = PackFile::open(dir.path().join("test.pack")).unwrap();

        let (off1, hash1) = pack.append(b"First entry").unwrap();
        let (off2, hash2) = pack.append(b"Second entry").unwrap();
        let (off3, hash3) = pack.append(b"Third entry").unwrap();

        assert!(off2 > off1);
        assert!(off3 > off2);
        assert_ne!(hash1, hash2);
        assert_ne!(hash2, hash3);

        assert_eq!(pack.read_at(off1, 11).unwrap(), b"First entry");
        assert_eq!(pack.read_at(off2, 12).unwrap(), b"Second entry");
        assert_eq!(pack.read_at(off3, 11).unwrap(), b"Third entry");
    }

    #[test]
    fn test_compact() {
        let dir = TempDir::new().unwrap();
        let pack = PackFile::open(dir.path().join("test.pack")).unwrap();

        let (_, hash1) = pack.append(b"Keep this").unwrap();
        let (_, _hash2) = pack.append(b"Remove this").unwrap();
        let (_, hash3) = pack.append(b"Keep this too").unwrap();

        let valid: HashSet<String> = [hash1, hash3].into_iter().collect();
        let result = pack.compact(&valid).unwrap();

        assert_eq!(result.entries_before, 3);
        assert_eq!(result.entries_after, 2);
        assert!(result.bytes_after < result.bytes_before);
    }

    #[test]
    fn test_reopen() {
        let dir = TempDir::new().unwrap();
        let pack_path = dir.path().join("test.pack");

        let (offset, _) = {
            let pack = PackFile::open(&pack_path).unwrap();
            pack.append(b"Persistent data").unwrap()
        };

        // Reopen and read
        let pack = PackFile::open(&pack_path).unwrap();
        let data = pack.read_at(offset, 15).unwrap();
        assert_eq!(data, b"Persistent data");
    }
}
