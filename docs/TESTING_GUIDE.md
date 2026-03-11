# 🧪 Axiom Flasher Tools - Testing Guide

**Version:** 1.0  
**Last Updated:** March 2026  
**Status:** Ready for Device Testing

---

## 📋 Table of Contents

1. [Overview](#overview)
2. [Testing Framework](#testing-framework)
3. [Device Preparation](#device-preparation)
4. [Running Tests](#running-tests)
5. [Test Procedures](#test-procedures)
6. [Troubleshooting](#troubleshooting)
7. [Safety Guidelines](#safety-guidelines)

---

## 🎯 Overview

The Axiom Flasher Tools testing framework provides automated tests for all supported device protocols:

- **MTK BROM** - MediaTek Boot ROM
- **Qualcomm EDL** - Qualcomm Emergency Download Mode
- **Samsung Odin** - Samsung Download Mode
- **Apple DFU** - Apple Device Firmware Update

### Test Coverage

| Test Suite | Tests | Purpose |
|------------|-------|---------|
| MTK BROM | 5 | Detection, Handshake, SLA/DAA Bypass, Info Read |
| Qualcomm EDL | 2 | Detection, Sahara Hello |
| Samsung Odin | 2 | Detection, Odin Handshake |
| Apple DFU | 1 | Detection |

---

## 🔧 Testing Framework

### Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Frontend (JavaScript)                 │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐              │
│  │  Quick   │  │   Full   │  │  Test    │              │
│  │  Test    │  │   Tests  │  │ Results  │              │
│  └──────────┘  └──────────┘  └──────────┘              │
└─────────────────────────────────────────────────────────┘
                         ↕ IPC (Tauri)
┌─────────────────────────────────────────────────────────┐
│                   Backend (Rust)                         │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐              │
│  │  MTK     │  │  QCOM    │  │  Samsung │              │
│  │  Tests   │  │  Tests   │  │  Tests   │              │
│  └──────────┘  └──────────┘  └──────────┘              │
└─────────────────────────────────────────────────────────┘
```

### Tauri Commands

```rust
// Run quick device detection test
run_quick_test() -> String

// Run full test suite
run_tests(suite: String) -> TestSuiteResult
```

### Test Result Structure

```json
{
  "suite_name": "MTK BROM Tests",
  "device_type": "MediaTek",
  "total_tests": 5,
  "passed": 3,
  "failed": 0,
  "skipped": 2,
  "success_rate": 100.0,
  "test_cases": [
    {
      "name": "Device Detection",
      "status": "Passed",
      "duration_ms": 150,
      "log": ["✓ MTK device detected on COM3"]
    }
  ]
}
```

---

## 📱 Device Preparation

### MTK Devices (MediaTek)

**Required:**
- Device with MediaTek chipset
- USB cable (USB-A to USB-C/Micro-USB)
- Windows PC with USB drivers installed

**Entering BROM Mode:**

1. **Power off** the device completely
2. **Remove battery** (if removable)
3. **Press and hold** Volume Down (-)
4. **Connect USB cable** while holding Volume Down
5. **Wait 3 seconds**, then release Volume Down

**Device Indicators:**
- Windows: New USB device detected
- Device Manager: `MediaTek USB Port` or `MTK USB Port`
- VID:PID: `0E8D:0003` or `0E8D:2000`

**Compatible Devices:**
- Xiaomi Redmi 9 (M2004C3MG)
- Realme C3 (RMX2020)
- Infinix Hot 10 (X682B)
- Tecno Spark 6 (KE7)

---

### Qualcomm Devices (EDL Mode)

**Required:**
- Device with Qualcomm chipset
- USB cable
- Test point tool (paperclip or tweezers)
- EDL drivers installed

**Entering EDL Mode:**

**Method 1: Test Point (Recommended)**
1. **Power off** the device
2. **Remove back cover** (if necessary)
3. **Locate test point** (search XDA for your device)
4. **Short test point to ground** with metal tool
5. **Connect USB cable** while shorting
6. **Hold for 3 seconds**, then release

**Method 2: Button Combination**
1. **Power off** the device
2. **Press and hold** Volume Up (+)
3. **Connect USB cable** while holding Volume Up
4. **Wait 5 seconds**, then release

**Device Indicators:**
- Windows: `Qualcomm HS-USB QDLoader 9008`
- Device Manager: `Ports (COM & LPT)` → `Qualcomm HS-USB QDLoader 9008 (COMx)`
- VID:PID: `05C6:9008`

**Compatible Devices:**
- Xiaomi Mi 9 (Qualcomm SDM855)
- OnePlus 7 (Qualcomm SDM855)
- LG G8 ThinQ (Qualcomm SDM855)

---

### Samsung Devices (Download Mode)

**Required:**
- Samsung device (Exynos or Qualcomm)
- USB cable
- Odin drivers installed

**Entering Download Mode:**

**For Devices with Home Button:**
1. **Power off** the device
2. **Press and hold:** Volume Down (-) + Home + Power
3. **Hold all 3 buttons** for 5 seconds
4. **Release all buttons** when warning screen appears
5. **Press Volume Up** to continue

**For Devices without Home Button:**
1. **Power off** the device
2. **Press and hold:** Volume Down (-) + Volume Up (+)
3. **Connect USB cable** while holding buttons
4. **Hold for 3 seconds**, then release

**Device Indicators:**
- Windows: `Samsung USB Composite Device`
- Odin: `ID:COM` port turns blue
- VID:PID: `04E8:685D` or `04E8:6864`

**Compatible Devices:**
- Samsung Galaxy J7 Pro (SM-J730F)
- Samsung Galaxy A50 (SM-A505F)
- Samsung Galaxy S8/S9/S10 series

---

### Apple Devices (DFU Mode)

**Required:**
- iPhone or iPad
- Lightning/USB-C cable
- iTunes or Finder (macOS)

**Entering DFU Mode:**

**iPhone 8 and Newer:**
1. **Connect to computer**
2. **Press Volume Up**, release quickly
3. **Press Volume Down**, release quickly
4. **Press and hold Power** until screen goes black
5. **Immediately press and hold Volume Down** while holding Power
6. **Hold both for 5 seconds**
7. **Release Power**, continue holding Volume Down for 10 seconds

**iPhone 7/7 Plus:**
1. **Connect to computer**
2. **Press and hold Power + Volume Down**
3. **Hold for 10 seconds**
4. **Release Power**, continue holding Volume Down for 10 seconds

**iPhone 6s and Older:**
1. **Connect to computer**
2. **Press and hold Power + Home**
3. **Hold for 10 seconds**
4. **Release Power**, continue holding Home for 10 seconds

**Device Indicators:**
- iTunes/Finder: "iPhone in recovery mode detected"
- Device Manager: `Apple Mobile Device (DFU Mode)`
- VID:PID: `05AC:12A8`
- Screen: **Completely black** (no logo)

---

## 🚀 Running Tests

### From Frontend UI

1. **Open Axiom Flasher Tools**
2. **Navigate to Settings/Tests tab**
3. **Select test type:**
   - Quick Test - Fast device detection
   - Full Tests - Complete protocol testing
4. **Click "Run Tests"**
5. **View results** in real-time

### Test Output

```
================================================================================
AXIOM FLASHER TOOLS - TEST RESULTS
================================================================================

[MTK BROM Tests]
Device Type: MediaTek
Timestamp: 2026-03-08T10:30:45Z
Results: 3/5 passed (60.0%)
Skipped: 2

Test Cases:
  ✓ Device Detection - 150ms
    ✓ MTK device detected on COM3
  ✓ Handshake - 250ms
    Connected successfully
    ✓ Handshake: BROM Handshake successful
  ✓ SLA Bypass - 1200ms
    ✓ SLA Bypass: SLA Bypass successful - Device unlocked
  ⊘ DAA Bypass - 0ms
    No device detected
  ⊘ Read Info - 0ms
    No device detected

================================================================================
OVERALL SUMMARY
================================================================================
Total Tests: 5
Passed: 3
Failed: 0
Skipped: 2

🎉 ALL TESTS PASSED!
================================================================================
```

### Test Status Icons

| Icon | Status | Meaning |
|------|--------|---------|
| ✓ | Passed | Test completed successfully |
| ✗ | Failed | Test encountered an error |
| ⊘ | Skipped | Test skipped (prerequisites not met) |
| ○ | Pending | Test not yet executed |

---

## 📖 Test Procedures

### MTK BROM Test Sequence

**Pre-requisites:**
- MTK device in BROM mode
- USB drivers installed
- Device detected in Device Manager

**Test Steps:**

1. **Device Detection** (Expected: <500ms)
   - Scan for MTK USB devices
   - Verify VID:PID 0E8D:0003
   - Identify COM port

2. **BROM Handshake** (Expected: <1s)
   - Open COM port
   - Send handshake command (0xD7)
   - Verify response

3. **SLA Bypass** (Expected: <2s)
   - Send SLA challenge
   - Calculate bypass response
   - Verify bypass success

4. **DAA Bypass** (Expected: <2s)
   - Send DAA disable command
   - Verify response

5. **Read Info** (Expected: <1s)
   - Read HW version
   - Read SW version
   - Read security status

**Expected Results:**
- All tests pass: ✓✓✓✓✓
- Device fully unlocked for operations

---

### Qualcomm EDL Test Sequence

**Pre-requisites:**
- Qualcomm device in EDL mode
- EDL drivers installed
- COM port identified

**Test Steps:**

1. **Device Detection** (Expected: <500ms)
   - Scan for Qualcomm USB devices
   - Verify VID:PID 05C6:9008
   - Identify COM port

2. **Sahara Hello** (Expected: <2s)
   - Open COM port
   - Send Sahara HELLO packet
   - Parse HELLO response
   - Extract max payload size

**Expected Results:**
- All tests pass: ✓✓
- Sahara protocol initialized

---

### Samsung Odin Test Sequence

**Pre-requisites:**
- Samsung device in Download Mode
- Odin drivers installed
- Odin port detected

**Test Steps:**

1. **Device Detection** (Expected: <500ms)
   - Scan for Samsung USB devices
   - Verify VID:PID 04E8:685D

2. **Odin Handshake** (Expected: <1s)
   - Open USB device
   - Send handshake packet
   - Verify response

**Expected Results:**
- All tests pass: ✓✓
- Odin protocol ready

---

## 🔍 Troubleshooting

### Common Issues

#### No Devices Detected

**Symptoms:**
- All tests show "No device detected"
- Device Manager shows no new devices

**Solutions:**
1. **Check USB cable** - Try different cable
2. **Check USB port** - Try different USB port
3. **Install drivers** - Install appropriate USB drivers
4. **Retry device entry** - Re-enter boot mode

---

#### MTK BROM Not Detected

**Symptoms:**
- Device shows as unknown USB device
- VID:PID not 0E8D:0003

**Solutions:**
1. **Verify BROM mode** - Ensure device is in BROM, not Preloader
2. **Install MTK drivers** - Download from MediaTek
3. **Try different USB port** - Use USB 2.0 port
4. **Check battery** - Ensure battery has charge

---

#### Qualcomm EDL Not Detected

**Symptoms:**
- Device shows as QDLoader 900E instead of 9008
- No COM port assigned

**Solutions:**
1. **Check test point** - Ensure good contact
2. **Install Qualcomm drivers** - Download from Qualcomm
3. **Update drivers manually** - Device Manager → Update Driver
4. **Try button method** - Some devices support button EDL

---

#### Samsung Odin Not Detected

**Symptoms:**
- Odin shows ID:COM grayed out
- Device not recognized

**Solutions:**
1. **Re-enter Download Mode** - Retry button combination
2. **Install Samsung drivers** - Download from Samsung
3. **Use original cable** - Samsung cables are important
4. **Try different USB port** - Use USB 2.0

---

#### Apple DFU Not Detected

**Symptoms:**
- iTunes doesn't detect DFU
- Device shows recovery mode instead

**Solutions:**
1. **Retry DFU entry** - Practice button timing
2. **Check screen** - DFU screen should be black
3. **Update iTunes** - Latest version required
4. **Try different cable** - Apple certified cable

---

### Error Codes

| Error | Meaning | Solution |
|-------|---------|----------|
| `Handshake failed` | Device didn't respond to handshake | Retry, check connections |
| `SLA bypass failed` | SLA authentication failed | Device may need auth file |
| `Connection failed` | COM port open failed | Check COM port number |
| `Timeout` | Device didn't respond in time | Retry, check device |
| `Invalid response` | Device sent unexpected data | Device may not be supported |

---

## ⚠️ Safety Guidelines

### Device Safety

**DO:**
- ✓ Ensure device has adequate battery (≥30%)
- ✓ Use good quality USB cables
- ✓ Follow instructions carefully
- ✓ Backup important data before testing
- ✓ Disconnect device properly after tests

**DON'T:**
- ✗ Test on device with critical data
- ✗ Interrupt tests once started
- ✗ Use damaged USB cables
- ✗ Test on device with low battery
- ✗ Force disconnect during operations

### Data Safety

**Warning:** Testing may result in data loss!

**Precautions:**
1. **Backup data** before any testing
2. **Remove SD card** if present
3. **Remove SIM card** if not needed
4. **Note IMEI** before NVRAM operations
5. **Document current state** for recovery

### Risk Levels

| Test | Risk Level | Notes |
|------|------------|-------|
| Device Detection | ✅ None | Read-only operation |
| Handshake | ✅ None | Protocol initialization |
| SLA/DAA Bypass | ⚠️ Low | May trigger security |
| Read Info | ✅ None | Read-only operation |
| Flash Operations | 🔴 High | Can brick device |

---

## 📊 Test Results Log

### Template

```markdown
## Test Session - [DATE]

**Device:** [Brand Model]  
**Chipset:** [Chipset Name]  
**Mode:** [BROM/EDL/Download/DFU]  
**VID:PID:** [XXXX:XXXX]  
**COM Port:** [COMx]

### Results

| Test | Status | Duration | Notes |
|------|--------|----------|-------|
| Detection | ✓ Pass | 150ms | Detected on COM3 |
| Handshake | ✓ Pass | 250ms | Success |
| SLA Bypass | ✓ Pass | 1200ms | Unlocked |
| DAA Bypass | ✓ Pass | 800ms | Success |
| Read Info | ✓ Pass | 100ms | HW: XX, SW: XX |

### Issues Encountered

None / [Describe issues]

### Conclusion

All tests passed successfully. Device is compatible with Axiom Flasher Tools.
```

---

## 📞 Support

### Resources

- **Documentation:** `/docs` folder
- **Issues:** GitHub Issues
- **Discussions:** GitHub Discussions

### Reporting Issues

When reporting test failures, include:

1. **Device Information:**
   - Brand, model, chipset
   - Android/iOS version
   - Security patch level

2. **Test Results:**
   - Full test output
   - Error messages
   - Screenshots

3. **System Information:**
   - Windows version
   - USB drivers installed
   - Axiom Tools version

4. **Steps Taken:**
   - How you entered boot mode
   - What you tried
   - What worked/didn't work

---

*Last updated: March 2026*  
*Version: 1.0*  
*Axiom Tools Team*
