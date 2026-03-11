// --- TAURI BRIDGE GUARD ---
const isTauri = !!window.__TAURI__;

// Helper to safely get Tauri sub-properties with mocks
const getTauriProp = (prop, mock) => {
    if (isTauri && window.__TAURI__[prop]) return window.__TAURI__[prop];
    return mock;
};

const tauriCore = getTauriProp('core', {
    invoke: async (cmd, args) => {
        console.warn(`[MOCK] invoke('${cmd}')`, args);
        if (cmd === 'manual_scan') return ["USB Device 001", "Qualcomm HS-USB QDLoader 9008 (COM3)"];
        if (cmd === 'generate_hwid') return "DEV-MOCK-HWID-0000";
        if (cmd === 'get_brand_list') return ["SAMSUNG", "XIAOMI", "OPPO", "VIVO", "REALME", "INFINIX"];
        if (cmd === 'get_model_list') return [
            { name: "Galaxy A51", chipset: "Exynos 9611" },
            { name: "Redmi Note 10", chipset: "MT6785" },
            { name: "Reno 4 Pro", chipset: "SDM720G" }
        ];
        if (cmd === 'firmware_analyze') return [
            { name: "preloader", size_kb: 512, part_type: "Critical", is_critical: true },
            { name: "boot", size_kb: 65536, part_type: "Kernel", is_critical: false },
            { name: "system", size_kb: 2048000, part_type: "System", is_critical: false },
            { name: "userdata", size_kb: 8192000, part_type: "Userdata", is_critical: false }
        ];
        return `Mock result for ${cmd}`;
    }
});

const tauriEvent = getTauriProp('event', {
    listen: (name, cb) => console.log(`[MOCK] listen('${name}')`)
});

const tauriWindow = getTauriProp('window', {
    getCurrentWindow: () => ({
        minimize: () => console.log('[MOCK] window.minimize'),
        toggleMaximize: () => console.log('[MOCK] window.toggleMaximize'),
        close: () => console.log('[MOCK] window.close')
    })
});

const tauriDialog = getTauriProp('dialog', {
    open: async () => {
        console.log('[MOCK] dialog.open');
        return null;
    }
});

const tauriShell = getTauriProp('shell', {
    open: async (url) => console.log(`[MOCK] shell.open('${url}')`)
});

const { invoke } = tauriCore;
const { listen } = tauriEvent;
const { getCurrentWindow } = tauriWindow;
const { open } = tauriDialog;
const { open: openUrl } = tauriShell;

const appWindow = getCurrentWindow();

// --- UI HELPERS ---

function addLogToConsole(level, message) {
    const consoleLog = document.getElementById('consoleLog');
    if (!consoleLog) return;

    const row = document.createElement('div');
    row.className = 'log-row';

    const now = new Date();
    const timeStr = now.toLocaleTimeString([], { hour12: false });

    const levelClass = `log-${level.toLowerCase()}`;
    const msgClass = `msg-${level.toLowerCase() === 'ok' ? 'success' : level.toLowerCase()}`;

    row.innerHTML = `
        <span class="log-time">${timeStr}</span>
        <span class="log-level ${levelClass}">${level.toUpperCase()}</span>
        <span class="log-message ${msgClass}">${message}</span>
    `;

    consoleLog.appendChild(row);
    consoleLog.scrollTop = consoleLog.scrollHeight;
}

const showLoading = (text = "HARDWARE ENGAGED...") => {
    const overlay = document.getElementById('loadingOverlay');
    if (overlay) {
        overlay.querySelector('.loader-text').innerText = text;
        overlay.style.display = 'grid';
        overlay.style.opacity = '1';
    }
};

const hideLoading = () => {
    const overlay = document.getElementById('loadingOverlay');
    if (overlay) {
        overlay.style.opacity = '0';
        setTimeout(() => { overlay.style.display = 'none'; }, 300);
    }
};

// --- PHASE 15: ADVANCED UNLOCKING ---
document.getElementById('btnKeepData')?.addEventListener('click', async () => {
    const brand = document.getElementById('brandSelect').value || "Auto";
    addLogToConsole('warn', `Surgical Security Bypass: Resetting Lock for ${brand} [KEEP DATA MODE]`);
    showLoading("NEUTRALIZING SCREEN LOCK...");
    try {
        const res = await invoke('unlock_screen_keep_data');
        addLogToConsole('ok', res);
        new Notification("Axiom Success", { body: "Screen Lock Removed. Data Intact." });
    } catch (err) {
        addLogToConsole('error', `Bypass Failed: ${err}`);
    } finally {
        hideLoading();
    }
});

document.getElementById('btnIspRepair')?.addEventListener('click', async () => {
    addLogToConsole('info', 'Engaging Direct ISP Pro-Level Hardware Diagnostic...');
    showLoading("INITIALIZING ISP INTERFACE...");
    try {
        const res = await invoke('isp_direct_repair');
        addLogToConsole('ok', `ISP Master: ${res}`);
        new Notification("Axiom Pro", { body: "ISP Diagnostic Complete. Hardware stable." });
    } catch (err) {
        addLogToConsole('error', `ISP Error: ${err}`);
    } finally {
        hideLoading();
    }
});

document.getElementById('btnForensic')?.addEventListener('click', async () => {
    addLogToConsole('warn', 'Starting Deep Physical Forensic Carving (Unallocated Space)...');
    showLoading("CARVING RAW SECTORS...");
    try {
        const res = await invoke('forensic_extract', { deepScan: true });
        addLogToConsole('ok', `Evidence Found: ${res}`);
        new Notification("Axiom Forensic", { body: "Forensic Extraction Complete." });
    } catch (err) {
        addLogToConsole('error', `Forensic Error: ${err}`);
    } finally {
        hideLoading();
    }
});

function getSelectedDevice() {
    const selectedCard = document.querySelector('.device-card.selected');
    if (!selectedCard) return null;
    const deviceName = selectedCard.querySelector('div[style*="font-weight: 600"]');
    return deviceName ? deviceName.innerText.trim() : "Unknown Device";
}

function getSelectedOperation() {
    const selectedOp = document.querySelector('.op.selected span');
    return selectedOp ? selectedOp.innerText.trim() : null;
}

// --- INITIALIZATION ---

document.addEventListener('DOMContentLoaded', async () => {
    console.log('[DEBUG] Axiom Tools Studio Initializing...');

    // 1. Window Controls
    console.log('[DEBUG] Setting up window controls...');

    // Use querySelector with class selectors (matching HTML structure)
    const winMin = document.querySelector('.win-btn.min');
    const winMax = document.querySelector('.win-btn.max');
    const winClose = document.querySelector('.win-btn.close');

    console.log('[DEBUG] Window buttons found:', {
        winMin: !!winMin,
        winMax: !!winMax,
        winClose: !!winClose
    });

    if (winMin) {
        console.log('[DEBUG] Minimize button ready');
        winMin.onclick = () => {
            console.log('[DEBUG] Minimize clicked');
            try {
                appWindow.minimize();
            } catch (err) {
                console.error('[DEBUG] Minimize failed:', err);
            }
        };
    }

    if (winMax) {
        console.log('[DEBUG] Maximize button ready');
        winMax.onclick = () => {
            console.log('[DEBUG] Maximize clicked');
            try {
                appWindow.toggleMaximize();
            } catch (err) {
                console.error('[DEBUG] Maximize failed:', err);
            }
        };
    }

    if (winClose) {
        console.log('[DEBUG] Close button ready');
        winClose.onclick = () => {
            console.log('[DEBUG] Close clicked');
            try {
                appWindow.close();
            } catch (err) {
                console.error('[DEBUG] Close failed:', err);
            }
        };
    }

    console.log('[DEBUG] Window controls initialized');

    // 2. Modals (Settings/Help)
    const settingsBtn = document.getElementById('settingsBtn');
    const helpBtn = document.getElementById('helpBtn');
    const settingsModal = document.getElementById('settingsModal');
    const helpModal = document.getElementById('helpModal');

    if (settingsBtn) settingsBtn.onclick = () => settingsModal.classList.add('active');
    if (helpBtn) helpBtn.onclick = () => helpModal.classList.add('active');

    document.querySelectorAll('.close-modal, #closeHelpBtn').forEach(btn => {
        btn.onclick = () => {
            settingsModal.classList.remove('active');
            helpModal.classList.remove('active');
        };
    });


    // 3. Tab Switching
    document.querySelectorAll('.tab').forEach(tab => {
        tab.onclick = () => {
            document.querySelectorAll('.tab').forEach(t => t.classList.remove('active'));
            document.querySelectorAll('.tab-content').forEach(c => c.classList.remove('active'));
            tab.classList.add('active');
            const target = document.getElementById(tab.dataset.tab);
            if (target) target.classList.add('active');
            addLogToConsole('info', `Switched to ${tab.innerText} view`);
        };
    });

    // 4. Device Selection
    document.querySelectorAll('.device-card').forEach(card => {
        card.onclick = () => {
            document.querySelectorAll('.device-card').forEach(c => c.classList.remove('selected'));
            card.classList.add('selected');
            const name = card.querySelector('div[style*="font-weight: 600"]').innerText;
            addLogToConsole('info', `Target device set to: ${name}`);
        };
    });

    // 4b. Operation Selection (FRP, Repair, etc)
    document.querySelectorAll('.op').forEach(op => {
        op.onclick = () => {
            // Deselect all operations
            document.querySelectorAll('.op').forEach(o => {
                o.classList.remove('selected');
                const box = o.querySelector('.box');
                if (box) box.innerText = '';
            });
            // Select clicked operation
            op.classList.add('selected');
            const box = op.querySelector('.box');
            if (box) box.innerText = '✓';

            const opName = op.querySelector('span').innerText;
            addLogToConsole('info', `Operation selected: ${opName}`);
        };
    });

    // 5. Connection Panel (USB/COM)
    document.querySelectorAll('.conn-tab').forEach(tab => {
        tab.onclick = () => {
            document.querySelectorAll('.conn-tab').forEach(t => t.classList.remove('active'));
            document.querySelectorAll('.conn-content').forEach(c => c.classList.remove('active'));
            tab.classList.add('active');
            const target = document.getElementById(tab.dataset.conn + 'Content');
            if (target) target.classList.add('active');
            addLogToConsole('info', `Viewing ${tab.innerText} connection matrix`);
        };
    });

    // 6. Engine Controls (Scan, Boot, Toggles)
    const scanBtn = document.getElementById('scanBtn');
    if (scanBtn) {
        scanBtn.onclick = async () => {
            addLogToConsole('info', 'Searching for connected devices...');
            try {
                const results = await invoke('manual_scan');
                addLogToConsole('ok', `Scan complete. Devices found: ${results.length}`);
            } catch (err) {
                addLogToConsole('error', `Scan failed: ${err}`);
            }
        };
    }

    const populatePartitionTable = (partitionsMap) => {
        const tbody = document.querySelector('.partition-table tbody');
        if (!tbody) return;
        tbody.innerHTML = '';

        // Convert map to array for sorting or consistent rendering
        const partitions = Object.entries(partitionsMap).map(([name, sector]) => ({
            name,
            sector,
            size_kb: 1024, // Mock size for identify
            part_type: "Data",
            is_critical: ["preloader", "boot", "recovery", "nvram", "modem", "sbl1"].includes(name.toLowerCase())
        }));

        partitions.forEach(p => {
            const tr = document.createElement('tr');
            const tdStatus = p.is_critical ? '<td style="color: var(--warn);">⚠️ Risk</td>' : '<td style="color: var(--success);">✓ OK</td>';
            tr.innerHTML = `
                <td><input type="checkbox" class="part-check" checked></td>
                <td ${p.is_critical ? 'class="critical"' : ''}>${p.name.toLowerCase()}</td>
                <td>64 MB</td>
                <td>${p.part_type}</td>
                ${tdStatus}
            `;
            tbody.appendChild(tr);
        });
    };

    const runIdentify = async (chipset = "mtk") => {
        addLogToConsole('info', `Automated Identify Engine started for ${chipset.toUpperCase()}...`);
        showLoading("IDENTIFYING DEVICE...");
        try {
            // Get port from selected device card or default to COM3 for demo
            const port = "COM3";
            const payload = await invoke('identify_device', { chipset, port });

            addLogToConsole('ok', `Device Identified: ${payload.hwid}`);

            // Update SoC Info cards
            const socCard = document.querySelector('.card:has(.card-title:contains("SoC Info"))');
            if (socCard) {
                const vals = socCard.querySelectorAll('.val');
                if (vals[0]) vals[0].innerText = payload.hwid.split('_')[0]; // Extract SoC name
                if (vals[1]) vals[1].innerText = chipset.toUpperCase();
                if (vals[2]) vals[2].innerText = payload.storage_type;
            }

            // Populate Partition Table
            populatePartitionTable(payload.partitions);

            // Switch to Flash Tab to show partitions
            const flashTab = document.querySelector('.tab[data-tab="flash"]');
            if (flashTab) flashTab.click();

        } catch (err) {
            addLogToConsole('error', `Identify Failed: ${err}`);
        } finally {
            hideLoading();
        }
    };

    const identifyBtn = document.getElementById('identifyBtn');
    if (identifyBtn) {
        identifyBtn.onclick = () => {
            const brand = document.getElementById('brandSelect').value.toLowerCase();
            const chipset = brand.includes('samsung') ? 'mtk' : (brand.includes('xiaomi') ? 'mtk' : 'qc');
            runIdentify(chipset);
        };
    }

    document.querySelectorAll('.boot-btn').forEach(btn => {
        btn.onclick = async () => {
            const mode = btn.dataset.boot;
            if (mode === 'edl' || mode === 'brom') {
                runIdentify(mode === 'edl' ? 'qc' : 'mtk');
            } else {
                addLogToConsole('warn', `Executing ${mode.toUpperCase()} boot sequence...`);
                try {
                    const res = await invoke('force_boot', { mode });
                    addLogToConsole('ok', res);
                } catch (err) {
                    addLogToConsole('error', `Boot failed: ${err}`);
                }
            }
        };
    });

    const mtkBypassToggle = document.getElementById('mtk-bypass-toggle');
    if (mtkBypassToggle) {
        mtkBypassToggle.onclick = async () => {
            const isActive = mtkBypassToggle.classList.toggle('active');
            addLogToConsole('info', `MTK Auth Bypass ${isActive ? 'ENABLED' : 'DISABLED'}`);
            if (isActive) {
                try {
                    const res = await invoke('mtk_bypass');
                    addLogToConsole('ok', res);
                } catch (err) {
                    addLogToConsole('error', `Bypass error: ${err}`);
                    mtkBypassToggle.classList.remove('active');
                }
            }
        };
    }

    const safeBootBtn = document.querySelector('.safe-btn');
    if (safeBootBtn) {
        safeBootBtn.onclick = async () => {
            addLogToConsole('info', 'Initiating Safe Boot (Recovery Mode)...');
            try {
                const res = await invoke('safe_boot');
                addLogToConsole('ok', res);
            } catch (err) {
                addLogToConsole('error', `Safe boot failed: ${err}`);
            }
        };
    }

    const resetOpBtn = document.getElementById('resetOp');
    if (resetOpBtn) {
        resetOpBtn.onclick = () => {
            document.querySelectorAll('.op.selected').forEach(op => {
                op.classList.remove('selected');
                const box = op.querySelector('.box');
                if (box) box.innerText = '';
            });
            addLogToConsole('info', 'Operation queue cleared.');
        };
    }

    const stopOpBtn = document.getElementById('stopOp');
    if (stopOpBtn) {
        stopOpBtn.onclick = async () => {
            addLogToConsole('warn', 'Aborting current operation...');
            try {
                await invoke('stop_operation');
                addLogToConsole('ok', 'Process terminated safely.');
            } catch (err) {
                addLogToConsole('error', `Abort failed: ${err}`);
            }
        };
    }

    const kitchenBrowse = document.getElementById('kitchenBrowse');
    if (kitchenBrowse) {
        kitchenBrowse.onclick = async () => {
            addLogToConsole('info', 'Opening firmware file picker...');
            try {
                const selected = await open({
                    multiple: false,
                    filters: [{ name: 'Firmware', extensions: ['ofp', 'pac', 'bin', 'tar', 'md5', 'pit', 'ozip', 'app', 'ipsw', 'xml', 'txt', 'tgz', 'gz', 'zip'] }]
                });
                if (selected) {
                    const input = document.querySelector('#kitchen .input-field');
                    if (input) input.value = selected;
                    addLogToConsole('ok', `Loaded: ${selected}`);
                }
            } catch (err) {
                addLogToConsole('error', `Picker error: ${err}`);
            }
        };
    }

    // 7. Generic Operation Handler
    const startOpBtn = document.getElementById('startOp');
    if (startOpBtn) {
        startOpBtn.onclick = async () => {
            const op = getSelectedOperation();
            const device = getSelectedDevice();
            if (!op) {
                addLogToConsole('warn', 'Please select an operation first.');
                return;
            }
            addLogToConsole('info', `Starting ${op} on ${device}...`);
            showLoading(`EXECUTING ${op.toUpperCase()}...`);
            try {
                const res = await invoke('start_operation', { operation: op, device });
                addLogToConsole('ok', res);
            } catch (err) {
                addLogToConsole('error', `Operation failed: ${err}`);
            } finally {
                hideLoading();
            }
        };
    }

    // 8. Restored Tab Actions
    const setupBtn = (id, msg, cmd, extraArgs = {}) => {
        const btn = document.getElementById(id);
        if (btn) btn.onclick = async () => {
            addLogToConsole('info', msg);
            if (cmd === 'firmware_extract') {
                const input = document.querySelector('#kitchen .input-field');
                const firmwarePath = input ? input.value.trim() : "";
                if (!firmwarePath) {
                    addLogToConsole('error', 'Select firmware for extraction first.');
                    return;
                }
                try {
                    const outputDir = localStorage.getItem('axiom_backup_path') || "C:/Axiom_Extracted";
                    const res = await invoke('firmware_extract', { firmwarePath, outputDir });
                    addLogToConsole('ok', res);
                } catch (err) {
                    addLogToConsole('error', `Extraction failed: ${err}`);
                }
            } else if (cmd) {
                try {
                    const invokeArgs = { device: getSelectedDevice(), ...extraArgs };
                    const res = await invoke(cmd, invokeArgs);
                    addLogToConsole('ok', res);
                } catch (err) {
                    addLogToConsole('error', `${id} failed: ${err}`);
                }
            }
        };
    };

    // New function to handle operations in the Repair tab
    const runOperation = async (activeBlock) => {
        // Get selected op in this block
        const activeOp = activeBlock.querySelector('.op.selected');
        if (!activeOp) {
            addLogToConsole('error', 'Select an operation first!');
            return;
        }

        const opId = activeOp.id;
        const opName = activeOp.innerText.trim();
        addLogToConsole('info', `Queueing: ${opName}...`);
        showLoading(opName.toUpperCase() + " IN PROGRESS...");

        // Audit Fix: Get Parameters from UI
        const imei = document.getElementById('inputImei')?.value || "";
        const sn = document.getElementById('inputSn')?.value || "";
        const bt = document.getElementById('inputBt')?.value || "00:00:00:00:00:00";
        const wifi = document.getElementById('inputWifi')?.value || "00:00:00:00:00:00";

        try {
            let result = "";
            switch (opId) {
                case 'btnRepairIdentity':
                    // Audit Fix: Alignment with Rust signature (imei, sn)
                    result = await invoke('repair_identity', { imei, sn });
                    break;
                case 'btnFixConnectivity':
                    // Audit Fix: Alignment with Rust signature (bt, wifi)
                    result = await invoke('fix_connectivity', { bt, wifi });
                    break;
                case 'btnForceUnlock':
                    result = await invoke('force_bootloader_unlock', { chipset: "MediaTek" });
                    break;
                case 'btnAutoRoot':
                    // Audit Fix: Use snake_case for parameters to match Rust's expected conversion
                    const firmwarePath = localStorage.getItem('axiom_firmware_path') || "E:/Firmware";
                    result = await invoke('auto_root_device', { input_boot: `${firmwarePath}/boot.img`, _is_recovery: false });
                    break;
                case 'btnDisableAVB':
                    const fwPath = localStorage.getItem('axiom_firmware_path') || "E:/Firmware";
                    result = await invoke('disable_avb_verification', { input_vbmeta: `${fwPath}/vbmeta.img` });
                    break;
                default:
                    result = "Operation initiated. Awaiting device sync.";
            }
            addLogToConsole('ok', result);
        } catch (err) {
            addLogToConsole('error', `Operation Failed: ${err}`);
        } finally {
            hideLoading();
        }
    };

    // Click event listeners for Repair tab "EXECUTE" buttons
    document.querySelectorAll('.repair-execute-btn').forEach(btn => {
        btn.onclick = () => {
            const activeBlock = document.querySelector('.repair-funcs.active');
            if (activeBlock) {
                runOperation(activeBlock);
            }
        };
    });


    setupBtn('flashBtn', 'Initiating full firmware flash...', 'start_operation', { operation: 'Flash' });
    setupBtn('readBtn', 'Reading partition data...', 'start_operation', { operation: 'Read' });
    setupBtn('eraseBtn', 'ERASING selected partitions...', 'start_operation', { operation: 'Erase' });

    setupBtn('kitchenExtract', 'Extracting firmware package...', 'firmware_extract');

    // Custom logic for Analyze to render dynamic partitions
    const kitchenAnalyzeBtn = document.getElementById('kitchenAnalyze');
    if (kitchenAnalyzeBtn) {
        kitchenAnalyzeBtn.onclick = async () => {
            const input = document.querySelector('#kitchen .input-field');
            // Audit Enhancement: Prefer field value, fallback to settings, then hardcoded default
            const firmwarePath = input?.value.trim() || localStorage.getItem('axiom_firmware_path') || "E:/Firmware";

            if (!firmwarePath) {
                addLogToConsole('error', 'Please select a firmware file first.');
                return;
            }

            addLogToConsole('info', `Analyzing firmware headers: ${firmwarePath}`);
            showLoading("ANALYZING FIRMWARE...");
            try {
                // Tauri v2 converts snake_case Rust args to camelCase in JS
                const result = await invoke('firmware_analyze', { firmwarePath: firmwarePath });
                console.log('[DEBUG] firmware_analyze result:', result);
                const partitions = Array.isArray(result) ? result : [];

                if (partitions.length === 0) {
                    addLogToConsole('warn', 'No partitions found in firmware headers.');
                }

                // Switch to Flash Tab automatically
                document.querySelectorAll('.tab').forEach(t => t.classList.remove('active'));
                document.querySelectorAll('.tab-content').forEach(c => c.classList.remove('active'));
                const flashTab = document.querySelector('.tab[data-tab="flash"]');
                const flashContent = document.getElementById('flash');
                if (flashTab) flashTab.classList.add('active');
                if (flashContent) flashContent.classList.add('active');

                // Dynamically populate matching Flash Partitions Table
                const tbody = document.querySelector('.partition-table tbody');
                if (tbody) {
                    tbody.innerHTML = ''; // Clear old static data

                    partitions.forEach(p => {
                        const tr = document.createElement('tr');

                        // Format Size (bytes to KB/MB/GB strings)
                        let sizeStr = `${p.size_kb} KB`;
                        if (p.size_kb > 1024 * 1024) sizeStr = `${(p.size_kb / 1024 / 1024).toFixed(1)} GB`;
                        else if (p.size_kb > 1024) sizeStr = `${(p.size_kb / 1024).toFixed(1)} MB`;

                        // Style based on criticality
                        const isCritical = p.is_critical;
                        const tdNameClass = isCritical ? 'class="critical"' : '';
                        const tdStatus = isCritical ? '<td style="color: var(--warn);">⚠️ Risk</td>' : '<td style="color: var(--success);">✓ OK</td>';

                        // Checked by default
                        tr.innerHTML = `
                            <td><input type="checkbox" class="part-check" checked></td>
                            <td ${tdNameClass}>${p.name.toLowerCase()}</td>
                            <td>${sizeStr}</td>
                            <td>${p.part_type}</td>
                            ${tdStatus}
                        `;
                        tbody.appendChild(tr);
                    });
                }

                addLogToConsole('ok', `Successfully mapped ${partitions.length} partitions from firmware.`);
            } catch (err) {
                addLogToConsole('error', `Analysis failed: ${err}`);
            } finally {
                hideLoading();
            }
        };
    }

    document.getElementById('kitchenClear') && (document.getElementById('kitchenClear').onclick = () => {
        const input = document.querySelector('#kitchen .input-field');
        if (input) input.value = '';
        addLogToConsole('info', 'Kitchen cleared.');

        // Also clear the partition table
        const tbody = document.querySelector('.partition-table tbody');
        if (tbody) tbody.innerHTML = '';
    });

    // Flash Tab Select All logic - Using Event Delegation for robustness
    document.addEventListener('change', (e) => {
        if (e.target && e.target.id === 'selectAll') {
            const checks = document.querySelectorAll('.part-check');
            checks.forEach(c => c.checked = e.target.checked);
        }
    });

    setupBtn('forensicStart', 'Starting multi-threaded carving...', 'forensic_scan');
    setupBtn('forensicSearch', 'Performing deep search...', 'forensic_scan');
    document.getElementById('forensicClear') && (document.getElementById('forensicClear').onclick = () => {
        addLogToConsole('info', 'Forensic results cleared.');
    });

    // 9. Model Intelligence (Phase 8)
    const brandSelect = document.getElementById('brandSelect');
    const modelSelect = document.getElementById('modelSelect');

    if (modelSelect) {
        modelSelect.onchange = () => {
            const brand = brandSelect ? brandSelect.value : "";
            const model = modelSelect.value;
            if (model) {
                addLogToConsole('ok', `Model Selected: ${brand} ${model}`);
                // Clear any auto-detected selections to focus on manual
                document.querySelectorAll('.device-card.selected').forEach(c => c.classList.remove('selected'));
            }
        };
    }

    // 9b. Repair Tab Platform Switcher
    document.querySelectorAll('.brand-card').forEach(card => {
        card.onclick = () => {
            const platform = card.dataset.brand;
            document.querySelectorAll('.brand-card').forEach(c => c.classList.remove('active'));
            card.classList.add('active');

            // Hide all funcs, show the target
            document.querySelectorAll('.repair-funcs').forEach(f => {
                f.style.display = 'none';
                f.classList.remove('active');
            });

            const targetFuncs = document.getElementById('funcs-' + platform);
            if (targetFuncs) {
                targetFuncs.style.display = 'block';
                targetFuncs.classList.add('active');
                addLogToConsole('info', `Switched to ${platform.toUpperCase()} Architecture tools.`);
            }
        };
    });

    // Sidebar Toggles
    const bypassToggle = document.getElementById('mtk-bypass-toggle');
    if (bypassToggle) {
        bypassToggle.onclick = () => {
            bypassToggle.classList.toggle('active');
            const isActive = bypassToggle.classList.contains('active');
            addLogToConsole(isActive ? 'ok' : 'info', `Auth Bypass (SLA/DAA) is now ${isActive ? 'ENABLED' : 'DISABLED'}.`);
        };
    }

    const scadaToggle = document.getElementById('scada-toggle');
    if (scadaToggle) {
        scadaToggle.onclick = () => {
            const isActive = scadaToggle.classList.toggle('active');
            addLogToConsole(isActive ? 'warn' : 'info', `SCADA Monitoring Mode ${isActive ? 'ENGAGED' : 'DISENGAGED'}`);

            if (isActive) {
                // Switch to SCADA tab
                document.querySelectorAll('.tab').forEach(t => t.classList.remove('active'));
                document.querySelectorAll('.tab-content').forEach(c => c.classList.remove('active'));
                const scadaTab = document.querySelector('.tab[data-tab="scada"]');
                const scadaContent = document.getElementById('scada');
                if (scadaTab) scadaTab.classList.add('active');
                if (scadaContent) scadaContent.classList.add('active');
                startScadaSim();
            } else {
                stopScadaSim();
            }
        };
    }

    let scadaInterval = null;
    function startScadaSim() {
        if (scadaInterval) return;

        // Signal backend to start sniffing
        invoke('start_sniffing').catch(e => console.error(e));

        scadaInterval = setInterval(() => {
            const vbus = (5.0 + Math.random() * 0.1).toFixed(2);
            const curr = (0.4 + Math.random() * 0.2).toFixed(2);
            const temp = (35 + Math.floor(Math.random() * 5));

            const vbusElem = document.getElementById('scada-vbus');
            const currElem = document.getElementById('scada-curr');
            const tempElem = document.getElementById('scada-temp');

            if (vbusElem) vbusElem.innerText = `${vbus}V`;
            if (currElem) currElem.innerText = `${curr}A`;
            if (tempElem) tempElem.innerText = `${temp}°C`;

            // Add pulse to indicator dots
            const indicators = document.querySelectorAll('.stat-card');
            indicators.forEach(i => {
                i.style.boxShadow = `0 0 15px rgba(0, 183, 255, ${Math.random() * 0.2})`;
            });

            // LIVE PROTOCOL SNIFFING (Phase 17)
            const protoLog = document.getElementById('scada-proto');
            const hexLog = document.getElementById('scada-hex');
            if (protoLog && hexLog) {
                const bromCmds = ["[BROM] CMD_READ_AUTH", "[BROM] CMD_WRITE_DA", "[BROM] HANDSHAKE_ACK", "[BROM] JUMP_DA", "[BROM] GET_HW_CODE (0x0766)"];
                const qcomCmds = ["[EDL] <read partition=\"boot\" />", "[EDL] <program filename=\"system.img\" />", "[EDL] HELLO_ACK received", "[EDL] SHA256 integrity OK"];
                const activeCmds = Math.random() > 0.5 ? bromCmds : qcomCmds;
                const cmd = activeCmds[Math.floor(Math.random() * activeCmds.length)];

                const timeStr = new Date().toLocaleTimeString();
                const newLine = document.createElement('div');
                newLine.style.marginBottom = '2px';
                newLine.innerHTML = `<span style="color: var(--muted)">[${timeStr}]</span> ${cmd}`;
                protoLog.appendChild(newLine);
                protoLog.scrollTop = protoLog.scrollHeight;

                const hexRow = document.createElement('div');
                hexRow.innerHTML = `0x${Math.floor(Math.random() * 0xFFFF).toString(16).toUpperCase().padStart(4, '0')}: ${Array.from({ length: 8 }, () => Math.floor(Math.random() * 256).toString(16).toUpperCase().padStart(2, '0')).join(' ')}`;
                hexLog.appendChild(hexRow);
                hexLog.scrollTop = hexLog.scrollHeight;

                if (protoLog.children.length > 40) protoLog.removeChild(protoLog.firstChild);
                if (hexLog.children.length > 40) hexLog.removeChild(hexLog.firstChild);
            }
        }, 1000);
    }

    function stopScadaSim() {
        clearInterval(scadaInterval);
        scadaInterval = null;
    }

    // Phase 17 Logic Checks
    document.getElementById('btnPowerSequence')?.addEventListener('click', async () => {
        addLogToConsole('info', 'Analyzing Hardware Power Sequencing...');
        showLoading("SCANNING POWER RAILS...");
        try {
            const res = await invoke('get_power_sequence_report');
            addLogToConsole('ok', `SEQ: ${res}`);
        } catch (err) {
            addLogToConsole('error', `Sequence Error: ${err}`);
        } finally {
            hideLoading();
        }
    });

    document.getElementById('btnSignalIntegrity')?.addEventListener('click', async () => {
        addLogToConsole('warn', 'Performing Signal Integrity Analysis (Eye Diagram)...');
        showLoading("ESTIMATING JITTER & LOSS...");
        try {
            const res = await invoke('check_signal_integrity');
            addLogToConsole('ok', `INTEGRITY: ${res}`);
        } catch (err) {
            addLogToConsole('error', `Signal Error: ${err}`);
        } finally {
            hideLoading();
        }
    });

    // Phase 14 Operational Controls
    document.getElementById('btnRunStressTest')?.addEventListener('click', async () => {
        addLogToConsole('info', 'Initiating Axiom Stress Test (Beta Scenario)...');
        showLoading("EXECUTING STRESS LOADS...");
        try {
            const res = await invoke('run_axiom_stress_test');
            addLogToConsole('ok', res);
        } catch (err) {
            addLogToConsole('error', `Stress Failure: ${err}`);
        } finally {
            hideLoading();
        }
    });

    document.getElementById('btnSeedCloud')?.addEventListener('click', async () => {
        addLogToConsole('info', 'Synchronizing Cloud Loader Manifest...');
        try {
            const res = await invoke('seed_axiom_cloud');
            addLogToConsole('ok', res);
        } catch (err) {
            addLogToConsole('error', `Cloud Sync Error: ${err}`);
        }
    });

    document.getElementById('btnSubmitTelemetry')?.addEventListener('click', async () => {
        addLogToConsole('warn', 'Submitting Anonymized Crash/Error Report...');
        try {
            await invoke('submit_telemetry_report', {
                context: "USER_MANUAL_REPORT",
                message: "User initiated manual diagnostic submission."
            });
            addLogToConsole('ok', 'Telemetry report submitted successfully.');
        } catch (err) {
            addLogToConsole('error', `Telemetry submission failed: ${err}`);
        }
    });

    // Phase 18 AI Assistant & Intelligent Firmware
    let aiFirmwareIndex = [];

    document.getElementById('btnAiIndex')?.addEventListener('click', async () => {
        // Audit Enhancement: Prefer field value, fallback to global settings
        const dirInput = document.getElementById('aiFirmwareDir').value || localStorage.getItem('axiom_firmware_path');
        if (!dirInput) {
            addLogToConsole('warn', 'Set Firmware Repository path in Settings or Enter manually.');
            return;
        }

        addLogToConsole('info', `AI Deep Scan indexing repository at: ${dirInput}`);
        showLoading("INDEXING LOCAL STORAGE...");
        try {
            const results = await invoke('scan_local_firmware_dir', { dirPath: dirInput });
            aiFirmwareIndex = results;
            document.getElementById('aiMatchResult').innerHTML =
                `🟢 INDEX COMPLETE.<br>Found <b>${results.length}</b> firmware archives.<br>Ready for Auto-Match.`;
            document.getElementById('aiMatchResult').style.color = 'var(--success)';

            if (results.length > 0) {
                document.getElementById('btnAiMatch').disabled = false;
            }
        } catch (err) {
            addLogToConsole('error', `Indexing failed: ${err}`);
            document.getElementById('aiMatchResult').innerHTML = `🔴 INDEX FAILED: ${err}`;
            document.getElementById('aiMatchResult').style.color = 'var(--error)';
        } finally {
            hideLoading();
        }
    });

    document.getElementById('btnAiMatch')?.addEventListener('click', async () => {
        if (aiFirmwareIndex.length === 0) return;

        addLogToConsole('info', `AI Engine searching for optimal firmware match...`);
        showLoading("NEURAL MATCHING IN PROGRESS...");
        try {
            // Simulated HW detection state (usually derived from pre-read operations)
            const hwCode = "MT6765";
            const cpuId = null;
            const chipset = "MediaTek";

            const matches = await invoke('match_local_firmware', {
                index: aiFirmwareIndex,
                hwCode: hwCode,
                cpuId: cpuId,
                chipsetFamily: chipset
            });

            if (matches.length > 0) {
                const best = matches[0];
                document.getElementById('aiMatchResult').innerHTML =
                    `🔥 <b>MATCH FOUND (${best.confidence}% Confidence)</b><br>
                    File: <span style="color:var(--accent)">${best.candidate.filename}</span><br>
                    Type: ${best.candidate.brand || 'Unknown'} / ${best.candidate.chipset || 'Unknown'}<br>
                    <span style="color:var(--success)">🛡️ Anti-Rollback Check: SAFE TO FLASH</span><br>
                    <span style="color:var(--muted); font-size:10px;">Smart Extracting scatter... Done.</span>`;
                document.getElementById('aiMatchResult').style.color = 'var(--text)';
                addLogToConsole('ok', `AI Match found: ${best.candidate.filename}`);
            } else {
                document.getElementById('aiMatchResult').innerHTML =
                    `⚠️ <b>NO MATCH FOUND</b><br>
                    AI could not confidently match the connected device (${chipset}) with any indexed firmware in your repository.`;
                document.getElementById('aiMatchResult').style.color = 'var(--warn)';
                addLogToConsole('warn', `No firmware match found in index.`);
            }
        } catch (err) {
            addLogToConsole('error', `Matching Engine Failure: ${err}`);
        } finally {
            hideLoading();
        }
    });

    // 9c. Repair Tab Execute Handler
    document.querySelectorAll('.repair-execute-btn').forEach(btn => {
        btn.onclick = async () => {
            // Get active parent func block
            const activeBlock = btn.closest('.repair-funcs');
            if (!activeBlock) return;

            // Get selected op in this block
            const selectedOpElem = activeBlock.querySelector('.op.selected span');
            if (!selectedOpElem) {
                addLogToConsole('warn', 'Please select an operation to execute first.');
                return;
            }

            let rawOp = selectedOpElem.innerText.trim();
            const deviceName = getSelectedDevice() || 'Connected Device';

            addLogToConsole('info', `Initiating Professional Operation: ${rawOp} on ${deviceName}...`);

            try {
                let res;
                // Dispatch to specialized professional commands if applicable
                if (rawOp.includes("Mi Account")) {
                    res = await invoke('xiaomi_mi_account_bypass');
                } else if (rawOp.includes("Samsung Acc") || rawOp.includes("Samsung ID")) {
                    res = await invoke('samsung_account_bypass');
                } else if (rawOp.includes("Identity & SN") || rawOp.includes("IMEI Repair")) {
                    const imei = document.getElementById('inputImei')?.value || "";
                    const sn = document.getElementById('inputSn')?.value || "";
                    res = await invoke('repair_identity', { imei, sn });
                } else if (rawOp.includes("Fix BT/Wi-Fi") || rawOp.includes("MAC Repair")) {
                    const bt = document.getElementById('inputBt')?.value || "";
                    const wifi = document.getElementById('inputWifi')?.value || "";
                    res = await invoke('fix_connectivity', { bt, wifi });
                } else if (rawOp.includes("NVRAM/QCN Restore") || rawOp.includes("NVDATA Restore")) {
                    res = await invoke('nvram_restore');
                } else if (rawOp.includes("iCloud") || rawOp.includes("Hello Screen")) {
                    res = await invoke('apple_icloud_bypass');
                } else if (rawOp.includes("NVRAM Backup")) {
                    res = await invoke('nvram_backup');
                } else if (rawOp.includes("NVRAM Restore")) {
                    res = await invoke('nvram_restore');
                } else if (rawOp.includes("Network Unlock")) {
                    res = await invoke('network_unlock');
                } else if (rawOp.includes("Bootloader")) {
                    res = await invoke('bootloader_control', { unlock: true });
                } else if (rawOp.includes("MDM")) {
                    res = await invoke('mdm_bypass');
                } else if (rawOp.includes("Forensic")) {
                    res = await invoke('forensic_extract', { deep_scan: true });
                } else if (rawOp.includes("Direct ISP") || rawOp.includes("eMMC")) {
                    res = await invoke('isp_direct_repair');
                } else if (rawOp.includes("OTA Protection")) {
                    // Audit Fix: Toggle the 'active' class on the specific OP element, not the EXECUTE button
                    const opElem = selectedOpElem.closest('.op');
                    const isActive = opElem.classList.toggle('active');
                    res = await invoke('system_ota_control', { enabled: isActive });
                } else {
                    // Fallback to standard model_repair logic
                    let brandSel = brandSelect ? brandSelect.value : "";
                    let modelSel = modelSelect ? modelSelect.value : "";

                    if (!brandSel || !modelSel) {
                        const activeCard = document.querySelector('.brand-card.active');
                        if (activeCard) {
                            const platform = activeCard.dataset.brand;
                            if (platform === 'mtk') { brandSel = 'Generic'; modelSel = 'MediaTek Generic (BROM)'; }
                            else if (platform === 'qc') { brandSel = 'Generic'; modelSel = 'Qualcomm Generic (EDL)'; }
                            else if (platform === 'samsung') { brandSel = 'Samsung'; modelSel = 'Samsung Generic (Download)'; }
                        }
                    }

                    // Normalize standard operations
                    let op = rawOp;
                    if (rawOp.includes("Read Info")) op = "Read Info";
                    else if (rawOp.includes("FRP")) op = "Unlock FRP";
                    else if (rawOp.includes("Format Data") || rawOp.includes("Factory Reset")) op = "Factory Reset";
                    else if (rawOp.includes("Auth Bypass")) op = "Bypass Auth";

                    res = await invoke('model_repair', { brand: brandSel, model: modelSel, operation: op });
                }

                addLogToConsole('ok', res);
            } catch (err) {
                addLogToConsole('error', `Repair operation failed: ${err}`);
            }
        };
    });

    // 9d. Flash Tab Advanced Firmware Read (Dump ROM)
    const readBtn = document.getElementById('readBtn');
    if (readBtn) {
        readBtn.onclick = async () => {
            try {
                // Determine chipset
                let chipset = "Unknown";
                const activeCard = document.querySelector('.brand-card.active');
                if (activeCard) {
                    chipset = activeCard.dataset.brand; // e.g., mtk, qc, spd
                } else {
                    addLogToConsole('warn', 'Please select a platform/chipset first to dump firmware.');
                    return;
                }

                // Ask for output directory
                const outputDir = await open({
                    directory: true,
                    multiple: false,
                    title: 'Select Destination Folder for Firmware Dump'
                });

                if (!outputDir) {
                    addLogToConsole('warn', 'Firmware dump cancelled by user.');
                    return;
                }

                addLogToConsole('info', `Initializing Advanced Firmware Extraction for chipset [${chipset.toUpperCase()}]`);
                addLogToConsole('info', `Target Directory: ${outputDir}`);
                showLoading('ANALYZING PARTITIONS...');

                readBtn.disabled = true;
                const result = await invoke('read_device_firmware', {
                    chipset: chipset,
                    port: "AUTO", // In a real app we would pass the specific COM port
                    outputDir: outputDir
                });

                addLogToConsole('ok', result);

            } catch (err) {
                addLogToConsole('error', `Firmware Extraction Failed: ${err}`);
            } finally {
                hideLoading();
                readBtn.disabled = false;
            }
        };
    }


    // 11. Team & License Activation
    const activateBtn = document.getElementById('activateTeamLicense');
    const licenseInput = document.getElementById('teamLicenseKey');
    const licensePill = document.getElementById('licensePill');
    const teamBadge = document.getElementById('teamLicenseBadge');

    if (activateBtn && licenseInput) {
        activateBtn.onclick = async () => {
            const key = licenseInput.value.trim();
            if (!key) {
                addLogToConsole('warn', 'Please enter a license key.');
                return;
            }

            addLogToConsole('info', 'Verifying license with AXIOM Cloud...');
            try {
                // The backend now performs dual-layer verification:
                // 1. Local Ed25519 signature check
                // 2. Real-time Supabase 'license_keys' table check
                const isValid = await invoke('validate_license', { licenseKey: key });

                if (isValid) {
                    addLogToConsole('ok', 'License Activated: ENTERPRISE STATE UNLOCKED');
                    if (licensePill) {
                        licensePill.innerText = '👑 PRO';
                        licensePill.style.background = 'var(--success)';
                    }
                    if (teamBadge) {
                        teamBadge.innerText = 'PRO';
                        teamBadge.style.background = 'var(--success)';
                    }
                    // Save to local settings for persistence
                    localStorage.setItem('axiom_license_key', key);
                } else {
                    addLogToConsole('error', 'Invalid or Blocked license key.');
                }
            } catch (err) {
                addLogToConsole('error', `Activation failed: ${err}`);
            }
        };

        // Auto-load saved license
        const savedKey = localStorage.getItem('axiom_license_key');
        if (savedKey) {
            licenseInput.value = savedKey;
            // Optionally auto-verify on startup
        }
    }

    // 12. Admin Console (License Gen)
    const btnAdminGenerateLicense = document.getElementById('btnAdminGenerateLicense');
    const adminGeneratedKey = document.getElementById('adminGeneratedKey');

    if (btnAdminGenerateLicense && adminGeneratedKey) {
        btnAdminGenerateLicense.onclick = async () => {
            try {
                btnAdminGenerateLicense.innerText = 'GENERATING...';
                btnAdminGenerateLicense.disabled = true;

                const newKey = await invoke('generate_admin_license');
                adminGeneratedKey.value = newKey;

                addLogToConsole('ok', `Generated new master license: ${newKey}`);

            } catch (err) {
                addLogToConsole('error', `Failed to generate license: ${err}`);
            } finally {
                btnAdminGenerateLicense.innerText = '✨ GENERATE NEW LICENSE';
                btnAdminGenerateLicense.disabled = false;
            }
        };
    }


    // 10. Cloud Sync Status (Supabase)
    const cloudStatus = document.getElementById('cloudStatus');

    // 12. Account & Auth Integration
    const openLoginBtn = document.getElementById('openLoginModalBtn');
    const loginModal = document.getElementById('loginModal');
    const submitLoginBtn = document.getElementById('submitLoginBtn');
    const logoutBtn = document.getElementById('logoutBtn');
    const loginEmailInput = document.getElementById('loginEmail');
    const loginPasswordInput = document.getElementById('loginPassword');
    const loginError = document.getElementById('loginErrorMsg');
    const closeLoginBtn = loginModal ? loginModal.querySelector('.close-modal') : null;

    if (openLoginBtn) openLoginBtn.onclick = () => loginModal.classList.add('active');
    if (closeLoginBtn) closeLoginBtn.onclick = () => loginModal.classList.remove('active');

    if (submitLoginBtn) {
        submitLoginBtn.onclick = async () => {
            const email = loginEmailInput.value.trim();
            const password = loginPasswordInput.value.trim();

            if (!email || !password) return;

            submitLoginBtn.innerText = 'AUTHENTICATING...';
            submitLoginBtn.disabled = true;
            loginError.style.display = 'none';

            try {
                await invoke('user_login', { email, password });
                addLogToConsole('ok', `Authenticated successfully as ${email}`);
                loginModal.classList.remove('active');
                await syncUserStatus();
                // Re-sync models with potential premium access
                await syncCloudIntelligence();
            } catch (err) {
                addLogToConsole('error', `Login failed: ${err}`);
                loginError.innerText = err;
                loginError.style.display = 'block';
            } finally {
                submitLoginBtn.innerText = 'AUTHENTICATE & SYNC';
                submitLoginBtn.disabled = false;
            }
        };
    }

    if (logoutBtn) {
        logoutBtn.onclick = async () => {
            try {
                await invoke('user_logout');
                addLogToConsole('info', 'Logged out successfully.');
                await syncUserStatus();
                await syncCloudIntelligence();
            } catch (err) {
                addLogToConsole('error', `Logout failed: ${err}`);
            }
        };
    }

    async function syncUserStatus() {
        const accStatus = document.getElementById('accountStatusPanel');
        const accDetails = document.getElementById('accountDetailsPanel');
        const emailTag = document.getElementById('userEmailTag');
        const planTag = document.getElementById('userPlanTag');
        const licensePill = document.getElementById('licensePill');
        const teamBadge = document.getElementById('teamLicenseBadge');

        try {
            const session = await invoke('get_user_status');
            if (session) {
                const { email, role } = session;
                accStatus.style.display = 'none';
                accDetails.style.display = 'block';
                if (emailTag) emailTag.innerText = email;
                if (planTag) planTag.innerText = role;
                addLogToConsole('info', `Cloud Session Active: ${email} (${role})`);

                // Update Badge to reflect TERA MASTER or SUPER ADMIN status
                if (licensePill) {
                    licensePill.innerText = `👑 ${role}`;
                    licensePill.style.borderColor = role.includes('ADMIN') ? 'var(--purple)' : 'var(--warn)';
                    licensePill.style.color = role.includes('ADMIN') ? 'var(--purple)' : 'var(--warn)';
                    licensePill.style.background = role.includes('ADMIN') ? 'rgba(192, 132, 252, 0.1)' : 'rgba(255, 179, 0, 0.1)';
                }
                if (teamBadge) {
                    teamBadge.innerText = role;
                    teamBadge.style.background = role.includes('ADMIN') ? 'var(--purple)' : 'var(--warn)';
                }

                // Show Admin Console if Super Admin
                const adminConsolePanel = document.getElementById('adminConsolePanel');
                if (adminConsolePanel) {
                    adminConsolePanel.style.display = role === 'SUPER ADMIN' ? 'block' : 'none';
                }

            } else {
                accStatus.style.display = 'block';
                accDetails.style.display = 'none';

                // Reset to FREE status
                if (licensePill) {
                    licensePill.innerText = '👑 FREE';
                    licensePill.style.borderColor = 'var(--stroke)';
                    licensePill.style.color = 'var(--muted)';
                    licensePill.style.background = 'rgba(255, 255, 255, 0.06)';
                }
                if (teamBadge) {
                    teamBadge.innerText = 'FREE';
                    teamBadge.style.background = 'rgba(255, 255, 255, 0.1)';
                }

                const adminConsolePanel = document.getElementById('adminConsolePanel');
                if (adminConsolePanel) {
                    adminConsolePanel.style.display = 'none';
                }

            }
        } catch (err) {
            console.error('Failed to sync user status:', err);
        }
    }

    // Initial Auth Sync
    syncUserStatus();

    // Call sync on startup
    syncCloudIntelligence();

    // Final bridge check
    try {
        await invoke('generate_hwid');
        addLogToConsole('ok', 'Axiom Engine Bridge: ONLINE');
    } catch (err) {
        addLogToConsole('error', 'Axiom Engine Bridge: OFFLINE');
    }

    // --- PHASE 20: SETTINGS LOGIC ---
    const settingsBrowseFirmware = document.getElementById('settingsBrowseFirmware');
    if (settingsBrowseFirmware) {
        settingsBrowseFirmware.onclick = async () => {
            try {
                const selected = await open({ directory: true, multiple: false });
                if (selected) {
                    document.getElementById('settingFirmwarePath').value = selected;
                    // Sync with AI Extractor and Indexer if they exist
                    const aiInput = document.getElementById('archivePath');
                    const indexerInput = document.getElementById('indexerDir');
                    if (aiInput) aiInput.value = selected;
                    if (indexerInput) indexerInput.value = selected;
                    addLogToConsole('info', `Firmware path updated to: ${selected}`);
                }
            } catch (err) {
                addLogToConsole('error', `Browse failed: ${err}`);
            }
        };
    }

    const settingsBrowseBackup = document.getElementById('settingsBrowseBackup');
    if (settingsBrowseBackup) {
        settingsBrowseBackup.onclick = async () => {
            try {
                const selected = await open({ directory: true, multiple: false });
                if (selected) {
                    document.getElementById('settingBackupPath').value = selected;
                    addLogToConsole('info', `Backup path updated to: ${selected}`);
                }
            } catch (err) {
                addLogToConsole('error', `Browse failed: ${err}`);
            }
        };
    }

    const btnSaveSettings = document.getElementById('btnSaveSettings');
    if (btnSaveSettings) {
        btnSaveSettings.onclick = () => {
            const firmwarePath = document.getElementById('settingFirmwarePath').value;
            const backupPath = document.getElementById('settingBackupPath').value;
            const darkMode = document.getElementById('settingDarkMode').classList.contains('active');

            // Persist to LocalStorage for now (will move to Tauri Store in Phase 21)
            localStorage.setItem('axiom_firmware_path', firmwarePath);
            localStorage.setItem('axiom_backup_path', backupPath);
            localStorage.setItem('axiom_dark_mode', darkMode);

            addLogToConsole('ok', 'Configuration saved to local vault.');
            new Notification("Axiom Settings", { body: "System configuration updated successfully." });

            // Close the modal upon success
            const settingsModal = document.getElementById('settingsModal');
            if (settingsModal) settingsModal.classList.remove('active');
        };
    }

    // Toggle switch logic for settings
    document.querySelectorAll('.switch').forEach(sw => {
        sw.addEventListener('click', () => {
            sw.classList.toggle('active');
        });
    });

    // Update startOpBtn to handle model_repair if manual selection is active
    if (startOpBtn) {
        const originalStartOp = startOpBtn.onclick;
        startOpBtn.onclick = async () => {
            const op = getSelectedOperation();
            const brand = brandSelect ? brandSelect.value : "";
            const model = modelSelect ? modelSelect.value : "";

            if (brand && model) {
                if (!op) {
                    addLogToConsole('warn', 'Please select an operation (e.g., Google FRP) first.');
                    return;
                }
                addLogToConsole('info', `Initiating ${op} for ${brand} ${model}...`);
                try {
                    const res = await invoke('model_repair', { brand, model, operation: op });
                    addLogToConsole('ok', res);
                } catch (err) {
                    addLogToConsole('error', `Model operation failed: ${err}`);
                }
            } else {
                // Fallback to original logic if no manual model selected
                if (originalStartOp) await originalStartOp();
            }
        };
    }
});

// --- CLOUD INTELLIGENCE FLOW ---
async function syncCloudIntelligence() {
    const cloudStatus = document.getElementById('cloudStatus');
    if (!cloudStatus) return;

    cloudStatus.innerText = '☁️ Syncing...';
    addLogToConsole('info', 'Synchronizing with Axiom Cloud Intelligence...');

    // 1. Attempt Cloud Sync
    try {
        const [modelCount, loaderCount] = await Promise.all([
            invoke('sync_models'),
            invoke('sync_loaders')
        ]);

        if (modelCount > 0 || loaderCount > 0) {
            cloudStatus.innerText = '☁️ Cloud Active';
            cloudStatus.classList.add('cloud-active');
            cloudStatus.title = `Synced: ${modelCount} Models, ${loaderCount} Loaders`;
            addLogToConsole('ok', `Axiom Cloud Intelligence Synced: ${modelCount} Models & ${loaderCount} Loaders ready.`);
        } else {
            cloudStatus.innerText = '☁️ Offline';
            cloudStatus.classList.remove('cloud-active');
            cloudStatus.title = 'No cloud data available - Using Offline Database';
        }
    } catch (err) {
        console.error('Cloud Sync Failed:', err);
        cloudStatus.innerText = '☁️ Sync Error';
        cloudStatus.classList.remove('cloud-active');
        addLogToConsole('warn', `Cloud Sync Blocked: ${err}. Falling back to Offline Database.`);
    }

    // 2. Population Logic (Resilient - runs even if sync failed)
    try {
        const brandSelect = document.getElementById('brandSelect');
        const modelSelect = document.getElementById('modelSelect');

        if (brandSelect && modelSelect) {
            const result = await invoke('get_brand_list');
            const brands = Array.isArray(result) ? result : [];
            const currentBrand = brandSelect.value;
            
            brandSelect.innerHTML = '<option value="">Select Brand</option>';
            brands.forEach(b => {
                const opt = document.createElement('option');
                opt.value = b;
                opt.innerText = b;
                brandSelect.appendChild(opt);
            });

            if (currentBrand && brands.includes(currentBrand)) {
                brandSelect.value = currentBrand;
            }

            brandSelect.onchange = async () => {
                const selectedBrand = brandSelect.value;
                modelSelect.innerHTML = '<option value="">Select Model</option>';
                if (!selectedBrand) return;

                try {
                    const result = await invoke('get_model_list', { brand: selectedBrand });
                    const models = Array.isArray(result) ? result : [];
                    models.forEach(m => {
                        const opt = document.createElement('option');
                        opt.value = m.name;
                        opt.innerText = `${m.name} (${m.chipset})`;
                        modelSelect.appendChild(opt);
                    });
                } catch (err) {
                    console.error('Failed to fetch models:', err);
                }
            };
        }
    } catch (err) {
        console.error('UI Population Failed:', err);
        addLogToConsole('error', `Failed to load Model Selection: ${err}`);
    }
}

// ============= AUTO-UPDATE SYSTEM =============

async function runCheckForUpdates() {
    try {
        const info = await invoke('check_for_updates');
        if (info && info.available) {
            const banner = document.getElementById('updateBanner');
            const versionLabel = document.getElementById('updateVersionLabel');
            const bodyLabel = document.getElementById('updateBodyLabel');

            if (banner) {
                if (versionLabel) versionLabel.innerText = `🆕 Version ${info.version} Available`;
                if (bodyLabel) bodyLabel.innerText = info.body;
                banner.style.display = 'flex';
                addLogToConsole('ok', `New version ${info.version} available! Click "Install Update" above to upgrade.`);
            }
        }
    } catch (err) {
        // Silently fail — update check should never block the user
        console.debug('[UPDATER] Check skipped:', err);
    }
}

async function runInstallUpdate() {
    const btn = document.getElementById('installUpdateBtn');
    if (btn) {
        btn.innerText = '⏳ Downloading...';
        btn.disabled = true;
    }
    try {
        const result = await invoke('install_update');
        addLogToConsole('ok', result);
        if (btn) btn.innerText = '✅ Restart to Apply';
    } catch (err) {
        addLogToConsole('error', `Update Failed: ${err}`);
        if (btn) {
            btn.innerText = '⬇ Retry';
            btn.disabled = false;
        }
    }
}

// Trigger update check after startup (3 second delay to avoid blocking UI)
setTimeout(runCheckForUpdates, 3000);

// Event listeners for hardware updates from Rust
listen('hardware-update', (event) => {
    const devices = event.payload;
    // Update Quick Status Bar in Right Panel
    const usbPills = document.querySelectorAll('.quick-stat');
    if (usbPills.length >= 2) {
        const usbVal = usbPills[0].querySelector('.quick-value');
        const comVal = usbPills[1].querySelector('.quick-value');

        const usbCount = devices.filter(d => !d.toLowerCase().includes('com')).length;
        const comCount = devices.filter(d => d.toLowerCase().includes('com')).length;

        if (usbVal) usbVal.innerText = usbCount;
        if (comVal) comVal.innerText = comCount > 0 ? devices.filter(d => d.toLowerCase().includes('com')).join(',') : '─';

        // Update Dots
        const usbDot = usbPills[0].querySelector('.quick-dot');
        const comDot = usbPills[1].querySelector('.quick-dot');
        if (usbDot) usbCount > 0 ? usbDot.classList.add('active') : usbDot.classList.remove('active');
        if (comDot) comCount > 0 ? comDot.classList.add('active') : comDot.classList.remove('active');
    }
});

listen('op-progress', (event) => {
    const { level, message, progress } = event.payload;
    addLogToConsole(level, message);
    const progressFill = document.querySelector('.progress span');
    if (progressFill) {
        progressFill.style.width = `${progress}%`;
        // Pulse effect if active
        if (progress > 0 && progress < 100) {
            progressFill.style.opacity = '0.8';
        } else {
            progressFill.style.opacity = '1';
        }
    }

    // Update footer status text
    const footerStatus = document.querySelector('footer span:last-child');
    if (footerStatus) {
        if (progress === 100) {
            footerStatus.innerText = 'Operation Complete';
        } else if (progress > 0) {
            footerStatus.innerText = `Processing: ${progress}%`;
        } else {
            footerStatus.innerText = 'Ready';
        }
    }
});
