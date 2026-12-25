<template>
  <header class="titlebar" data-tauri-drag-region>
    <!-- Left: Brand & Version -->
    <div class="titlebar-left" data-tauri-drag-region>
      <div class="brand-logo" data-tauri-drag-region>
        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
          <path d="M12 2L2 7L12 12L22 7L12 2Z" fill="url(#brand-grad)" />
          <path d="M2 17L12 22L22 17" stroke="url(#brand-grad)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
          <path d="M2 12L12 17L22 12" stroke="url(#brand-grad)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
          <defs>
            <linearGradient id="brand-grad" x1="2" y1="2" x2="22" y2="22" gradientUnits="userSpaceOnUse">
              <stop stop-color="#38bdf8"/>
              <stop offset="1" stop-color="#0284c7"/>
            </linearGradient>
          </defs>
        </svg>
      </div>
      <span class="brand-name" data-tauri-drag-region>NovaXLR</span>
      <button class="version-chip" @click="openUpdates" title="Check for updates">
        v{{ currentVersion }}
      </button>
    </div>

    <!-- Center: Window Drag Zone -->
    <div class="titlebar-center" data-tauri-drag-region>
      <span class="drag-handle-hint" data-tauri-drag-region></span>
    </div>

    <!-- Right: Active Profile Pill, Update Pill & Window Controls -->
    <div class="titlebar-right">
      <div v-if="activeProfileName" class="active-profile-badge" data-tauri-drag-region title="Active Profile">
        <span class="active-dot"></span>
        <span class="profile-name">{{ activeProfileName }}</span>
      </div>

      <button v-if="store.appUpdate && store.appUpdate.available" class="update-alert-chip" @click="openUpdates">
        <font-awesome-icon icon="fa-solid fa-cloud-arrow-down" class="update-chip-icon" />
        <span>Update Available</span>
      </button>

      <!-- Desktop Window Controls (Visible in Tauri App) -->
      <div v-if="isTauriApp" class="window-controls">
        <button class="win-btn win-min" @click="minimizeWindow" title="Minimize">
          <svg width="11" height="11" viewBox="0 0 12 12">
            <rect fill="currentColor" width="10" height="1.5" x="1" y="5.5" rx="0.5"/>
          </svg>
        </button>
        <button class="win-btn win-max" @click="toggleMaximizeWindow" :title="isMaximized ? 'Restore' : 'Maximize'">
          <svg v-if="!isMaximized" width="11" height="11" viewBox="0 0 12 12">
            <rect fill="none" stroke="currentColor" stroke-width="1.2" width="9" height="9" x="1.5" y="1.5" rx="1"/>
          </svg>
          <svg v-else width="11" height="11" viewBox="0 0 12 12">
            <path fill="none" stroke="currentColor" stroke-width="1.1" d="M3.5 3.5V1.5h7v7H8.5m-5 2h-2v-7h7v2"/>
          </svg>
        </button>
        <button class="win-btn win-close" @click="closeWindow" title="Close">
          <svg width="11" height="11" viewBox="0 0 12 12">
            <path fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" d="M2 2l8 8M10 2L2 10"/>
          </svg>
        </button>
      </div>
    </div>
  </header>
</template>

<script>
import { store } from "@/store";

export default {
  name: "TitleBar",

  data() {
    return {
      isMaximized: false,
      isTauriApp: false,
    };
  },

  computed: {
    store() {
      return store;
    },
    currentVersion() {
      return store.daemonVersion() || "1.2.8";
    },
    activeProfileName() {
      if (store.getActiveDevice() && store.getActiveDevice().profile_name) {
        return store.getActiveDevice().profile_name;
      }
      return "";
    }
  },

  methods: {
    checkTauriEnvironment() {
      const detect = () => {
        return typeof window !== "undefined" && (
          Boolean(window.__TAURI__) ||
          Boolean(window.__TAURI_INTERNALS__) ||
          (window.navigator && window.navigator.userAgent && window.navigator.userAgent.includes("Tauri"))
        );
      };
      this.isTauriApp = detect();
      if (!this.isTauriApp && typeof window !== "undefined") {
        setTimeout(() => {
          this.isTauriApp = detect();
        }, 100);
        setTimeout(() => {
          this.isTauriApp = detect();
        }, 500);
      }
    },

    openUpdates() {
      store.triggerAppUpdateModal();
    },

    async syncMaximizedState() {
      if (!this.isTauriApp || !window.__TAURI__) return;
      try {
        if (window.__TAURI__.window && window.__TAURI__.window.getCurrentWindow) {
          this.isMaximized = await window.__TAURI__.window.getCurrentWindow().isMaximized();
          return;
        }
      } catch (_) {}
      try {
        if (window.__TAURI__.core && window.__TAURI__.core.invoke) {
          this.isMaximized = await window.__TAURI__.core.invoke("app_window_is_maximized");
        }
      } catch (_) {}
    },

    async minimizeWindow() {
      if (!this.isTauriApp || !window.__TAURI__) return;
      try {
        if (window.__TAURI__.window && window.__TAURI__.window.getCurrentWindow) {
          await window.__TAURI__.window.getCurrentWindow().minimize();
          return;
        }
      } catch (err) {
        console.warn("Window API minimize failed, trying fallback:", err);
      }
      try {
        if (window.__TAURI__.event && window.__TAURI__.event.emit) {
          await window.__TAURI__.event.emit("MINIMIZE-UI");
          return;
        }
      } catch (err) {
        console.warn("Event minimize failed, trying fallback:", err);
      }
      try {
        if (window.__TAURI__.core && window.__TAURI__.core.invoke) {
          await window.__TAURI__.core.invoke("app_window_minimize");
        }
      } catch (err) {
        console.warn("Minimize window error:", err);
      }
    },

    async toggleMaximizeWindow() {
      if (!this.isTauriApp || !window.__TAURI__) return;
      try {
        if (window.__TAURI__.window && window.__TAURI__.window.getCurrentWindow) {
          const win = window.__TAURI__.window.getCurrentWindow();
          await win.toggleMaximize();
          this.isMaximized = await win.isMaximized();
          return;
        }
      } catch (err) {
        console.warn("Window API toggleMaximize failed, trying fallback:", err);
      }
      try {
        if (window.__TAURI__.event && window.__TAURI__.event.emit) {
          await window.__TAURI__.event.emit("MAXIMIZE-UI");
          this.isMaximized = !this.isMaximized;
          return;
        }
      } catch (err) {
        console.warn("Event maximize failed, trying fallback:", err);
      }
      try {
        if (window.__TAURI__.core && window.__TAURI__.core.invoke) {
          await window.__TAURI__.core.invoke("app_window_maximize");
          this.isMaximized = await window.__TAURI__.core.invoke("app_window_is_maximized");
        }
      } catch (err) {
        console.warn("Maximize window error:", err);
      }
    },

    async closeWindow() {
      if (!this.isTauriApp || !window.__TAURI__) return;
      try {
        if (window.__TAURI__.window && window.__TAURI__.window.getCurrentWindow) {
          await window.__TAURI__.window.getCurrentWindow().hide();
          return;
        }
      } catch (err) {
        console.warn("Window API hide failed, trying fallback:", err);
      }
      try {
        if (window.__TAURI__.event && window.__TAURI__.event.emit) {
          await window.__TAURI__.event.emit("CLOSE-UI");
          return;
        }
      } catch (err) {
        console.warn("Event close failed, trying fallback:", err);
      }
      try {
        if (window.__TAURI__.core && window.__TAURI__.core.invoke) {
          await window.__TAURI__.core.invoke("app_window_close");
        }
      } catch (err) {
        console.warn("Close window error:", err);
      }
    }
  },

  mounted() {
    this.checkTauriEnvironment();
    this._onWindowResize = () => {
      this.syncMaximizedState();
    };
    window.addEventListener("resize", this._onWindowResize);
    setTimeout(() => this.syncMaximizedState(), 200);
  },

  beforeUnmount() {
    if (this._onWindowResize) {
      window.removeEventListener("resize", this._onWindowResize);
    }
  }
};
</script>

<style scoped>
.titlebar {
  height: 44px;
  width: 100%;
  background: transparent;
  border-bottom: none;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 0 0 18px;
  box-sizing: border-box;
  user-select: none;
  flex-shrink: 0;
  z-index: 9999;
}

.titlebar-left {
  display: flex;
  align-items: center;
  gap: 10px;
}

.brand-logo {
  display: flex;
  align-items: center;
  filter: drop-shadow(0 0 8px rgba(14, 165, 233, 0.5));
}

.brand-name {
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  font-size: 16px;
  font-weight: 600;
  letter-spacing: 0.3px;
  color: #f8fafc;
}

.version-chip {
  background: rgba(255, 255, 255, 0.06);
  border: 1px solid rgba(255, 255, 255, 0.12);
  color: #94a3b8;
  font-size: 11px;
  font-weight: 600;
  border-radius: 999px;
  padding: 2px 9px;
  cursor: pointer;
  transition: all 0.2s;
}

.version-chip:hover {
  background: rgba(14, 165, 233, 0.15);
  border-color: rgba(14, 165, 233, 0.4);
  color: #38bdf8;
}

.active-profile-badge {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  background: rgba(255, 255, 255, 0.05);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 999px;
  padding: 4px 12px;
  font-size: 12px;
  color: #f8fafc;
  margin-right: 4px;
}

.active-dot {
  width: 7px;
  height: 7px;
  background-color: #22c55e;
  border-radius: 50%;
  box-shadow: 0 0 8px rgba(34, 197, 94, 0.85);
}

.profile-name {
  font-weight: 500;
  color: #f8fafc;
}

.titlebar-center {
  flex: 1;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
}

.drag-handle-hint {
  width: 40px;
  height: 3px;
  background: rgba(255, 255, 255, 0.08);
  border-radius: 2px;
}

.titlebar-right {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 100%;
}

.update-alert-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  background: rgba(14, 165, 233, 0.18);
  border: 1px solid rgba(14, 165, 233, 0.45);
  color: #38bdf8;
  font-size: 11px;
  font-weight: 600;
  padding: 3px 10px;
  border-radius: 12px;
  cursor: pointer;
  animation: pulse-border 2s infinite;
}

@keyframes pulse-border {
  0% { box-shadow: 0 0 0 0 rgba(14, 165, 233, 0.5); }
  70% { box-shadow: 0 0 0 5px rgba(14, 165, 233, 0); }
  100% { box-shadow: 0 0 0 0 rgba(14, 165, 233, 0); }
}

.update-chip-icon {
  font-size: 12px;
}

.window-controls {
  display: flex;
  align-items: center;
  height: 100%;
}

.win-btn {
  width: 46px;
  height: 100%;
  background: transparent;
  border: none;
  color: #94a3b8;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: all 0.15s ease;
  padding: 0;
  margin: 0;
}

.win-btn:hover {
  background: rgba(255, 255, 255, 0.08);
  color: #f8fafc;
}

.win-btn.win-close:hover {
  background: #e11d48;
  color: #ffffff;
}

.win-btn.win-close:active {
  background: #be123c;
}
</style>
