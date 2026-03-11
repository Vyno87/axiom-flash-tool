# Axiom Tools Studio - User Guide

Welcome to the official user guide for **Axiom Tools Studio**, the enterprise-grade solution for mobile forensics, diagnostics, and firmware flashing.

## 🏁 1. First-Time Setup & Activation

### 1.1 Hardware ID (HWID)
Upon the first launch, Axiom Tools generates a unique **Hardware ID (HWID)** based on your PC's components (CPU, Motherboard, and Storage). This ID is used to cryptographically bind your license to your machine.

### 1.2 License Activation
To activate the full suite:
1.  Copy your **HWID** from the Settings menu.
2.  Provide the HWID to your administrator to receive an **Ed25519 License Key**.
3.  Paste the key into the activation field.
4.  The application will verify the digital signature locally (no internet required for verification).

---

## 🔌 2. Connecting Devices

Axiom Tools supports multiple SoC platforms. For successful detection, follow these boot procedures:

### 2.1 MediaTek (MTK) - BROM Mode
*   **Procedure**: Power off the device. Hold **Volume Down + Volume Up** (or just Volume Down) and connect the USB cable.
*   **Detection**: Labeled as "MediaTek USB Port (COMx)" in the device monitor.
*   **Operations**: SLA/DAA Bypass, Partition Read/Write, NVRAM Backup.

### 2.2 Qualcomm - EDL Mode (9008)
*   **Procedure**: Use an EDL cable, test points, or key combinations (varies by model) to enter **Emergency Download Mode**.
*   **Detection**: Labeled as "Qualcomm HS-USB QDLoader 9008".
*   **Protocols**: Sahara Handshake -> Firehose Protocol.

### 2.3 Samsung - Download Mode (Odin)
*   **Procedure**: Power off. Hold **Volume Down + Home + Power** (or Vol Down + Bixby + Power).
*   **Detection**: Labeled as "Samsung Mobile USB Port".
*   **Files Support**: PIT, BL, AP, CP, CSC.

### 2.4 Apple - DFU Mode
*   **Procedure**: Follow standard DFU timing (Power + Home/Vol Down) for your specific iPhone/iPad model.
*   **Detection**: Labeled as "Apple Mobile Device (DFU Mode)".

---

## 📦 3. Firmware Operations

### 3.1 Firmware Analysis
Before flashing, use the **Analyze** feature to:
*   Identify firmware type (Oppo OFP, Unisoc PAC, Samsung MD5/TAR).
*   Verify file integrity and checksums.
*   View the partition list contained within the package.

### 3.2 Firmware Extraction
Axiom Tools uses **Mapped I/O (Zero-RAM)** technology:
1.  Select your firmware file.
2.  Select an output directory.
3.  The engine extracts individual partition images without consuming system memory, even for 10GB+ files.

---

---

## 🛠️ 4. Repair & Unlock Operations (Enterprise Pro)

Axiom Tools Studio provides professional-grade security unlocking and system repair tools directly through the hardware engine.

### 4.1 Unlock FRP (Google Account)
Used to bypass the Google verification screen after a reset:
1.  Navigate to the **Repair** tab.
2.  Select your device's brand or choose a **Generic** chipset profile.
3.  Select **Erase FRP** from the operation list.
4.  Connect the device in the appropriate mode (e.g., MTK BROM or Qualcomm EDL).
5.  Click **EXECUTE**.

### 4.2 Factory Reset (Low-Level Wipe)
A safety-first approach to wiping devices that are locked or experiencing system loops:
*   Uses real-time partition-level erasing (Userdata partition).
*   Bypasses standard recovery screen locks.

### 4.3 Auth Bypass (SLA/DAA)
Modern MediaTek chipsets require an exploit to accept unsigned payloads:
*   Toggle **AUTH BYPASS** in the sidebar before starting the operation.
*   The engine will automatically execute the exploit sequence during the handshake.

### 4.4 Read Info (Hardware Metadata)
Retrieves deep-level technical data directly from the SoC:
*   HW Version, SW Version, Bootloader Status, and Secure Boot state.
*   Essential for legal forensics and technical diagnostics.

---

## 🌩️ 5. Cloud Intelligence & Subscriptions (Phase 13)

Axiom Tools Studio features an enterprise **Axiom Cloud** bridge (Supabase) for real-time model updates, loader streaming, and TERA Master account management.

### 4.1 TERA Master & Super Admin Authentication
To access premium operations (like Auto-Pilot bypasses and generic loaders):
1. Navigate to the **Account** tab.
2. Enter your Axiom Technician assigned Email and Password.
3. Click **Sign in to Axiom Cloud Service**.
4. Upon success, your "Subscription" tier will display:
    *   **TERA Master (Gold)**: Advanced technician features.
    *   **SUPER ADMIN (Purple)**: Full administrative access, owner-only bypasses, and hardware debugging protocols.
100: 

### 4.2 Advanced Professional Unlocking (Phase 15)
The **Repair** tab now supports deep-level unlocking:
*   **Xiaomi Mi Account Bypass**: Full anti-relock & sensor fix for MTK/Qualcomm.
*   **Samsung Account Removal**: MTP-based token wiping.
*   **iCloud Hello Screen**: DFU-based exploit chain for Apple devices.
*   **Identity Repair**: Secure IMEI and Serial Number writing to NVRAM.

### 4.3 Hardware & Forensics (Phase 16)
*   **Direct ISP Mode**: Connect directly to eMMC/UFS memory chips via JTAG or test points for dead boot repair.
*   **Advanced Forensics**: Carving and logical extraction of user data (SQLite/Keychain).

---

## 📋 5. Professional Repair & System Security (Audit Phase)

Axiom Tools Studio Enterprise includes advanced parameter controls for service center professionals.

### 5.1 Advanced Repair Parameters
When performing Identity or Connectivity repairs, utilize the **Repair Parameters** fields:
- **IMEI (15 Digits)**: Enter the official device IMEI for restoration.
- **Serial Number**: Enter the factory-assigned serial number.
- **BT/Wi-Fi MAC**: Enter the original hardware MAC addresses to restore connectivity.
*Note: These fields are required for professional-grade restoration to avoid "Null IMEI" errors.*

### 5.2 OTA Protection & Anti-Relock
To prevent devices from being re-locked or updated to unsupported versions:
1. Navigate to the **Repair** tab -> **System Security**.
2. Click the **OTA Protection** toggle.
3. Once active, the engine will modify the system's update configuration to intercept and block official manufacturer update servers.

---

## 🌩️ 6. Cloud Intelligence & Subscriptions (Phase 13)
You no longer need to download gigabytes of loaders manually. When an operation requires a specific DA (Download Agent) or Firehose file, the engine will:
1. Check the local `loaders/` directory.
2. If missing, automatically securely stream it from the Axiom Cloud via SHA-256 verification.

### 4.3 Custom Database Environments
1.  Navigate to `src-tauri/`.
2.  Create a file named `.env` (you can copy `.env.example`).
3.  Fill in your **SUPABASE_URL** and **SUPABASE_KEY**.
    *   *Note: Place the .env file inside the `src-tauri` folder to ensure the engine detects it.*

### 4.2 Database Schema
Supabase allows sharing projects. To avoid conflicts, Axiom Tools uses prefixed names by default. Create the following in your Supabase project:

*   **Table: `axiom_models`**: Stores brand, model name, chipset, and supported operations.
*   **Table: `axiom_loaders`**: Stores chipset IDs and filename manifests.
*   **Storage Bucket: `axiom_loaders`**: Upload your `.bin` (DA) and `.elf` (Firehose) files here.

#### 💡 Resolving Conflicts (Multiple Projects)
If you are using the same Supabase project for another Axiom project and want to keep the data separate:
1.  Add `SUPABASE_TABLE_MODELS=my_unique_models` (and others) to your `.env` file.
2.  The application will use those unique names instead of the defaults.

---

## 🛡️ 6. Security & Privacy

### 6.1 HWID-Bound Encrypted Settings
All application configurations are stored in `AxiomSettings.dat`. This file is encrypted using **AES-256-CBC**. Because the encryption key is derived from your HWID (Hardware Fingerprint), settings cannot be stolen, moved, or read on another PC.

### 6.2 Server-Side License Verification
When you activate a Team License (AXIOM-XXXX-XXXX), the engine:
1. Verifies the Ed25519 cryptographic signature locally.
2. Contacts the Axiom Cloud `license_keys` table to ensure the key is not `blocked` and is strictly bound to your current `hwid_hash`.

### 6.3 Secure Memory Wiping (SecureWipe)
Axiom Tools implements a **Zero-Forensics** memory policy. After any sensitive operation (reading IMEI, ECID, or encryption keys), the application explicitly wipes those buffers from system RAM using volatile memory writes.

---

## ❓ 7. Troubleshooting

*   **Device not detected**: Ensure you have the latest USB drivers (MTK VCOM, Qualcomm 9008, etc.) installed.
*   **License Error**: Ensure your PC's hardware hasn't changed significantly (e.g., new CPU/Motherboard), as this will change your HWID.
*   **Extraction Failed**: Check if you have enough disk space in the destination folder. The mapping engine requires contiguous disk access.

---
*Axiom Tools Studio - Precision. Security. Performance.*
