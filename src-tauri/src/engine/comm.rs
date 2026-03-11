// Axiom Flasher Tools - Real Engine Core
// USB/Serial Communication Layer

use rusb::{Context, DeviceHandle, UsbContext};
use serialport::{SerialPort, SerialPortType};
use std::io::{Read, Write};
use std::time::Duration;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CommunicationError {
    #[error("USB error: {0}")]
    Usb(#[from] rusb::Error),
    
    #[error("Serial error: {0}")]
    Serial(String),
    
    #[error("Device not found")]
    DeviceNotFound,
    
    #[error("Connection error: {0}")]
    Connection(String),
    
    #[error("Protocol error: {0}")]
    Protocol(String),
    
    #[error("Timeout")]
    Timeout,
    
    #[error("Invalid response")]
    InvalidResponse,
    
    #[error("Write error: {0}")]
    WriteError(String),
    
    #[error("Read error: {0}")]
    ReadError(String),

    #[error("File system error: {0}")]
    FileSystem(String),

    #[error("Security error: {0}")]
    Security(String),

    #[error("Custom error: {0}")]
    Custom(String),
}

impl From<std::io::Error> for CommunicationError {
    fn from(err: std::io::Error) -> Self {
        CommunicationError::Serial(err.to_string())
    }
}

impl From<serialport::Error> for CommunicationError {
    fn from(err: serialport::Error) -> Self {
        CommunicationError::Serial(err.to_string())
    }
}

pub type Result<T> = std::result::Result<T, CommunicationError>;

/// Trait for unified communication (USB, Serial, Mock)
pub trait Communication: Send {
    fn read(&mut self, length: usize) -> Result<Vec<u8>>;
    fn write(&mut self, data: &[u8]) -> Result<()>;
    
    fn read_available(&mut self, max_length: usize) -> Result<Vec<u8>> {
        // Default implementation using read (might block until timeout)
        self.read(max_length)
    }
    
    fn bulk_read(&mut self, _endpoint: u8, length: usize) -> Result<Vec<u8>> {
        self.read(length)
    }
    
    fn bulk_write(&mut self, _endpoint: u8, data: &[u8]) -> Result<()> {
        self.write(data)
    }
    
    fn control_read(&self, _request_type: u8, _request: u8, _value: u16, _index: u16, _length: u16) -> Result<Vec<u8>> {
        Err(CommunicationError::Custom("Control read not supported".to_string()))
    }
    
    fn control_write(&self, _request_type: u8, _request: u8, _value: u16, _index: u16, _data: &[u8]) -> Result<()> {
        Err(CommunicationError::Custom("Control write not supported".to_string()))
    }
    
    fn set_baud_rate(&mut self, _baud_rate: u32) -> Result<()> {
        Ok(())
    }
    
    fn reset(&self) -> Result<()> {
        Ok(())
    }
}

/// USB Communication Handler
pub struct UsbDevice {
    handle: DeviceHandle<Context>,
    timeout: Duration,
}

impl UsbDevice {
    pub fn new(vid: u16, pid: u16) -> Result<Self> {
        let context = Context::new()?;
        let device = context
            .devices()?
            .iter()
            .find(|d| {
                if let Ok(desc) = d.device_descriptor() {
                    desc.vendor_id() == vid && desc.product_id() == pid
                } else {
                    false
                }
            })
            .ok_or(CommunicationError::DeviceNotFound)?;
        
        let handle = device.open()?;
        handle.set_auto_detach_kernel_driver(true)?;
        
        Ok(Self {
            handle,
            timeout: Duration::from_secs(5),
        })
    }
}

impl Communication for UsbDevice {
    fn read(&mut self, length: usize) -> Result<Vec<u8>> {
        self.bulk_read(0x81, length)
    }
    
    fn write(&mut self, data: &[u8]) -> Result<()> {
        self.bulk_write(0x01, data)
    }
    
    fn bulk_read(&mut self, endpoint: u8, length: usize) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; length];
        let read = self.handle.read_bulk(endpoint, &mut buf, self.timeout)?;
        buf.truncate(read);
        Ok(buf)
    }
    
    fn bulk_write(&mut self, endpoint: u8, data: &[u8]) -> Result<()> {
        let written = self.handle.write_bulk(endpoint, data, self.timeout)?;
        if written != data.len() {
            return Err(CommunicationError::WriteError(
                format!("Expected to write {} bytes, wrote {}", data.len(), written)
            ));
        }
        Ok(())
    }
    
    fn control_read(&self, request_type: u8, request: u8, value: u16, index: u16, length: u16) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; length as usize];
        let read = self.handle.read_control(
            request_type,
            request,
            value,
            index,
            &mut buf,
            self.timeout,
        )?;
        buf.truncate(read);
        Ok(buf)
    }
    
    fn control_write(&self, request_type: u8, request: u8, value: u16, index: u16, data: &[u8]) -> Result<()> {
        let written = self.handle.write_control(
            request_type,
            request,
            value,
            index,
            data,
            self.timeout,
        )?;
        if written != data.len() {
            return Err(CommunicationError::WriteError(
                format!("Expected to write {} bytes, wrote {}", data.len(), written)
            ));
        }
        Ok(())
    }

    fn reset(&self) -> Result<()> {
        self.handle.reset()?;
        Ok(())
    }
}

/// Serial Port Communication Handler
pub struct SerialDevice {
    port: Box<dyn SerialPort>,
}

impl SerialDevice {
    pub fn new(port_name: &str, baud_rate: u32) -> Result<Self> {
        let port = serialport::new(port_name, baud_rate)
            .timeout(Duration::from_secs(5))
            .open()?;
        
        Ok(Self { port })
    }
}

impl Communication for SerialDevice {
    fn read(&mut self, length: usize) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; length];
        let mut total_read = 0;
        
        while total_read < length {
            match self.port.read(&mut buf[total_read..]) {
                Ok(0) => return Err(CommunicationError::Timeout),
                Ok(n) => total_read += n,
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {
                    if total_read > 0 {
                        break;
                    }
                    return Err(CommunicationError::Timeout);
                }
                Err(e) => return Err(CommunicationError::ReadError(e.to_string())),
            }
        }
        
        Ok(buf)
    }
    
    fn read_available(&mut self, max_length: usize) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; max_length];
        match self.port.read(&mut buf) {
            Ok(n) => {
                buf.truncate(n);
                Ok(buf)
            }
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => Ok(vec![]),
            Err(e) => Err(CommunicationError::ReadError(e.to_string())),
        }
    }
    
    fn write(&mut self, data: &[u8]) -> Result<()> {
        self.port.write_all(data)?;
        self.port.flush()?;
        Ok(())
    }
    
    fn set_baud_rate(&mut self, baud_rate: u32) -> Result<()> {
        self.port.set_baud_rate(baud_rate)?;
        Ok(())
    }
}

/// Mock Device for Automated Testing
#[allow(dead_code)]
pub struct MockDevice {
    pub responses: std::collections::VecDeque<Vec<u8>>,
    pub sent_data: Vec<Vec<u8>>,
}

impl MockDevice {
    pub fn new() -> Self {
        Self {
            responses: std::collections::VecDeque::new(),
            sent_data: Vec::new(),
        }
    }
    
    pub fn push_response(&mut self, resp: Vec<u8>) {
        self.responses.push_back(resp);
    }
}

impl Communication for MockDevice {
    fn read(&mut self, length: usize) -> Result<Vec<u8>> {
        self.responses.pop_front()
            .map(|mut v| {
                v.truncate(length);
                v
            })
            .ok_or(CommunicationError::Timeout)
    }
    
    fn write(&mut self, data: &[u8]) -> Result<()> {
        self.sent_data.push(data.to_vec());
        Ok(())
    }

    fn reset(&self) -> Result<()> {
        Ok(())
    }
}

/// Device Type Detection
pub fn detect_mtk_device() -> Option<String> {
    if let Ok(ports) = serialport::available_ports() {
        for port in ports {
            if let SerialPortType::UsbPort(info) = &port.port_type {
                // MediaTek BROM VID/PID
                if info.vid == 0x0E8D && (info.pid == 0x0003 || info.pid == 0x2000) {
                    return Some(port.port_name);
                }
            }
        }
    }
    None
}

/// Device Type Detection
pub fn detect_qcom_device() -> Option<String> {
    if let Ok(ports) = serialport::available_ports() {
        for port in ports {
            if let SerialPortType::UsbPort(info) = &port.port_type {
                // Qualcomm EDL VID/PID
                if info.vid == 0x05C6 && (info.pid == 0x9008 || info.pid == 0x900E) {
                    return Some(port.port_name);
                }
            }
        }
    }
    None
}

/// Device Type Detection (SPD)
pub fn detect_spd_device() -> Option<String> {
    if let Ok(ports) = serialport::available_ports() {
        for port in ports {
            if let SerialPortType::UsbPort(info) = &port.port_type {
                // Unisoc/SPD VID/PID (Common: 0x1782:0x4D00)
                if info.vid == 0x1782 && info.pid == 0x4D00 {
                    return Some(port.port_name);
                }
            }
        }
    }
    None
}

/// Device Type Detection (Rockchip)
pub fn detect_rockchip_device() -> bool {
    // Rockchip Maskrom (Common: 0x2207:0x330A)
    detect_usb_device(0x2207, 0x330A)
}

/// Device Type Detection (Allwinner)
pub fn detect_allwinner_device() -> bool {
    // Allwinner FEL (Common: 0x1F3A:0xEFE8)
    detect_usb_device(0x1F3A, 0xEFE8)
}

pub fn detect_usb_device(vid: u16, pid: u16) -> bool {
    if let Ok(devices) = rusb::devices() {
        for device in devices.iter() {
            if let Ok(desc) = device.device_descriptor() {
                if desc.vendor_id() == vid && desc.product_id() == pid {
                    return true;
                }
            }
        }
    }
    false
}
