<template>
  <div class="soundboard-container">
    <div class="soundboard-toolbar">
      <div class="search-wrap">
        <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="search-icon" />
        <input
          v-model="searchQuery"
          type="text"
          class="search-input"
          placeholder="Search sounds..."
          aria-label="Search sounds"
        />
      </div>

      <div class="toolbar-actions">
        <div v-if="creatingFolder" class="new-folder-inline">
          <input
            ref="folderInput"
            v-model="newFolderName"
            type="text"
            class="folder-input"
            placeholder="Folder name (e.g. Batman)"
            @keyup.enter="createFolder"
            @keyup.esc="cancelCreateFolder"
          />
          <button class="sb-btn sb-btn-primary" @click="createFolder">Create</button>
          <button class="sb-btn" @click="cancelCreateFolder">Cancel</button>
        </div>
        <button v-else class="sb-btn" @click="startCreateFolder">
          <font-awesome-icon icon="fa-solid fa-folder-plus" /> New Folder
        </button>

        <button class="sb-btn" @click="openSamplesFolder">
          <font-awesome-icon icon="fa-solid fa-folder-open" /> Open Folder
        </button>

        <button class="sb-btn sb-btn-danger" @click="stopAllSounds">
          <font-awesome-icon icon="fa-solid fa-stop" /> Stop All
        </button>
      </div>
    </div>

    <div v-if="folderError" class="folder-error">{{ folderError }}</div>

    <div class="folder-pills">
      <button
        class="folder-pill"
        :class="{ active: selectedFolder === 'ALL' }"
        @click="selectedFolder = 'ALL'"
      >
        All ({{ allSamples.length }})
      </button>
      <button
        v-for="folder in folderList"
        :key="folder"
        class="folder-pill"
        :class="{ active: selectedFolder === folder }"
        @click="selectedFolder = folder"
      >
        <font-awesome-icon icon="fa-solid fa-folder" />
        {{ folder === '' ? 'Root' : folder }}
      </button>
    </div>

    <div v-if="filteredSamples.length === 0" class="empty-state">
      <p>No sounds found.</p>
      <p class="empty-hint">
        Drop .wav, .mp3, .ogg, or .flac files into your Samples folder (or organize them in subfolders like
        <code>Batman/</code>) and they will appear here automatically.
      </p>
    </div>

    <div v-else class="soundboard-grid">
      <div
        v-for="sample in filteredSamples"
        :key="sample.key"
        class="sound-card"
        :class="{ playing: lastPlayedKey === sample.key }"
        role="button"
        tabindex="0"
        @click="playSound(sample.key)"
        @keyup.enter="playSound(sample.key)"
      >
        <div class="sound-card-top">
          <div class="sound-title" :title="sample.name">{{ sample.cleanName }}</div>
          <span v-if="selectedFolder === 'ALL' && sample.folder" class="folder-badge">
            {{ sample.folder }}
          </span>
        </div>

        <div class="sound-card-play">
          <font-awesome-icon icon="fa-solid fa-play" />
          <span>Play</span>
        </div>

        <div class="sound-volume" @click.stop>
          <span class="vol-label">Vol</span>
          <input
            type="range"
            min="0"
            max="255"
            :value="getGain(sample)"
            class="vol-slider"
            :aria-label="`Volume for ${sample.cleanName}`"
            @input="onGainInput(sample, $event)"
            @change="commitGain()"
          />
          <span class="vol-value">{{ getGain(sample) }}%</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import { store } from "@/store";
import { websocket } from "@/util/sockets";

export default {
  name: "SoundboardTab",

  data() {
    return {
      selectedFolder: "ALL",
      searchQuery: "",
      creatingFolder: false,
      newFolderName: "",
      folderError: "",
      lastPlayedKey: "",
      localGains: {},
    };
  },

  computed: {
    allSamples() {
      const raw = store.getSampleFiles() || {};
      return Object.entries(raw)
        .map(([key, info]) => {
          const normalized = key.replace(/\\/g, "/");
          const lastSlash = normalized.lastIndexOf("/");
          const folder = lastSlash >= 0 ? normalized.slice(0, lastSlash) : "";
          const fileName = info?.name || (lastSlash >= 0 ? normalized.slice(lastSlash + 1) : normalized);
          const cleanName = fileName.replace(/\.[^/.]+$/, "");
          return {
            key,
            folder,
            name: fileName,
            cleanName,
            gain_pct: info?.gain_pct ?? 100,
          };
        })
        .sort((a, b) => a.cleanName.localeCompare(b.cleanName));
    },

    folderList() {
      const folders = new Set();
      for (const sample of this.allSamples) {
        folders.add(sample.folder);
      }
      return Array.from(folders).sort((a, b) => {
        if (a === "") return -1;
        if (b === "") return 1;
        return a.localeCompare(b);
      });
    },

    filteredSamples() {
      const query = this.searchQuery.trim().toLowerCase();
      return this.allSamples.filter((s) => {
        if (this.selectedFolder !== "ALL" && s.folder !== this.selectedFolder) {
          return false;
        }
        if (query && !s.cleanName.toLowerCase().includes(query) && !s.folder.toLowerCase().includes(query)) {
          return false;
        }
        return true;
      });
    },
  },

  methods: {
    playSound(key) {
      const serial = store.getActiveSerial();
      if (!serial) return;
      this.lastPlayedKey = key;
      websocket.send_command(serial, { PlaySoundboardFile: key });
      setTimeout(() => {
        if (this.lastPlayedKey === key) {
          this.lastPlayedKey = "";
        }
      }, 600);
    },

    stopAllSounds() {
      const serial = store.getActiveSerial();
      if (!serial) return;
      websocket.send_command(serial, "StopAllSamples");
    },

    openSamplesFolder() {
      websocket.open_path("Samples");
    },

    startCreateFolder() {
      this.folderError = "";
      this.newFolderName = "";
      this.creatingFolder = true;
      this.$nextTick(() => {
        this.$refs.folderInput?.focus();
      });
    },

    cancelCreateFolder() {
      this.creatingFolder = false;
      this.newFolderName = "";
      this.folderError = "";
    },

    async createFolder() {
      const name = this.newFolderName.trim();
      if (!name) {
        this.folderError = "Please enter a folder name.";
        return;
      }
      try {
        await websocket.send_daemon_command({ CreateSampleFolder: name });
        this.creatingFolder = false;
        this.newFolderName = "";
        this.folderError = "";
      } catch (e) {
        this.folderError = e?.Error || "Failed to create folder.";
      }
    },

    getGain(sample) {
      if (this.localGains[sample.name] !== undefined) {
        return this.localGains[sample.name];
      }
      return sample.gain_pct ?? 100;
    },

    onGainInput(sample, event) {
      const val = parseInt(event.target.value, 10);
      this.localGains[sample.name] = val;
      websocket.send_daemon_command({
        SetSampleGainPct: [sample.name, val],
      });
    },

    commitGain() {
      websocket.send_daemon_command("ApplySampleChange");
    },
  },
};
</script>

<style scoped>
.soundboard-container {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 12px;
  color: #e6eaef;
}

.soundboard-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.search-wrap {
  position: relative;
  flex: 1 1 220px;
  max-width: 340px;
}

.search-icon {
  position: absolute;
  left: 11px;
  top: 50%;
  transform: translateY(-50%);
  color: #8b949e;
  font-size: 13px;
}

.search-input {
  width: 100%;
  box-sizing: border-box;
  padding: 8px 12px 8px 32px;
  background: #1b1f24;
  border: 1px solid #30363d;
  border-radius: 6px;
  color: #f0f6fc;
  font-size: 13px;
  outline: none;
}

.search-input:focus {
  border-color: #59b1b6;
}

.toolbar-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.new-folder-inline {
  display: flex;
  align-items: center;
  gap: 6px;
}

.folder-input {
  padding: 7px 10px;
  background: #1b1f24;
  border: 1px solid #59b1b6;
  border-radius: 6px;
  color: #f0f6fc;
  font-size: 13px;
  outline: none;
}

.sb-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 8px 12px;
  background: #252a30;
  border: 1px solid #383e47;
  border-radius: 6px;
  color: #e6eaef;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: background 0.15s ease, border-color 0.15s ease;
}

.sb-btn:hover {
  background: #2f353d;
  border-color: #59b1b6;
}

.sb-btn-primary {
  background: #225457;
  border-color: #59b1b6;
}

.sb-btn-danger {
  background: #482126;
  border-color: #9e3b44;
}

.sb-btn-danger:hover {
  background: #612a31;
  border-color: #d0535e;
}

.folder-error {
  color: #ff7b72;
  font-size: 12px;
}

.folder-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.folder-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 12px;
  background: #20252b;
  border: 1px solid #30363d;
  border-radius: 999px;
  color: #b1bac4;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.15s ease;
}

.folder-pill:hover {
  color: #fff;
  border-color: #59b1b6;
}

.folder-pill.active {
  background: #59b1b6;
  border-color: #59b1b6;
  color: #111518;
  font-weight: 600;
}

.empty-state {
  padding: 36px 20px;
  text-align: center;
  background: #1b1f24;
  border: 1px dashed #30363d;
  border-radius: 8px;
  color: #8b949e;
}

.empty-hint {
  font-size: 12px;
  margin-top: 6px;
}

.soundboard-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
  gap: 12px;
}

.sound-card {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 10px;
  padding: 12px;
  background: #21262c;
  border: 1px solid #323840;
  border-radius: 8px;
  cursor: pointer;
  user-select: none;
  transition: transform 0.1s ease, border-color 0.15s ease, background 0.15s ease;
}

.sound-card:hover {
  background: #272d34;
  border-color: #59b1b6;
}

.sound-card.playing {
  border-color: #59b1b6;
  background: #1f3336;
  transform: scale(0.98);
}

.sound-card-top {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.sound-title {
  font-size: 14px;
  font-weight: 600;
  color: #f0f6fc;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.folder-badge {
  align-self: flex-start;
  padding: 2px 7px;
  background: #161a1e;
  border: 1px solid #30363d;
  border-radius: 4px;
  font-size: 11px;
  color: #8b949e;
}

.sound-card-play {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  color: #59b1b6;
  font-weight: 600;
}

.sound-volume {
  display: flex;
  align-items: center;
  gap: 6px;
  padding-top: 6px;
  border-top: 1px solid #2d333b;
}

.vol-label {
  font-size: 11px;
  color: #8b949e;
}

.vol-slider {
  flex: 1;
  accent-color: #59b1b6;
  cursor: pointer;
}

.vol-value {
  min-width: 36px;
  text-align: right;
  font-size: 11px;
  color: #c9d1d9;
  font-variant-numeric: tabular-nums;
}
</style>
