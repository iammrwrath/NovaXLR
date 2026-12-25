<template>
  <GroupContainer title="NovaXLR VoiceLab FX">
    <div class="voicelab-browser">
      <p class="voicelab-subtitle">
        <template v-if="isMiniDevice">
          Processed live via NovaXLR Software DSP. Click any preset to activate, or click it again / Reset to return to clean audio.
        </template>
        <template v-else>
          Click a preset to apply its settings to the currently selected Hardware Preset Bank below.
        </template>
      </p>

      <div class="voicelab-toolbar">
        <div class="voicelab-categories" role="tablist" aria-label="VoiceLab categories">
          <button
            v-for="category in categories"
            :key="category"
            type="button"
            class="category-pill"
            :class="{ active: selectedCategory === category }"
            @click="selectedCategory = category"
          >
            {{ category }}
          </button>
        </div>

        <div class="voicelab-actions">
          <span
            class="active-status-pill"
            :class="{ 'is-active': activePresetId !== 'clean' }"
          >
            Active: {{ activePresetName }}
          </span>
          <span v-if="isMiniDevice" class="software-dsp-pill" title="Processed live via NovaXLR Software DSP">
            Software DSP
          </span>
          <button
            type="button"
            class="reset-btn"
            :disabled="isApplying || !hasActiveDevice || activePresetId === 'clean'"
            @click="resetToClean"
          >
            Reset / Clean
          </button>
        </div>
      </div>

      <div class="voicelab-grid">
        <button
          v-for="preset in filteredPresets"
          :key="preset.id"
          type="button"
          class="preset-card"
          :class="{ active: activePresetId === preset.id }"
          :disabled="isApplying || !hasActiveDevice"
          @click="toggleOrSelectPreset(preset)"
        >
          <div class="preset-card-header">
            <span class="preset-name">{{ preset.name }}</span>
            <span class="preset-badge">{{ preset.category }}</span>
          </div>
          <p class="preset-desc">{{ preset.description }}</p>
        </button>
      </div>
    </div>
  </GroupContainer>
</template>

<script>
import GroupContainer from "@/components/containers/GroupContainer.vue";
import { store } from "@/store";
import { websocket } from "@/util/sockets";
import { isDeviceMini } from "@/util/util";
import {
  VOICELAB_CATEGORIES,
  VOICELAB_PRESETS,
  applyHardwareVoicePreset,
} from "@/util/voicelabPresets";

export default {
  name: "VoiceLabBrowser",
  components: { GroupContainer },

  data() {
    return {
      categories: VOICELAB_CATEGORIES,
      presets: VOICELAB_PRESETS,
      selectedCategory: "All",
      activePresetId: "clean",
      isApplying: false,
    };
  },

  computed: {
    hasActiveDevice() {
      return Boolean(store.getActiveSerial());
    },

    isMiniDevice() {
      return isDeviceMini();
    },

    filteredPresets() {
      if (this.selectedCategory === "All") {
        return this.presets.filter((p) => p.id !== "clean");
      }
      return this.presets.filter((p) => p.category === this.selectedCategory);
    },

    activePresetName() {
      const found = this.presets.find((p) => p.id === this.activePresetId);
      return found ? found.name : "Clean / Bypass";
    },
  },

  methods: {
    async toggleOrSelectPreset(preset) {
      if (this.activePresetId === preset.id) {
        await this.resetToClean();
        return;
      }
      await this.selectPreset(preset);
    },

    async selectPreset(preset) {
      const serial = store.getActiveSerial();
      if (!serial || this.isApplying) {
        return;
      }

      this.isApplying = true;
      try {
        if (isDeviceMini()) {
          await websocket.send_command(serial, {
            SetVoiceLabPreset: preset.id,
          });
        } else {
          await applyHardwareVoicePreset(websocket, serial, preset);
        }
        this.activePresetId = preset.id;
        store.setAccessibilityNotification(
          "polite",
          `Applied VoiceLab preset ${preset.name}`
        );
      } catch (err) {
        console.error("Failed to apply VoiceLab preset:", err);
      } finally {
        this.isApplying = false;
      }
    },

    async resetToClean() {
      const cleanPreset = this.presets.find((p) => p.id === "clean");
      if (cleanPreset) {
        await this.selectPreset(cleanPreset);
      }
    },
  },
};
</script>

<style scoped>
.voicelab-browser {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 6px;
  width: 100%;
  box-sizing: border-box;
}

.voicelab-subtitle {
  margin: 0;
  font-size: 12px;
  color: #a5a7a6;
}

.voicelab-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.voicelab-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.active-status-pill {
  font-size: 11px;
  font-weight: 600;
  color: #a5a7a6;
  background: rgba(255, 255, 255, 0.06);
  border: 1px solid rgba(255, 255, 255, 0.12);
  border-radius: 999px;
  padding: 3px 10px;
  letter-spacing: 0.02em;
}

.active-status-pill.is-active {
  color: #59b1b6;
  background: rgba(89, 177, 182, 0.14);
  border-color: rgba(89, 177, 182, 0.4);
}

.software-dsp-pill {
  font-size: 11px;
  font-weight: 600;
  color: #38bdf8;
  background: rgba(14, 165, 233, 0.14);
  border: 1px solid rgba(56, 189, 248, 0.35);
  border-radius: 999px;
  padding: 3px 10px;
  letter-spacing: 0.02em;
}

.voicelab-categories {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.category-pill {
  background-color: #353937;
  color: #ccc;
  border: 1px solid #484e4b;
  border-radius: 4px;
  padding: 5px 10px;
  font-size: 12px;
  font-family: inherit;
  cursor: pointer;
  transition: background-color 0.15s ease, color 0.15s ease, border-color 0.15s ease;
}

.category-pill:hover {
  background-color: #424744;
  color: #fff;
}

.category-pill.active {
  background-color: #59b1b6;
  border-color: #59b1b6;
  color: #1c201e;
  font-weight: 600;
}

.reset-btn {
  background-color: #3b413f;
  color: #fff;
  border: 1px solid #59b1b6;
  border-radius: 4px;
  padding: 5px 12px;
  font-size: 12px;
  font-family: inherit;
  cursor: pointer;
  transition: background-color 0.15s ease;
}

.reset-btn:hover:not(:disabled) {
  background-color: #59b1b6;
  color: #1c201e;
}

.reset-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.voicelab-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(185px, 1fr));
  gap: 8px;
}

.preset-card {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  text-align: left;
  gap: 5px;
  padding: 9px 10px;
  background-color: #2c302e;
  border: 1px solid #3f4542;
  border-radius: 5px;
  color: #fff;
  cursor: pointer;
  transition: border-color 0.15s ease, background-color 0.15s ease, transform 0.1s ease;
}

.preset-card:hover:not(:disabled) {
  border-color: #59b1b6;
  background-color: #353937;
}

.preset-card.active {
  border-color: #59b1b6;
  background-color: #334241;
  box-shadow: 0 0 0 1px #59b1b6 inset;
}

.preset-card:disabled {
  opacity: 0.55;
  cursor: not-allowed;
}

.preset-card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  width: 100%;
}

.preset-name {
  font-size: 13px;
  font-weight: 600;
  color: #fff;
}

.preset-badge {
  font-size: 10px;
  padding: 2px 6px;
  border-radius: 3px;
  background-color: #3b413f;
  color: #59b1b6;
  white-space: nowrap;
}

.preset-desc {
  margin: 0;
  font-size: 11px;
  line-height: 1.35;
  color: #a5a7a6;
}
</style>
