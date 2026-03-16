//! BLE communication with UAVLED devices via btleplug.

use std::time::Duration;

use btleplug::api::{
    Central, Manager as _, Peripheral as _, ScanFilter, WriteType,
};
use btleplug::platform::{Manager, Peripheral};
use uuid::Uuid;

#[allow(dead_code)]
const SERVICE_UUID: &str = "a0e4f5e0-1234-4b56-9abc-def012345678";
const CHAR_UUID: &str = "a0e4f5e1-1234-4b56-9abc-def012345678";
const DEVICE_NAME: &str = "UAVLED";
const CHUNK_SIZE: usize = 18;
const DEFAULT_SCAN_TIMEOUT: Duration = Duration::from_secs(5);

/// A discovered BLE device.
pub struct Device {
    pub name: String,
    pub address: String,
    pub peripheral: Peripheral,
}

/// Scan for UAVLED devices.
pub async fn scan(timeout: Option<Duration>) -> Result<Vec<Device>, String> {
    let timeout = timeout.unwrap_or(DEFAULT_SCAN_TIMEOUT);

    let manager = Manager::new()
        .await
        .map_err(|e| format!("BLE manager init failed: {}", e))?;

    let adapters = manager
        .adapters()
        .await
        .map_err(|e| format!("No BLE adapters: {}", e))?;

    let central = adapters
        .into_iter()
        .next()
        .ok_or_else(|| "No BLE adapter found".to_string())?;

    central
        .start_scan(ScanFilter::default())
        .await
        .map_err(|e| format!("Scan failed: {}", e))?;

    tokio::time::sleep(timeout).await;

    central
        .stop_scan()
        .await
        .map_err(|e| format!("Stop scan failed: {}", e))?;

    let peripherals = central
        .peripherals()
        .await
        .map_err(|e| format!("Failed to list peripherals: {}", e))?;

    let mut devices = Vec::new();
    for p in peripherals {
        if let Ok(Some(props)) = p.properties().await {
            if let Some(ref name) = props.local_name {
                if name.contains(DEVICE_NAME) {
                    devices.push(Device {
                        name: name.clone(),
                        address: props.address.to_string(),
                        peripheral: p,
                    });
                }
            }
        }
    }

    Ok(devices)
}

/// Send a JS script to a specific peripheral via BLE GATT write.
/// The script is UTF-8 encoded, chunked into 18-byte pieces, and
/// terminated with a null byte.
pub async fn send(peripheral: &Peripheral, code: &str) -> Result<SendResult, String> {
    // Connect
    peripheral
        .connect()
        .await
        .map_err(|e| format!("Connect failed: {}", e))?;

    // Discover services
    peripheral
        .discover_services()
        .await
        .map_err(|e| format!("Service discovery failed: {}", e))?;

    // Find our characteristic
    let char_uuid = Uuid::parse_str(CHAR_UUID)
        .map_err(|e| format!("Invalid UUID: {}", e))?;

    let characteristics = peripheral.characteristics();
    let target_char = characteristics
        .iter()
        .find(|c| c.uuid == char_uuid)
        .ok_or_else(|| format!("Characteristic {} not found", CHAR_UUID))?;

    // Prepare data: UTF-8 + null terminator
    let mut data = code.as_bytes().to_vec();
    data.push(0x00);

    let total_bytes = data.len();
    let mut chunks = 0;

    // Write in chunks
    for chunk in data.chunks(CHUNK_SIZE) {
        peripheral
            .write(target_char, chunk, WriteType::WithResponse)
            .await
            .map_err(|e| format!("Write failed at chunk {}: {}", chunks, e))?;
        chunks += 1;
    }

    // Disconnect
    let _ = peripheral.disconnect().await;

    Ok(SendResult {
        bytes_sent: total_bytes,
        chunks,
    })
}

/// Send a JS script to a device, scanning first if no address is provided.
pub async fn send_to_device(
    code: &str,
    device_addr: Option<&str>,
) -> Result<SendResult, String> {
    if let Some(addr) = device_addr {
        // Find specific device by address
        let devices = scan(None).await?;
        let device = devices
            .into_iter()
            .find(|d| d.address == addr)
            .ok_or_else(|| format!("Device {} not found", addr))?;
        send(&device.peripheral, code).await
    } else {
        // Auto-scan and use first UAVLED device
        let devices = scan(None).await?;
        let device = devices
            .into_iter()
            .next()
            .ok_or_else(|| "No UAVLED device found".to_string())?;
        send(&device.peripheral, code).await
    }
}

pub struct SendResult {
    pub bytes_sent: usize,
    pub chunks: usize,
}

/// Read data from a device's BLE characteristic.
/// Returns the string data read from the device.
pub async fn read_from_device(device_addr: Option<&str>) -> Result<String, String> {
    let devices = scan(None).await?;
    let device = if let Some(addr) = device_addr {
        devices
            .into_iter()
            .find(|d| d.address == addr)
            .ok_or_else(|| format!("Device {} not found", addr))?
    } else {
        devices
            .into_iter()
            .next()
            .ok_or_else(|| "No UAVLED device found".to_string())?
    };

    let peripheral = &device.peripheral;

    peripheral
        .connect()
        .await
        .map_err(|e| format!("Connect failed: {}", e))?;

    peripheral
        .discover_services()
        .await
        .map_err(|e| format!("Service discovery failed: {}", e))?;

    let char_uuid =
        Uuid::parse_str(CHAR_UUID).map_err(|e| format!("Invalid UUID: {}", e))?;

    let characteristics = peripheral.characteristics();
    let target_char = characteristics
        .iter()
        .find(|c| c.uuid == char_uuid)
        .ok_or_else(|| format!("Characteristic {} not found", CHAR_UUID))?;

    let data = peripheral
        .read(target_char)
        .await
        .map_err(|e| format!("Read failed: {}", e))?;

    let _ = peripheral.disconnect().await;

    String::from_utf8(data).map_err(|e| format!("Invalid UTF-8: {}", e))
}
