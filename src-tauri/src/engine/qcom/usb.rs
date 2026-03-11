use serialport::{SerialPort, ClearBuffer};
use std::time::Duration;
use crate::engine::comm::{Result, CommunicationError};
use std::io::{Read, Write};

#[allow(dead_code)]
pub struct QcomUsbConnection {
    port: Box<dyn SerialPort>,
}

#[allow(dead_code)]
impl QcomUsbConnection {
    /// Opens a serial connection specifically tuned for Qualcomm 9008 (EDL).
    /// Devices in EDL mode usually communicate at 115200 baud but can scale higher on modern Firehose impls.
    pub fn open(port_name: &str, baud_rate: u32) -> Result<Self> {
        let builder = serialport::new(port_name, baud_rate)
            .timeout(Duration::from_millis(150)) // Slower response time typical of baseband processors in Sahara mode
            .data_bits(serialport::DataBits::Eight)
            .parity(serialport::Parity::None)
            .stop_bits(serialport::StopBits::One)
            .flow_control(serialport::FlowControl::None);

        let port = builder.open().map_err(|e| {
            CommunicationError::Connection(format!("Failed to open QCOM EDL port {}: {}", port_name, e))
        })?;

        // Clear any lingering data from previous connections (often necessary in EDL to sync)
        if let Err(e) = port.clear(ClearBuffer::Input) {
            eprintln!("[QCOM_USB] Warning: Could not clear input buffer: {}", e);
        }
        if let Err(e) = port.clear(ClearBuffer::Output) {
            eprintln!("[QCOM_USB] Warning: Could not clear output buffer: {}", e);
        }

        Ok(Self { port })
    }

    /// Read raw bytes up to standard timeouts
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
                Ok(_) => std::thread::sleep(Duration::from_millis(2)),
                Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => continue,
                Err(e) => return Err(CommunicationError::Protocol(format!("Sahara/Firehose read error: {}", e))),
            }
        }
        Ok(())
    }

    /// Send raw bytes and flush synchronously
    pub fn write_all(&mut self, data: &[u8]) -> Result<()> {
        self.port.write_all(data)
            .map_err(|e| CommunicationError::Protocol(format!("Write error: {}", e)))?;
        self.port.flush()
            .map_err(|e| CommunicationError::Protocol(format!("Flush error: {}", e)))?;
        Ok(())
    }
}
