use serialport::{SerialPort, ClearBuffer};
use std::time::Duration;
use crate::engine::comm::{Result, CommunicationError};
use std::io::{Read, Write};

#[allow(dead_code)]
pub struct MtkUsbConnection {
    port: Box<dyn SerialPort>,
    port_name: String,
}

#[allow(dead_code)]
impl MtkUsbConnection {
    /// Opens a serial connection to the MTK device (usually CDC-ACM).
    /// Default MTK BROM baud rate is 115200.
    pub fn open(port_name: &str, baud_rate: u32) -> Result<Self> {
        let builder = serialport::new(port_name, baud_rate)
            .timeout(Duration::from_millis(50)) // Short timeout for rapid polling
            .data_bits(serialport::DataBits::Eight)
            .parity(serialport::Parity::None)
            .stop_bits(serialport::StopBits::One)
            .flow_control(serialport::FlowControl::None);

        let mut port = builder.open().map_err(|e| {
            CommunicationError::Connection(format!("Failed to open MTK port {}: {}", port_name, e))
        })?;

        // Clear any lingering data from previous connections
        if let Err(e) = port.clear(ClearBuffer::Input) {
            eprintln!("[MTK_USB] Warning: Could not clear input buffer: {}", e);
        }
        if let Err(e) = port.clear(ClearBuffer::Output) {
            eprintln!("[MTK_USB] Warning: Could not clear output buffer: {}", e);
        }

        // Send DTR/RTS signals for some specific VCOM drivers
        let _ = port.write_data_terminal_ready(true);
        let _ = port.write_request_to_send(true);

        Ok(Self {
            port,
            port_name: port_name.to_string(),
        })
    }

    /// Read an exact number of bytes within a maximum total timeout.
    pub fn read_exact_timeout(&mut self, buf: &mut [u8], timeout_ms: u64) -> Result<()> {
        let start = std::time::Instant::now();
        let total_len = buf.len();
        let mut read = 0;

        while read < total_len {
            if start.elapsed().as_millis() as u64 > timeout_ms {
                return Err(CommunicationError::Timeout);
            }

            match self.port.read(&mut buf[read..]) {
                Ok(n) if n > 0 => read += n,
                Ok(_) => std::thread::sleep(Duration::from_millis(1)), // Yield to prevent spinning
                Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => continue, // Port level timeout reached, re-loop
                Err(e) => return Err(CommunicationError::Protocol(format!("Read error: {}", e))),
            }
        }
        Ok(())
    }

    /// Read bytes dynamically until buffer full or timeout.
    pub fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.port.read(buf)
    }

    /// Write bytes sequentially.
    pub fn write_all(&mut self, data: &[u8]) -> Result<()> {
        self.port.write_all(data)
            .map_err(|e| CommunicationError::Protocol(format!("Write error: {}", e)))?;
        self.port.flush()
            .map_err(|e| CommunicationError::Protocol(format!("Flush error: {}", e)))?;
        Ok(())
    }

    /// Change baud rate (used when switching from BROM 115200 to higher speeds like 921600).
    pub fn set_baud_rate(&mut self, baud_rate: u32) -> Result<()> {
        self.port.set_baud_rate(baud_rate)
            .map_err(|e| CommunicationError::Protocol(format!("Failed to set baud rate: {}", e)))
    }

    pub fn port_name(&self) -> &str {
        &self.port_name
    }
}
