import { reactive } from "vue";
import { applyOperation } from "fast-json-patch";
import { getBaseHTTPAddress } from "@/util/sockets";


export const store = reactive({
    is_connected: false,
    has_connected: false,
    have_device: false,
    active: true,
    activeSerial: "",

    pausedPaths: [],

    on_connected: [],
    on_disconnected: [],

    // Set a 'base' status struct..
    status: {
        "mixers": {},
        "files": {}
    },
    a11y: {
        notifications: {
            enabled: true,
            assertive: "",
            polite: ""
        }
    },

    appUpdate: {
        checking: false,
        checkedOnce: false,
        available: false,
        currentVersion: "",
        latestVersion: "",
        releaseName: "",
        releaseDate: "",
        releaseNotes: "",
        releaseUrl: "https://github.com/iammrwrath/NovaXLR/releases",
        downloadUrl: "",
        assetUrls: [],
        error: null,
        modalOpenTrigger: 0,
        installing: false,
        installStatus: "idle",
        installProgress: 0,
        installError: null,
    },

    onConnected(func) {
        this.on_connected.push(func);
    },

    onDisconnected(func) {
        this.on_disconnected.push(func);
    },

    socketDisconnected() {
        this.activeSerial = "";
        this.status = {
            "mixers": {},
            "files": {}
        };

        this.is_connected = false;
        for (let func of this.on_disconnected) {
            func();
        }
    },


    socketConnected(status) {
        this.has_connected = true;
        this.replaceData(status);
        this.is_connected = true;

        for (let func of this.on_connected) {
            func();
        }
    },

    daemonVersion() {
        if (this.status !== undefined) {
            if (this.status.config !== undefined) {
                return this.status.config.daemon_version;
            }
            return undefined;
        } else {
            return undefined;
        }
    },

    isConnected() {
        return this.is_connected;
    },

    // These methods determine whether at any point in the past we've connected..
    hasConnected() {
        return this.has_connected;
    },

    getConfig() {
        return this.status.config;
    },

    getVersion() {
        return this.status?.config?.daemon_version;
    },

    getDeviceCount() {
        return Object.keys(this.status.mixers).length;
    },

    setActiveSerial(serial) {
        this.activeSerial = serial;
    },

    getActiveDevice() {
        if (this.activeSerial === "") {
            return undefined;
        }
        return this.status.mixers[this.activeSerial];
    },

    hasActiveDevice() {
        return this.activeSerial !== "";
    },

    getActiveSerial() {
        return this.activeSerial;
    },

    getProfileFiles() {
        return this.status.files.profiles;
    },

    getMicProfileFiles() {
        return this.status.files.mic_profiles;
    },

    getPresetFiles() {
        return this.status.files.presets;
    },

    getSampleFiles() {
        return this.status.files.samples;
    },

    getIconFiles() {
        return this.status.files.icons;
    },

    replaceData(json) {
        if (this.active) {
            Object.assign(this.status, json.Status);
            this.have_device = true;
            this.validateActive();
        }
    },

    pausePatchPath(path) {
        if (path === undefined) {
            console.error("Attempted to Stop Patches for Undefined!");
            return;
        }
        let paths = path.split(";");
        for (path of paths) {
            this.pausedPaths.push(path);
        }
    },

    resumePatchPath(path) {
        let paths = path.split(";");
        for (let p of paths) {
            let index = this.pausedPaths.indexOf(p);
            if (index !== -1) {
                this.pausedPaths.splice(index, 1);
            }
        }
    },

    // eslint-disable-next-line no-unused-vars
    patchData(json) {
        if (this.have_device && json && json.Patch) {
            for (let patch of json.Patch) {
                if (this.pausedPaths.includes(patch.path)) {
                    continue;
                }

                try {
                    applyOperation(this.status, patch, true, true, false);
                } catch (e) {
                    console.warn("Error applying json patch:", e, patch);
                }
            }
            this.validateActive();
        }
    },

    validateActive() {
        if (this.status.mixers[this.activeSerial] === undefined) {
            // We've lost our device, stop being active.
            this.activeSerial = "";
        }
    },

    pause() {
        this.active = false;
    },

    resume() {
        this.active = true;
    },

    isPaused() {
        return !this.active;
    },
    getAccessibilityNotification(type) {
        if (this.a11y.notifications.enabled) {
            return this.a11y.notifications[type];
        }
        return "";
    },
    setAccessibilityNotification(type, message) {
        this.a11y.notifications[type] = message;
    },

    triggerAppUpdateModal() {
        this.appUpdate.modalOpenTrigger++;
    },

    syncAppUpdateStatus() {
        const current = this.daemonVersion();
        if (!current) return;
        this.appUpdate.currentVersion = current;
        if (this.appUpdate.latestVersion) {
            this.appUpdate.available = this.isVersionOutdated(current, this.appUpdate.latestVersion);
        }
    },

    async checkAppUpdate() {
        if (this.appUpdate.checking) return;
        this.appUpdate.checking = true;
        this.appUpdate.error = null;
        try {
            const current = this.daemonVersion() || "";
            this.appUpdate.currentVersion = current;
            const res = await fetch("https://api.github.com/repos/iammrwrath/NovaXLR/releases");
            if (!res.ok) {
                throw new Error(`HTTP ${res.status}`);
            }
            const releases = await res.json();
            if (Array.isArray(releases) && releases.length > 0) {
                const validReleases = releases.filter(r => !r.draft && !r.prerelease);
                const latest = validReleases.length > 0 ? validReleases[0] : releases[0];
                if (latest && latest.tag_name) {
                    const latestVer = latest.tag_name.replace(/^v/, '');
                    this.appUpdate.latestVersion = latestVer;
                    this.appUpdate.releaseName = latest.name || `NovaXLR v${latestVer}`;
                    this.appUpdate.releaseDate = latest.published_at ? new Date(latest.published_at).toLocaleDateString() : "";
                    this.appUpdate.releaseNotes = latest.body || "";
                    this.appUpdate.releaseUrl = latest.html_url || "https://github.com/iammrwrath/NovaXLR/releases";

                    // Find Windows installer asset (.exe), preferring non-arm64 first
                    let downloadUrl = "";
                    if (Array.isArray(latest.assets)) {
                        const exeAsset =
                            latest.assets.find(a => a.name && a.name.endsWith('.exe') && !a.name.toLowerCase().includes('arm64')) ||
                            latest.assets.find(a => a.name && a.name.endsWith('.exe'));
                        if (exeAsset && exeAsset.browser_download_url) {
                            downloadUrl = exeAsset.browser_download_url;
                        }
                    }
                    if (!downloadUrl) {
                        downloadUrl = `https://github.com/iammrwrath/NovaXLR/releases/download/v${latestVer}/NovaXLR-${latestVer}.exe`;
                    }
                    this.appUpdate.downloadUrl = downloadUrl;
                    this.appUpdate.assetUrls = Array.isArray(latest.assets)
                        ? latest.assets.map(a => a.browser_download_url).filter(Boolean)
                        : [];

                    // Compare versions
                    const latestCurrent = this.daemonVersion() || current;
                    this.appUpdate.currentVersion = latestCurrent;
                    this.appUpdate.available = latestCurrent
                        ? this.isVersionOutdated(latestCurrent, latestVer)
                        : false;
                }
            }
            this.appUpdate.checkedOnce = true;
        } catch (err) {
            console.warn("Failed checking for NovaXLR updates:", err);
            this.appUpdate.error = err.message || "Failed to check for updates";
        } finally {
            this.appUpdate.checking = false;
        }
    },

    async installAppUpdate() {
        if (this.appUpdate.installing || (!this.appUpdate.downloadUrl && this.appUpdate.assetUrls.length === 0)) {
            return;
        }

        this.appUpdate.installing = true;
        this.appUpdate.installStatus = "downloading";
        this.appUpdate.installProgress = 0;
        this.appUpdate.installError = null;

        const baseUrl = getBaseHTTPAddress();
        try {
            const res = await fetch(`${baseUrl}api/app-update/install`, {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({
                    download_url: this.appUpdate.downloadUrl,
                    asset_urls: this.appUpdate.assetUrls,
                }),
            });
            if (!res.ok) {
                const msg = await res.text();
                throw new Error(msg || `HTTP ${res.status}`);
            }

            while (true) {
                await new Promise(resolve => setTimeout(resolve, 300));
                const statusRes = await fetch(`${baseUrl}api/app-update/status`);
                if (!statusRes.ok) {
                    throw new Error(`Status check failed: HTTP ${statusRes.status}`);
                }
                const data = await statusRes.json();
                this.appUpdate.installStatus = data.status || "downloading";
                this.appUpdate.installProgress = data.progress || 0;

                if (data.status === "installing") {
                    this.appUpdate.installProgress = 100;
                    this.appUpdate.installing = false;
                    break;
                }
                if (data.status === "error") {
                    this.appUpdate.installError = data.error || "Update failed";
                    this.appUpdate.installing = false;
                    break;
                }
                if (data.status !== "downloading") {
                    this.appUpdate.installing = false;
                    break;
                }
            }
        } catch (err) {
            this.appUpdate.installStatus = "error";
            this.appUpdate.installError = err.message || "Update failed";
            this.appUpdate.installing = false;
        }
    },

    isVersionOutdated(current, latest) {
        if (!current || !latest) return false;
        const cParts = String(current).split('.').map(n => parseInt(n, 10) || 0);
        const lParts = String(latest).split('.').map(n => parseInt(n, 10) || 0);
        for (let i = 0; i < Math.max(cParts.length, lParts.length); i++) {
            const c = cParts[i] || 0;
            const l = lParts[i] || 0;
            if (l > c) return true;
            if (l < c) return false;
        }
        return false;
    }
});
