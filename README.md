# Axiom Tools Studio

A high-performance, enterprise-grade desktop application for mobile device diagnostics and firmware flashing. Built with **Tauri v2 (Rust)** and **Vanilla JavaScript**.

## 🚀 Key Features

- **Real-time Hardware Monitoring**: Automatically detects USB (VID/PID filtering) and COM ports for MTK, Qualcomm, Samsung, and Apple devices.
- **Enterprise-Grade Security**:
  - **Ed25519 Licensing**: Secure digital signature verification for machine-bound licenses.
  - **HWID-Bound AES-256-CBC**: Persistent settings encrypted and tied to a unique hardware fingerprint (SHA-256 + Salt).
  - **Secure Memory (Wipe)**: Explicit zero-filling of sensitive buffers (IMEI, keys, device IDs) after use to prevent memory forensics.
- **Cloud Intelligence (Axiom Cloud)**:
  - **Live Synchronization**: Real-time fetching of device models, supported operations, and loader manifests.
  - **Auto-Downloader**: CRC32/SHA-256 verified streaming of heavy DA/Auth/Firehose loaders directly into local cache.
  - **TERA Master Accounts**: Subscription-based authentication linked to hardware fingerprints.
- **High-Performance Engine**:
  - **Mapped I/O**: Zero-RAM overhead firmware extraction using memory-mapped files (memmap2).
  - **Pro Firmware Support**: Real parsing for Samsung (.pit), Huawei (.app), Apple (.ipsw), Oppo (.ozip), MTK Scatter, and Qualcomm XML.
  - **Real Protocols**: Integrated real communication layers for MediaTek (BROM/SLA/DAA), Qualcomm (EDL/Sahara/Firehose), and Samsung (Odin).
  - **Generic Chipset Flex**: Universal support for unlisted devices via generic SoC profiles.
- **Premium UI**: Frameless, dark-mode design with smooth animations, professional console logging, and active hardware toggles.

## 🛠 Tech Stack

- **Backend**: Rust, Tauri v2, Supabase (PostgreSQL & Storage), Rusb (USB), Serialport (COM), Sha2/Ed25519 (Security), Aes/Cbc (Encryption), Memmap2 (Performance), Reqwest (Async HTTP).
- **Frontend**: Vanilla JavaScript (ES Module-based), CSS3 (Custom design system), Vite (Bundler).

## 🏁 Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/)
- [Rust](https://rust-lang.org/)
- [pnpm](https://pnpm.io/) or [npm](https://www.npmjs.com/)

### Development

1. Install dependencies:
   ```bash
   npm install
   ```

2. Run the application in development mode:
   ```bash
   npm run tauri dev
   ```

3. Build for production:
   ```bash
   npm run tauri build
   ```

## 🏗 Project Structure

- `src/`: Vanilla JS frontend code.
- `src-tauri/src/engine/`: Modular SoC execution logic & Security core.
- `src-tauri/src/lib.rs`: Bridge logic, production command definitions, and SecureWipe implementation.
- `brain/`: Project documentation, roadmap, and architecture logs.

---
**Status**: 100% Production Ready | **Build**: CLEAN (0 Warnings, 0 Errors)
*Created by Axiom Tools Team*
