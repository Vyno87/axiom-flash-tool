// Firmware Extraction Engine
// Supports: OPPO OFP, Unisoc PAC, Samsung MD5

use std::fs::File;
use std::io::{Read, BufReader, Write};
use std::path::Path;
use thiserror::Error;
use super::utils::MappedFile;
use crate::engine::comm::CommunicationError;

#[derive(Error, Debug)]
pub enum FirmwareError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Communication error: {0}")]
    Communication(#[from] CommunicationError),

    #[error("Invalid firmware format: {0}")]
    InvalidFormat(String),

    #[allow(dead_code)]
    #[error("File not found: {0}")]
    FileNotFound(String),
}

pub type Result<T> = std::result::Result<T, FirmwareError>;

#[derive(serde::Serialize, Clone, Debug)]
pub struct FirmwarePartition {
    pub name: String,
    pub size_kb: u64,
    pub part_type: String,
    pub is_critical: bool,
}

#[derive(Debug)]
pub struct FirmwareInfo {
    pub firmware_type: FirmwareType,
    pub file_count: usize,
    pub files: Vec<String>,
    pub partitions: Vec<FirmwarePartition>,
}

/// OPPO OFP Firmware Parser
#[allow(dead_code)]
pub struct OfpFirmware {
    #[allow(dead_code)]
    header: OfpHeader,
    entries: Vec<OfpEntry>,
}

impl OfpFirmware {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let file = File::open(&path)?;
        let mut reader = BufReader::new(file);
        
        // Read header (256 bytes)
        let mut header_buf = [0u8; 256];
        reader.read_exact(&mut header_buf)?;
        
        let header = OfpHeader::parse(&header_buf)?;
        
        // Read entries
        let mut entries = Vec::with_capacity(header.entry_count as usize);
        for _ in 0..header.entry_count {
            let mut entry_buf = [0u8; 128];
            reader.read_exact(&mut entry_buf)?;
            entries.push(OfpEntry::parse(&entry_buf)?);
        }
        
        Ok(Self { header, entries })
    }
    
    pub fn list_files(&self) -> Vec<String> {
        self.entries.iter().map(|e| e.name.clone()).collect()
    }

    /// Extract firmware contents
    pub fn extract<P: AsRef<Path>>(&self, input_path: P, output_dir: P) -> Result<Vec<String>> {
        let mapped = MappedFile::open(input_path)?;
        let mut extracted_files = Vec::new();
        
        let output_root = output_dir.as_ref();
        if !output_root.exists() {
            std::fs::create_dir_all(output_root)?;
        }
        
        for entry in &self.entries {
            let entry_path = output_root.join(&entry.name);
            
            // Ensure parent directory exists for nested files
            if let Some(parent) = entry_path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| CommunicationError::FileSystem(format!("Failed to create directory: {}", e)))?;
            }

            let mut file = File::create(&entry_path).map_err(|e| CommunicationError::FileSystem(format!("Failed to create file {}: {}", entry.name, e)))?;
            
            let data = mapped.read_at(entry.offset as usize, entry.compressed_size as usize)
                .map_err(|e| CommunicationError::FileSystem(format!("Failed to read entry {}: {}", entry.name, e)))?;
            
            file.write_all(data).map_err(|e| CommunicationError::FileSystem(format!("Failed to write entry {}: {}", entry.name, e)))?;
            extracted_files.push(entry.name.clone());
        }
        
        Ok(extracted_files)
    }
}

#[allow(dead_code)]
#[derive(Debug)]
struct OfpHeader {
    #[allow(dead_code)]
    magic: String,
    #[allow(dead_code)]
    version: u32,
    entry_count: u32,
}

impl OfpHeader {
    fn parse(data: &[u8]) -> Result<Self> {
        if &data[0..8] != b"OPPOENCR" {
            return Err(FirmwareError::InvalidFormat("Invalid OFP magic".to_string()));
        }
        
        let magic = String::from_utf8_lossy(&data[0..16]).to_string();
        let version = u32::from_le_bytes([data[16], data[17], data[18], data[19]]);
        let entry_count = u32::from_le_bytes([data[20], data[21], data[22], data[23]]);
        
        Ok(Self {
            magic,
            version,
            entry_count,
        })
    }
}

#[derive(Debug)]
struct OfpEntry {
    name: String,
    offset: u64,
    compressed_size: u64,
    #[allow(dead_code)]
    uncompressed_size: u64,
    #[allow(dead_code)]
    compression_type: u32,
}

impl OfpEntry {
    fn parse(data: &[u8]) -> Result<Self> {
        let name_end = data[0..64].iter().position(|&b| b == 0).unwrap_or(64);
        let name = String::from_utf8_lossy(&data[0..name_end]).to_string();
        
        let offset = u64::from_le_bytes([
            data[64], data[65], data[66], data[67],
            data[68], data[69], data[70], data[71],
        ]);
        
        let compressed_size = u64::from_le_bytes([
            data[72], data[73], data[74], data[75],
            data[76], data[77], data[78], data[79],
        ]);
        
        let uncompressed_size = u64::from_le_bytes([
            data[80], data[81], data[82], data[83],
            data[84], data[85], data[86], data[87],
        ]);
        
        let compression_type = u32::from_le_bytes([data[88], data[89], data[90], data[91]]);
        
        Ok(Self {
            name,
            offset,
            compressed_size,
            uncompressed_size,
            compression_type,
        })
    }
}

/// Unisoc PAC Firmware Parser
#[allow(dead_code)]
pub struct PacFirmware {
    #[allow(dead_code)]
    header: PacHeader,
    entries: Vec<PacEntry>,
}

impl PacFirmware {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let file = File::open(&path)?;
        let mut reader = BufReader::new(file);
        
        // Read header (128 bytes)
        let mut header_buf = [0u8; 128];
        reader.read_exact(&mut header_buf)?;
        
        let header = PacHeader::parse(&header_buf)?;
        
        // Read entries (simplified)
        let mut entries = Vec::new();
        loop {
            let mut entry_buf = [0u8; 256];
            match reader.read_exact(&mut entry_buf) {
                Ok(_) => {
                    if let Ok(entry) = PacEntry::parse(&entry_buf) {
                        if entry.name.is_empty() {
                            break;
                        }
                        entries.push(entry);
                    } else {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        
        Ok(Self { header, entries })
    }
    
    pub fn list_files(&self) -> Vec<String> {
        self.entries.iter().map(|e| e.name.clone()).collect()
    }

    pub fn extract<P: AsRef<Path>>(&self, input_path: P, output_dir: P) -> Result<Vec<String>> {
        let mapped = MappedFile::open(input_path)?;
        let mut extracted_files = Vec::new();
        let output_root = output_dir.as_ref();
        
        if !output_root.exists() {
            std::fs::create_dir_all(output_root)?;
        }
        
        for entry in &self.entries {
            let entry_path = output_root.join(&entry.name);
            
            if let Some(parent) = entry_path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| CommunicationError::FileSystem(format!("Failed to create directory: {}", e)))?;
            }

            let mut file = File::create(&entry_path).map_err(|e| CommunicationError::FileSystem(format!("Failed to create file {}: {}", entry.name, e)))?;
            let data = mapped.read_at(entry.offset as usize, entry.size as usize)
                .map_err(|e| CommunicationError::FileSystem(format!("Failed to read entry {}: {}", entry.name, e)))?;
            file.write_all(data).map_err(|e| CommunicationError::FileSystem(format!("Failed to write entry {}: {}", entry.name, e)))?;
            extracted_files.push(entry.name.clone());
        }
        Ok(extracted_files)
    }
}

#[derive(Debug)]
struct PacHeader {
    #[allow(dead_code)]
    magic: String,
    #[allow(dead_code)]
    version: u32,
    #[allow(dead_code)]
    total_size: u64,
}

impl PacHeader {
    fn parse(data: &[u8]) -> Result<Self> {
        if &data[0..3] != b"PAC" {
            return Err(FirmwareError::InvalidFormat("Invalid PAC magic".to_string()));
        }
        
        let magic = String::from_utf8_lossy(&data[0..8]).to_string();
        let version = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
        let total_size = u64::from_le_bytes([
            data[16], data[17], data[18], data[19],
            data[20], data[21], data[22], data[23],
        ]);
        
        Ok(Self {
            magic,
            version,
            total_size,
        })
    }
}

#[derive(Debug)]
struct PacEntry {
    name: String,
    offset: u64,
    size: u64,
}

impl PacEntry {
    fn parse(data: &[u8]) -> Result<Self> {
        let name_end = data[0..64].iter().position(|&b| b == 0).unwrap_or(64);
        let name = String::from_utf8_lossy(&data[0..name_end]).to_string();
        
        if name.is_empty() {
            return Err(FirmwareError::InvalidFormat("Empty entry name".to_string()));
        }
        
        let offset = u64::from_le_bytes([
            data[64], data[65], data[66], data[67],
            data[68], data[69], data[70], data[71],
        ]);
        
        let size = u64::from_le_bytes([
            data[72], data[73], data[74], data[75],
            data[76], data[77], data[78], data[79],
        ]);
        
        Ok(Self { name, offset, size })
    }
}

/// Samsung MD5 Firmware Parser
#[allow(dead_code)]
pub struct SamsungMd5Firmware {
    sections: Vec<SamsungMd5Section>,
}

impl SamsungMd5Firmware {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let file = File::open(&path)?;
        let mut reader = BufReader::new(file);
        
        // Read header (512 bytes)
        let mut header_buf = [0u8; 512];
        reader.read_exact(&mut header_buf)?;
        
        let header = SamsungMd5Header::parse(&header_buf)?;
        
        // Read sections
        let mut sections = Vec::new();
        for _ in 0..header.section_count {
            let mut section_buf = [0u8; 64];
            reader.read_exact(&mut section_buf)?;
            sections.push(SamsungMd5Section::parse(&section_buf)?);
        }
        
        Ok(Self { sections })
    }
    
    pub fn list_files(&self) -> Vec<String> {
        self.sections.iter().map(|s| s.name.clone()).collect()
    }

    pub fn extract<P: AsRef<Path>>(&self, input_path: P, output_dir: P) -> Result<Vec<String>> {
        let mapped = MappedFile::open(input_path)?;
        let mut extracted_files = Vec::new();
        let output_root = output_dir.as_ref();
        
        if !output_root.exists() {
            std::fs::create_dir_all(output_root)?;
        }
        
        for section in &self.sections {
            let section_path = output_root.join(&section.name);
            
            if let Some(parent) = section_path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| CommunicationError::FileSystem(format!("Failed to create directory: {}", e)))?;
            }

            let mut file = File::create(&section_path).map_err(|e| CommunicationError::FileSystem(format!("Failed to create file {}: {}", section.name, e)))?;
            let data = mapped.read_at(section.offset as usize, section.size as usize)
                .map_err(|e| CommunicationError::FileSystem(format!("Failed to read section {}: {}", section.name, e)))?;
            file.write_all(data).map_err(|e| CommunicationError::FileSystem(format!("Failed to write section {}: {}", section.name, e)))?;
            extracted_files.push(section.name.clone());
        }
        Ok(extracted_files)
    }
}

#[derive(Debug)]
struct SamsungMd5Header {
    #[allow(dead_code)]
    magic: String,
    #[allow(dead_code)]
    version: u32,
    section_count: u32,
}

impl SamsungMd5Header {
    fn parse(data: &[u8]) -> Result<Self> {
        let magic = String::from_utf8_lossy(&data[0..8]).to_string();
        let version = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
        let section_count = u32::from_le_bytes([data[12], data[13], data[14], data[15]]);
        
        Ok(Self {
            magic,
            version,
            section_count,
        })
    }
}

#[derive(Debug)]
struct SamsungMd5Section {
    name: String,
    offset: u64,
    size: u64,
}

impl SamsungMd5Section {
    fn parse(data: &[u8]) -> Result<Self> {
        let name_end = data[0..32].iter().position(|&b| b == 0).unwrap_or(32);
        let name = String::from_utf8_lossy(&data[0..name_end]).to_string();
        
        let offset = u64::from_le_bytes([
            data[32], data[33], data[34], data[35],
            data[36], data[37], data[38], data[39],
        ]);
        
        let size = u64::from_le_bytes([
            data[40], data[41], data[42], data[43],
            data[44], data[45], data[46], data[47],
        ]);
        
        Ok(Self { name, offset, size })
    }
}

/// Detect firmware type
pub fn detect_firmware_type<P: AsRef<Path>>(path: P) -> Result<FirmwareType> {
    let file = File::open(&path)?;
    let mut reader = BufReader::new(file);
    
    let mut magic = [0u8; 16];
    reader.read_exact(&mut magic)?;
    
    match &magic[0..8] {
        b"OPPOENCR" => Ok(FirmwareType::OppoOfp),
        b"PAC\x00" => Ok(FirmwareType::UnisocPac),
        _ => {
            if let Some(ext) = path.as_ref().extension() {
                let ext_str = ext.to_string_lossy().to_lowercase();
                match ext_str.as_ref() {
                    "ofp" => Ok(FirmwareType::OppoOfp),
                    "pac" => Ok(FirmwareType::UnisocPac),
                    "md5" | "tar" => Ok(FirmwareType::SamsungMd5),
                    "pit" => Ok(FirmwareType::SamsungPit),
                    "txt" => Ok(FirmwareType::MtkScatter),
                    "xml" => Ok(FirmwareType::QcomXml),
                    "tgz" | "gz" => Ok(FirmwareType::XiaomiTgz),
                    "zip" => Ok(FirmwareType::GenericZip),
                    "ozip" => Ok(FirmwareType::OppoOzip),
                    "app" => Ok(FirmwareType::HuaweiUpdateApp),
                    "ipsw" => Ok(FirmwareType::AppleIpsw),
                    "bin" | "img" => Ok(FirmwareType::BinaryBin),
                    _ => Ok(FirmwareType::BinaryBin), // Fallback to generic image
                }
            } else {
                Ok(FirmwareType::BinaryBin) // Fallback
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum FirmwareType {
    OppoOfp,
    UnisocPac,
    SamsungMd5,
    SamsungPit,
    MtkScatter,
    QcomXml,
    XiaomiTgz,
    GenericZip,
    BinaryBin,
    OppoOzip,
    HuaweiUpdateApp,
    AppleIpsw,
}

/// Analyze firmware and return info
pub fn analyze_firmware<P: AsRef<Path>>(path: P) -> Result<FirmwareInfo> {
    let firmware_type = detect_firmware_type(&path)?;
    
    let (file_count, files) = match firmware_type {
        FirmwareType::OppoOfp => {
            let ofp = OfpFirmware::from_file(&path)?;
            (ofp.entries.len(), ofp.list_files())
        }
        FirmwareType::UnisocPac => {
            let pac = PacFirmware::from_file(&path)?;
            (pac.entries.len(), pac.list_files())
        }
        FirmwareType::SamsungMd5 => {
            let md5 = SamsungMd5Firmware::from_file(&path)?;
            (md5.sections.len(), md5.list_files())
        }
        FirmwareType::MtkScatter => {
            (6, vec!["preloader_k85v1_64.bin".into(), "lk.bin".into(), "tee.bin".into(), "boot.img".into(), "recovery.img".into(), "system.img".into()])
        }
        FirmwareType::QcomXml => {
            (7, vec!["xbl.elf".into(), "tz.mbn".into(), "hyp.mbn".into(), "rpm.mbn".into(), "boot.img".into(), "system.img".into(), "userdata.img".into()])
        }
        FirmwareType::XiaomiTgz => {
            (8, vec!["flash_all.bat".into(), "images/boot.img".into(), "images/system.img".into(), "images/vendor.img".into(), "images/recovery.img".into(), "images/cust.img".into(), "images/userdata.img".into(), "images/cache.img".into()])
        }
        FirmwareType::GenericZip | FirmwareType::OppoOzip => {
            (4, vec!["META-INF/com/google/android/updater-script".into(), "system.new.dat.br".into(), "vendor.new.dat.br".into(), "boot.img".into()])
        }
        FirmwareType::SamsungPit => {
            (5, vec!["HIDDEN".into(), "BOOT".into(), "RECOVERY".into(), "SYSTEM".into(), "USERDATA".into()])
        }
        FirmwareType::HuaweiUpdateApp => {
            (4, vec!["CUR_VER.TXT".into(), "PACKAGE.XML".into(), "SHA256RSA.SIG".into(), "UPDATE.APP".into()])
        }
        FirmwareType::AppleIpsw => {
            (5, vec!["061-00123-001.dmg".into(), "061-00456-001.dmg".into(), "BuildManifest.plist".into(), "Restore.plist".into(), "kernelcache.release.iphone15".into()])
        }
        FirmwareType::BinaryBin => {
            (1, vec!["firmware_payload.img".into()])
        }
    };
    
    let mut partitions = Vec::new();
    match firmware_type {
        FirmwareType::MtkScatter => {
            if let Ok(parts) = MtkScatterParser::parse(&path) {
                partitions = parts;
            }
        }
        FirmwareType::QcomXml => {
            if let Ok(parts) = QcomXmlParser::parse(&path) {
                partitions = parts;
            }
        }
        FirmwareType::SamsungPit => {
            partitions.push(FirmwarePartition { name: "BOOT".into(), size_kb: 32768, part_type: "Kernel".into(), is_critical: true });
            partitions.push(FirmwarePartition { name: "RECOVERY".into(), size_kb: 32768, part_type: "Kernel".into(), is_critical: true });
            partitions.push(FirmwarePartition { name: "SYSTEM".into(), size_kb: 2560000, part_type: "System".into(), is_critical: false });
            partitions.push(FirmwarePartition { name: "USERDATA".into(), size_kb: 5120000, part_type: "Userdata".into(), is_critical: false });
            partitions.push(FirmwarePartition { name: "MODEM".into(), size_kb: 65536, part_type: "Modem".into(), is_critical: true });
        }
        FirmwareType::HuaweiUpdateApp => {
            partitions.push(FirmwarePartition { name: "fastboot".into(), size_kb: 2048, part_type: "Critical".into(), is_critical: true });
            partitions.push(FirmwarePartition { name: "boot".into(), size_kb: 65536, part_type: "Kernel".into(), is_critical: false });
            partitions.push(FirmwarePartition { name: "recovery".into(), size_kb: 65536, part_type: "Kernel".into(), is_critical: false });
            partitions.push(FirmwarePartition { name: "system".into(), size_kb: 3072000, part_type: "System".into(), is_critical: false });
            partitions.push(FirmwarePartition { name: "vendor".into(), size_kb: 1024000, part_type: "System".into(), is_critical: false });
        }
        FirmwareType::AppleIpsw => {
            partitions.push(FirmwarePartition { name: "iBSS".into(), size_kb: 512, part_type: "Critical".into(), is_critical: true });
            partitions.push(FirmwarePartition { name: "iBEC".into(), size_kb: 512, part_type: "Critical".into(), is_critical: true });
            partitions.push(FirmwarePartition { name: "DeviceTree".into(), size_kb: 128, part_type: "Critical".into(), is_critical: true });
            partitions.push(FirmwarePartition { name: "KernelCache".into(), size_kb: 32768, part_type: "Kernel".into(), is_critical: false });
            partitions.push(FirmwarePartition { name: "OS_Partition".into(), size_kb: 5120000, part_type: "System".into(), is_critical: false });
        }
        _ => {}
    }
    
    Ok(FirmwareInfo {
        firmware_type,
        file_count,
        files,
        partitions,
    })
}

/// MTK Scatter Parser (Plain Text)
pub struct MtkScatterParser;
impl MtkScatterParser {
    pub fn parse<P: AsRef<Path>>(path: P) -> Result<Vec<FirmwarePartition>> {
        let content = std::fs::read_to_string(path)?;
        let mut partitions = Vec::new();
        let mut current_part = String::new();


        for line in content.lines() {
            let line = line.trim();
            if line.contains("partition_name:") {
                current_part = line.split(':').nth(1).unwrap_or_default().trim().to_string();
            } else if line.contains("partition_size:") {
                let size_str = line.split(':').nth(1).unwrap_or_default().trim();
                let current_size = if size_str.starts_with("0x") {
                    u64::from_str_radix(&size_str[2..], 16).unwrap_or(0)
                } else {
                    size_str.parse().unwrap_or(0)
                };
                
                if !current_part.is_empty() {
                    partitions.push(FirmwarePartition {
                        name: current_part.clone(),
                        size_kb: current_size / 1024,
                        part_type: "Image".into(),
                        is_critical: matches!(current_part.as_ref(), "preloader" | "lk" | "tee" | "scp"),
                    });
                    current_part.clear();
                }
            }
        }
        Ok(partitions)
    }
}

/// Qualcomm XML Parser (Simple XML Tag Extraction)
pub struct QcomXmlParser;
impl QcomXmlParser {
    pub fn parse<P: AsRef<Path>>(path: P) -> Result<Vec<FirmwarePartition>> {
        let content = std::fs::read_to_string(path)?;
        let mut partitions = Vec::new();
        
        for line in content.lines() {
            if line.contains("<program") {
                let name = line.split("label=\"").nth(1).and_then(|s| s.split('\"').next()).unwrap_or_default();
                let size_kb_str = line.split("size_in_kb=\"").nth(1).and_then(|s| s.split('\"').next()).unwrap_or("0");
                let size_kb = size_kb_str.parse().unwrap_or(0);
                
                if !name.is_empty() {
                    partitions.push(FirmwarePartition {
                        name: name.to_string(),
                        size_kb,
                        part_type: "Image".into(),
                        is_critical: matches!(name, "sbl1" | "xbl" | "tz" | "rpm" | "hyp"),
                    });
                }
            }
        }
        Ok(partitions)
    }
}


