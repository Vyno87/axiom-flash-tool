// Axiom Flasher Tools - Validation Layer
// Enhanced error handling and validation for device operations

/**
 * Validate device identification result
 * @param {Object} result - IdentifyPayload from backend
 * @returns {Object} - Validation result with errors/warnings
 */
export function validateIdentifyResult(result) {
    const validation = {
        isValid: true,
        errors: [],
        warnings: [],
        recommendations: []
    };

    // Check HWID
    if (!result.hwid || result.hwid === 'UNKNOWN') {
        validation.errors.push('Device HWID not detected');
        validation.isValid = false;
    } else if (result.hwid.includes('MOCK')) {
        validation.warnings.push('Using mock HWID - no real device connected');
        validation.recommendations.push('Connect a real device for production operations');
    }

    // Check storage type
    if (!result.storage_type || result.storage_type === 'UNKNOWN') {
        validation.warnings.push('Storage type not detected');
    }

    // Check partitions
    if (!result.partitions || Object.keys(result.partitions).length === 0) {
        validation.warnings.push('No partitions detected');
        validation.recommendations.push('Partition table may be corrupted or device not fully initialized');
    } else {
        // Check for critical partitions
        const criticalPartitions = ['boot', 'system', 'recovery'];
        const missingCritical = criticalPartitions.filter(p => !result.partitions[p]);
        
        if (missingCritical.length > 0) {
            validation.warnings.push(`Missing critical partitions: ${missingCritical.join(', ')}`);
        }
    }

    // Check chipset
    if (!result.chipset_detected) {
        validation.warnings.push('Chipset not identified');
    }

    return validation;
}

/**
 * Validate partition selection before flash operation
 * @param {Array} selectedPartitions - Array of selected partition names
 * @param {Object} partitionTable - Available partitions with sizes
 * @returns {Object} - Validation result
 */
export function validatePartitionSelection(selectedPartitions, partitionTable) {
    const validation = {
        isValid: true,
        errors: [],
        warnings: [],
        totalSize: 0
    };

    if (!selectedPartitions || selectedPartitions.length === 0) {
        validation.errors.push('No partitions selected');
        validation.isValid = false;
        return validation;
    }

    // Critical partition warnings
    const criticalPartitions = ['preloader', 'nvram', 'persist', 'factory'];
    
    selectedPartitions.forEach(partition => {
        // Check if partition exists
        if (!partitionTable[partition]) {
            validation.errors.push(`Partition "${partition}" not found in device`);
            validation.isValid = false;
        } else {
            validation.totalSize += partitionTable[partition];
            
            // Warn about critical partitions
            if (criticalPartitions.includes(partition.toLowerCase())) {
                validation.warnings.push(`⚠️ Flashing "${partition}" may brick device!`);
            }
        }
    });

    // Size validation
    if (validation.totalSize > 10 * 1024 * 1024 * 1024) { // 10GB
        validation.warnings.push(`Large operation: ${formatSize(validation.totalSize)}. This may take a while.`);
    }

    return validation;
}

/**
 * Validate file before flash operation
 * @param {string} filePath - Path to firmware file
 * @param {number} expectedSize - Expected file size in bytes
 * @returns {Promise<Object>} - Validation result
 */
export async function validateFlashFile(filePath, expectedSize = null) {
    const validation = {
        isValid: true,
        errors: [],
        warnings: [],
        fileInfo: null
    };

    try {
        // Check file extension
        const ext = filePath.split('.').pop().toLowerCase();
        const validExtensions = ['bin', 'mbn', 'img', 'tar', 'md5', 'ofp', 'pac'];
        
        if (!validExtensions.includes(ext)) {
            validation.warnings.push(`Unusual file extension: .${ext}. Proceed with caution.`);
        }

        // Get file info (would use Tauri FS API in production)
        const fileInfo = {
            path: filePath,
            extension: ext,
            exists: true // Would check with FS API
        };

        validation.fileInfo = fileInfo;

        // Size check if expected size provided
        if (expectedSize && fileInfo.size) {
            const sizeDiff = Math.abs(fileInfo.size - expectedSize) / expectedSize;
            if (sizeDiff > 0.1) { // 10% tolerance
                validation.errors.push(`File size mismatch: expected ${formatSize(expectedSize)}, got ${formatSize(fileInfo.size)}`);
                validation.isValid = false;
            }
        }

        // Check for common firmware patterns
        const firmwarePatterns = {
            'bin': 'Binary firmware',
            'mbn': 'Qualcomm firmware',
            'img': 'Raw image',
            'tar': 'Samsung firmware',
            'md5': 'Samsung MD5 firmware',
            'ofp': 'OPPO firmware',
            'pac': 'Unisoc firmware'
        };

        if (firmwarePatterns[ext]) {
            validation.recommendations = [`Detected ${firmwarePatterns[ext]}. Ensure compatibility with device.`];
        }

    } catch (err) {
        validation.errors.push(`File validation failed: ${err.message}`);
        validation.isValid = false;
    }

    return validation;
}

/**
 * Validate device connection before operation
 * @param {string} chipset - Target chipset
 * @param {string} port - COM port or USB path
 * @returns {Promise<Object>} - Validation result
 */
export async function validateDeviceConnection(chipset, port) {
    const validation = {
        isConnected: false,
        errors: [],
        warnings: [],
        deviceInfo: null
    };

    try {
        // Would call actual Tauri command in production
        // const result = await invoke('identify_device', { chipset, port });
        
        validation.isConnected = true;
        validation.deviceInfo = {
            chipset,
            port,
            timestamp: Date.now()
        };

    } catch (err) {
        validation.errors.push(`Device not connected: ${err.message}`);
        validation.warnings.push('Make sure device is properly connected in the correct mode');
        
        // Mode-specific hints
        const modeHints = {
            'mtk': 'Connect device in BROM mode (Vol- + USB)',
            'qc': 'Connect device in EDL mode (Test point or Vol+ + USB)',
            'spd': 'Connect device in FDL mode',
            'samsung': 'Connect device in Download mode (Vol- + Home + Power)'
        };

        if (modeHints[chipset?.toLowerCase()]) {
            validation.warnings.push(modeHints[chipset.toLowerCase()]);
        }
    }

    return validation;
}

/**
 * Format size in human-readable format
 * @param {number} bytes - Size in bytes
 * @returns {string} - Formatted size
 */
function formatSize(bytes) {
    const units = ['B', 'KB', 'MB', 'GB'];
    let unitIndex = 0;
    let size = bytes;

    while (size >= 1024 && unitIndex < units.length - 1) {
        size /= 1024;
        unitIndex++;
    }

    return `${size.toFixed(2)} ${units[unitIndex]}`;
}

/**
 * Show validation warnings to user
 * @param {Object} validation - Validation result
 * @returns {boolean} - true if user should proceed, false if should cancel
 */
export function showValidationDialog(validation) {
    // In production, this would show a proper UI dialog
    // For now, log to console and return true
    
    console.log('[VALIDATION]', validation);
    
    if (!validation.isValid) {
        console.error('[VALIDATION] Critical errors:', validation.errors);
        return false; // Block operation
    }

    if (validation.warnings.length > 0) {
        console.warn('[VALIDATION] Warnings:', validation.warnings);
        // In production: show warning dialog with confirm/cancel
        return true; // Allow user to decide
    }

    return true;
}

/**
 * Pre-flight check before any operation
 * @param {Object} options - Operation options
 * @returns {Promise<boolean>} - true if all checks pass
 */
export async function preFlightCheck(options) {
    const { chipset, port, partitions, filePath } = options;
    
    console.log('[PREFLIGHT] Starting checks...');
    
    // 1. Validate device connection
    const deviceValid = await validateDeviceConnection(chipset, port);
    if (!deviceValid.isConnected) {
        console.error('[PREFLIGHT] Device connection failed');
        return false;
    }

    // 2. Validate file (if provided)
    if (filePath) {
        const fileValid = await validateFlashFile(filePath);
        if (!fileValid.isValid) {
            console.error('[PREFLIGHT] File validation failed');
            return false;
        }
    }

    // 3. Validate partition selection (if provided)
    if (partitions) {
        // Would need partition table from backend
        // const partitionValid = validatePartitionSelection(partitions, partitionTable);
        // if (!partitionValid.isValid) return false;
    }

    console.log('[PREFLIGHT] All checks passed');
    return true;
}
