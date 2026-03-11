# 🔧 Loader Files Directory

This directory contains device-specific loader binaries required for hardware communication.

## Required Files

### MTK Loaders
- **`MTK_AllInOne_DA.bin`** - Download Agent for MediaTek BROM mode
  - Used for: MTK devices in BROM/Preloader mode
  - VID:PID: `0E8D:0003` or `0E8D:2000`
  - Purpose: Injected after BROM handshake to access memory

### Qualcomm Loaders
- **`prog_emmc_firehose.mbn`** - Firehose programmer for eMMC storage
  - Used for: Qualcomm devices in EDL mode
  - VID:PID: `05C6:9008`
  - Purpose: Uploaded via Sahara protocol to access flash memory

### Unisoc/SPD Loaders (TODO)
- **`fdl1.bin`** - First Download Loader
- **`fdl2.bin`** - Second Download Loader
- **`shdl.bin`** - Secure Download Loader

### Samsung Loaders (TODO)
- **Odin binaries** are embedded in the application (no external files needed)

## Where to Get Loader Files

### ⚠️ Important Notice
These loader files are **proprietary binaries** that must be obtained legally:

1. **Official Sources:**
   - MTK: Download from MediaTek official portal (requires NDA)
   - Qualcomm: Available through QFIL/QPST tools
   - Unisoc: Extract from official SPD Flash Tool
   - Samsung: Embedded in Odin tool

2. **Community Sources:**
   - XDA Developers forums
   - GSM forum communities
   - GitHub repositories (check licenses)

3. **Extract from Tools:**
   - MTK: Extract from SP Flash Tool
   - Qualcomm: Extract from QFIL installation
   - Samsung: Extract from Odin binaries

## File Placement

Once you have obtained the loader files legally:

```
src-tauri/
└── loaders/
    ├── MTK_AllInOne_DA.bin      # ~500KB - 2MB
    ├── prog_emmc_firehose.mbn   # ~100KB - 500KB
    ├── fdl1.bin                 # ~50KB (Unisoc)
    ├── fdl2.bin                 # ~100KB (Unisoc)
    └── shdl.bin                 # ~200KB (Unisoc)
```

## Verification

After placing loader files, verify they exist:

```bash
# Windows
dir src-tauri\loaders

# Linux/Mac
ls -lh src-tauri/loaders/
```

The application will automatically load these files at runtime from the resource directory.

## Security Notes

- ✅ Only use loader files from trusted sources
- ✅ Verify file hashes when possible
- ⚠️ Do not modify loader binaries (will break signatures)
- ⚠️ Keep loader files updated for new device support

## Development Mode

For **development and testing**, the application includes **mock fallbacks** when loader files are missing:

- MTK: Returns `MT6765_MOCK` HWID
- Qualcomm: Returns `00000000_MOCK` HWID
- Unisoc: Returns `SPD_MOCK_HWID`
- Samsung: Returns `SAMSUNG_ODIN_MOCK`

This allows UI/UX testing without requiring actual hardware or proprietary binaries.

---

*Last updated: March 2026*  
*Axiom Tools Team*
