use serialport::{SerialPortInfo, SerialPortType};
use std::io::{self, Read};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Events emitted by the serial reader. This application is intentionally
/// read-only: it can inspect telemetry but cannot transmit device commands.
pub enum DeviceEvent {
    Connected { port_name: String, baud: u32 },
    Data(String),
    Disconnected(String),
}

pub struct DeviceConnection {
    pub port_name: String,
    stop_tx: Sender<()>,
    pub rx: Receiver<DeviceEvent>,
    worker: Option<JoinHandle<()>>,
}

impl DeviceConnection {
    pub fn stop(&mut self) {
        let _ = self.stop_tx.send(());
        if let Some(worker) = self.worker.take() {
            // The serial read has a short timeout, so shutdown remains bounded.
            let _ = worker.join();
        }
    }
}

impl Drop for DeviceConnection {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn list_ports() -> Result<Vec<SerialPortInfo>, String> {
    serialport::available_ports().map_err(|error| format!("Seri portlar listelenemedi: {error}"))
}

pub fn port_kind(port: &SerialPortInfo) -> &'static str {
    match &port.port_type {
        SerialPortType::UsbPort(_) => "USB",
        SerialPortType::PciPort => "PCI",
        SerialPortType::BluetoothPort => "BT",
        SerialPortType::Unknown => "?",
    }
}

pub fn connect(port_name: String, baud: u32) -> Result<DeviceConnection, String> {
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let (event_tx, event_rx) = mpsc::channel::<DeviceEvent>();
    let worker_name = port_name.clone();

    let worker = thread::Builder::new()
        .name(format!("serial-reader-{worker_name}"))
        .spawn(move || {
            let mut port = match serialport::new(&worker_name, baud)
                .timeout(Duration::from_millis(100))
                .open()
            {
                Ok(port) => port,
                Err(error) => {
                    let _ = event_tx.send(DeviceEvent::Disconnected(format!(
                        "Bağlantı açılamadı: {error}"
                    )));
                    return;
                }
            };

            let _ = event_tx.send(DeviceEvent::Connected {
                port_name: worker_name.clone(),
                baud,
            });

            let mut buffer = [0_u8; 1024];
            loop {
                if stop_rx.try_recv().is_ok() {
                    break;
                }

                match port.read(&mut buffer) {
                    Ok(0) => {}
                    Ok(count) => {
                        let text = String::from_utf8_lossy(&buffer[..count]).into_owned();
                        if !text.is_empty() && event_tx.send(DeviceEvent::Data(text)).is_err() {
                            break;
                        }
                    }
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::TimedOut
                                | io::ErrorKind::WouldBlock
                                | io::ErrorKind::Interrupted
                        ) => {}
                    Err(error) => {
                        let _ = event_tx.send(DeviceEvent::Disconnected(format!(
                            "Seri bağlantı koptu: {error}"
                        )));
                        return;
                    }
                }
            }

            let _ = event_tx.send(DeviceEvent::Disconnected("Bağlantı kapatıldı".into()));
        })
        .map_err(|error| format!("Seri okuyucu başlatılamadı: {error}"))?;

    Ok(DeviceConnection {
        port_name,
        stop_tx,
        rx: event_rx,
        worker: Some(worker),
    })
}
