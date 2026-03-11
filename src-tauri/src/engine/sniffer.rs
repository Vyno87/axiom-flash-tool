use serde::Serialize;
use std::time::SystemTime;

#[allow(dead_code)]
#[derive(Serialize, Clone, Debug)]
pub struct SniffedPacket {
    pub timestamp: u64,
    pub direction: String, // "TX" or "RX"
    pub protocol: String,  // "BROM", "FIREHOSE", "ODIN"
    pub raw_hex: String,
    pub description: String,
}

pub struct ProtocolSniffer {
    pub enabled: bool,
}

#[allow(dead_code)]
impl ProtocolSniffer {
    pub fn new() -> Self {
        Self { enabled: false }
    }

    pub fn decode_packet(&self, data: &[u8], direction: &str, protocol: &str) -> SniffedPacket {
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let raw_hex = data.iter()
            .map(|b| format!("{:02X}", b))
            .collect::<Vec<String>>()
            .join(" ");

        let description = match protocol {
            "BROM" => self.decode_brom(data),
            "FIREHOSE" => self.decode_firehose(data),
            "ODIN" => self.decode_odin(data),
            _ => "Generic Data".to_string(),
        };

        SniffedPacket {
            timestamp,
            direction: direction.to_string(),
            protocol: protocol.to_string(),
            raw_hex,
            description,
        }
    }

    fn decode_brom(&self, data: &[u8]) -> String {
        if data.is_empty() { return "Empty Packet".to_string(); }
        match data[0] {
            0xA1 => "HANDSHAKE_ACK".to_string(),
            0x5F => "GET_HW_CODE".to_string(),
            0xD1 => "WRITE_MEMORY".to_string(),
            0xD4 => "READ_MEMORY".to_string(),
            0xD2 => "JUMP_DA".to_string(),
            _ => format!("BROM CMD: 0x{:02X}", data[0]),
        }
    }

    fn decode_firehose(&self, data: &[u8]) -> String {
        let s = String::from_utf8_lossy(data);
        if s.contains("<?xml") {
            if s.contains("program") { "XML: Program Partition".to_string() }
            else if s.contains("read") { "XML: Read Sector".to_string() }
            else if s.contains("patch") { "XML: Patch Partition".to_string() }
            else { "XML: Generic Command".to_string() }
        } else {
            "Firehose Data Stream".to_string()
        }
    }

    fn decode_odin(&self, data: &[u8]) -> String {
        if data.len() < 4 { return "Short Odin Frame".to_string(); }
        if data.starts_with(b"PIT") { "Odin: PIT Table Data".to_string() }
        else if data.contains(&0x64) { "Odin: Session Start".to_string() }
        else { "Odin Protocol Data".to_string() }
    }
}
