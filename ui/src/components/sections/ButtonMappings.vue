<template>
  <GroupContainer title="Hardware Button Mapping (Mini / Pro)">
    <div class="mapping-grid">
      <!-- Bleep / Cough Button -->
      <div class="mapping-card">
        <div class="mapping-header">
          <span class="mapping-title">Bleep (!@#$) Button</span>
          <span class="mapping-badge">Soundboard</span>
        </div>
        <div class="mapping-row">
          <label>Mode</label>
          <select v-model="bleepMode" @change="applyBleepMapping" class="dark-select">
            <option value="Default">Default (Swear Bleep)</option>
            <option value="SoundboardSample">Trigger Soundboard Sample</option>
          </select>
        </div>
        <div v-if="bleepMode === 'SoundboardSample'" class="mapping-row">
          <label>Sample</label>
          <select v-model="bleepSample" @change="applyBleepMapping" class="dark-select">
            <option disabled value="">Select a sample...</option>
            <option v-for="sample in availableSamples" :key="sample" :value="sample">
              {{ sample }}
            </option>
          </select>
        </div>
      </div>

      <!-- Fader Mute Button -> Voice FX / Random Pool -->
      <div class="mapping-card">
        <div class="mapping-header">
          <span class="mapping-title">Fader Mute → Voice FX</span>
          <span class="mapping-badge fx">Voice FX</span>
        </div>
        <div class="mapping-row">
          <label>Target Button</label>
          <select v-model="selectedFader" class="dark-select">
            <option value="A">Fader A Mute</option>
            <option value="B">Fader B Mute</option>
            <option value="C">Fader C Mute</option>
            <option value="D">Fader D Mute</option>
          </select>
        </div>
        <div class="mapping-row">
          <label>Mode</label>
          <select v-model="faderMode" @change="applyFaderMapping" class="dark-select">
            <option value="Default">Default (Channel Mute)</option>
            <option value="VoiceFxPreset">Toggle Voice FX Preset</option>
            <option value="VoiceFxPool">Random Voice FX Pool</option>
          </select>
        </div>
        <div v-if="faderMode === 'VoiceFxPreset'" class="mapping-row">
          <label>Preset</label>
          <select v-model="faderPreset" @change="applyFaderMapping" class="dark-select">
            <option disabled value="">Select a preset...</option>
            <option v-for="preset in availablePresets" :key="preset" :value="preset">
              {{ preset }}
            </option>
          </select>
        </div>
        <div v-if="faderMode === 'VoiceFxPool'" class="pool-container">
          <div class="pool-label">Select Presets for Random Rotation:</div>
          <div class="pool-list">
            <label v-for="preset in availablePresets" :key="preset" class="pool-item">
              <input type="checkbox" :value="preset" v-model="faderPool" @change="applyFaderMapping" />
              <span>{{ preset }}</span>
            </label>
          </div>
        </div>
      </div>
    </div>
  </GroupContainer>
</template>

<script>
import GroupContainer from "@/components/containers/GroupContainer.vue";
import { store } from "@/store";
import { websocket } from "@/util/sockets";

export default {
  name: "ButtonMappings",
  components: { GroupContainer },
  data() {
    return {
      bleepMode: "Default",
      bleepSample: "",
      selectedFader: "D",
      faderMode: "Default",
      faderPreset: "",
      faderPool: [],
    };
  },
  computed: {
    availableSamples() {
      const files = store.status?.files?.samples;
      if (!files) return [];
      return Object.keys(files).sort();
    },
    availablePresets() {
      const presets = store.status?.files?.presets;
      if (!presets) return [];
      return Object.values(presets).sort();
    },
  },
  methods: {
    applyBleepMapping() {
      let action = "Default";
      if (this.bleepMode === "SoundboardSample" && this.bleepSample) {
        action = { SoundboardSample: this.bleepSample };
      }
      websocket.send_command(store.getActiveSerial(), {
        SetBleepButtonAction: action,
      });
    },
    applyFaderMapping() {
      let action = "Default";
      if (this.faderMode === "VoiceFxPreset" && this.faderPreset) {
        action = { VoiceFxPreset: this.faderPreset };
      } else if (this.faderMode === "VoiceFxPool" && this.faderPool.length > 0) {
        action = { VoiceFxPool: this.faderPool };
      }
      websocket.send_command(store.getActiveSerial(), {
        SetFaderMuteAction: [this.selectedFader, action],
      });
    },
  },
};
</script>

<style scoped>
.mapping-grid {
  display: flex;
  flex-direction: column;
  gap: 10px;
  width: 340px;
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
}

.mapping-card {
  flex: 0 0 auto;
  background: rgba(15, 20, 30, 0.7);
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 10px;
  padding: 12px 14px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.mapping-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.mapping-title {
  font-weight: 600;
  font-size: 0.9rem;
  color: #f8fafc;
}

.mapping-badge {
  font-size: 0.7rem;
  font-weight: 600;
  padding: 2px 8px;
  border-radius: 999px;
  background: rgba(14, 165, 233, 0.15);
  color: #38bdf8;
  border: 1px solid rgba(56, 189, 248, 0.3);
}

.mapping-badge.fx {
  background: rgba(168, 85, 247, 0.15);
  color: #c084fc;
  border-color: rgba(192, 132, 252, 0.3);
}

.mapping-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 10px;
  font-size: 0.82rem;
  color: #cbd5e1;
}

.mapping-row label {
  white-space: nowrap;
  flex-shrink: 0;
}

.dark-select {
  background: #0f172a;
  color: #f8fafc;
  border: 1px solid rgba(255, 255, 255, 0.12);
  border-radius: 6px;
  padding: 5px 8px;
  font-size: 0.82rem;
  flex: 1;
  min-width: 150px;
  max-width: 195px;
}

.pool-container {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.pool-label {
  font-size: 0.78rem;
  color: #94a3b8;
}

.pool-list {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
  gap: 6px;
  max-height: 110px;
  overflow-y: auto;
  padding: 6px;
  background: rgba(0, 0, 0, 0.25);
  border-radius: 6px;
}

.pool-item {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.78rem;
  color: #e2e8f0;
  cursor: pointer;
}
</style>
