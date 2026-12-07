<script>
import Mixer from "@/components/sections/lighting/subTabs/LightingMixer.vue";
import Effects from "@/components/sections/lighting/subTabs/LightingEffects.vue";
import Sampler from "@/components/sections/lighting/subTabs/LightingSampler.vue";
import Cough from "@/components/sections/lighting/subTabs/LightingCough.vue";
import Global from "@/components/sections/lighting/subTabs/LightingGlobal.vue";

import {isDeviceMini} from "@/util/util";
import CenteredContainer from "@/components/containers/CenteredContainer.vue";
import {shallowRef} from "vue";
import {HighlightArea} from "@/components/visualisation/VisualiserHelper";

// We need to shallowRef these to avoid overheads..
const LightingMixer = shallowRef(Mixer);
const LightingEffects = shallowRef(Effects);
const LightingSampler = shallowRef(Sampler);
const LightingCough = shallowRef(Cough);
const LightingGlobal = shallowRef(Global);


export default {
  emits: ["on-lighting-changed"],

  name: "LightingTab",
  components: {
    CenteredContainer,
    LightingMixer,
    LightingEffects,
    LightingSampler,
    LightingCough,
    LightingGlobal,
  },

  data() {
    return {
      tabs: [
        {
          id: "global",
          type: LightingGlobal,
          display: "message.navigation.lightingGlobal",
        },
        {
          id: "mixer",
          type: LightingMixer,
          display: "message.navigation.lightingMixer",
        },
        {
          id: "effects",
          type: LightingEffects,
          display: "message.navigation.lightingEffects",
        },
        {
          id: "sampler",
          type: LightingSampler,
          display: "message.navigation.lightingSampler",
        },
        {
          id: "cough",
          type: LightingCough,
          display: "message.navigation.lightingCough",
        },
      ],

      currentTab: {
        id: "global",
        type: LightingGlobal,
        display: "message.navigation.lightingGlobal",
      },
    }
  },

  methods: {
    activateArea(area) {
      switch (area) {
        case HighlightArea.COUGH: {
          this.loadCoughTab();
          break;
        }
        case HighlightArea.CHANNEL_A:
          this.loadFaderTab("A");
          break;
        case HighlightArea.CHANNEL_B:
          this.loadFaderTab("B");
          break;
        case HighlightArea.CHANNEL_C:
          this.loadFaderTab("C");
          break;
        case HighlightArea.CHANNEL_D: {
          this.loadFaderTab("D");
          break;
        }
        case HighlightArea.SAMPLER_BANK_A: {
          this.loadSampleBank("SamplerSelectA");
          break;
        }
        case HighlightArea.SAMPLER_BANK_B: {
          this.loadSampleBank("SamplerSelectB");
          break;
        }
        case HighlightArea.SAMPLER_BANK_C: {
          this.loadSampleBank("SamplerSelectC");
          break;
        }
        case HighlightArea.EFFECTS_PRESET1: {
          this.loadEffectsTab("Preset1");
          break;
        }
        case HighlightArea.EFFECTS_PRESET2: {
          this.loadEffectsTab("Preset2");
          break;
        }
        case HighlightArea.EFFECTS_PRESET3: {
          this.loadEffectsTab("Preset3");
          break;
        }
        case HighlightArea.EFFECTS_PRESET4: {
          this.loadEffectsTab("Preset4");
          break;
        }
        case HighlightArea.EFFECTS_PRESET5: {
          this.loadEffectsTab("Preset5");
          break;
        }
        case HighlightArea.EFFECTS_PRESET6: {
          this.loadEffectsTab("Preset6");
          break;
        }
      }
    },

    loadCoughTab() {
        this.setTab(this.getTabById("cough"));
    },

    loadFaderTab(channel) {
      this.setTab(this.getTabById("mixer"));
        this.$nextTick(() => {
          this.$refs.component.onChannelSelectionChange(channel);
        });
    },

    loadSampleBank(bank) {
      this.setTab(this.getTabById("sampler"))
      this.$nextTick(() => {
        this.$refs.component.onButtonSelectionChange(bank);
      })
    },

    loadEffectsTab(preset) {
      this.setTab(this.getTabById("effects"));
      this.$nextTick(() => {
        this.$refs.component.setActivePreset(preset);
      });
    },

    getTabById(id) {
      return this.tabs.find((tab) => tab.id === id);
    },

    getTabs() {
      return isDeviceMini() ? [this.getTabById("global"), this.getTabById("mixer"), this.getTabById("cough")] : this.tabs;
    },
    onTabKeydown(event) {
      const tabs = this.getTabs();
      const activeTab = this.currentTab;
      const activeTabIndex = tabs.indexOf(activeTab);
      let nextTab;

      if (event.key === "ArrowRight" || event.key === "ArrowDown") {
        nextTab = tabs[(activeTabIndex + 1) % tabs.length];
        //explanation: if activeTabIndex is 0, then 0+1 % 3 = 1, so nextTab is tabs[1]
      } else if (event.key === "ArrowLeft" || event.key === "ArrowUp") {
        nextTab =
            tabs[(activeTabIndex - 1 + tabs.length) % tabs.length];
        //explanation: if activeTabIndex is 0, then 0-1+3 % 3 = 2, so nextTab is tabs[2]
      } else if (event.key === "Home") {
        nextTab = tabs[0];
      } else if (event.key === "End") {
        nextTab = tabs[tabs.length - 1];
      }

      if (nextTab) {
        this.setTab(nextTab);

        //we need a ref on the button element to focus it
        this.$refs[nextTab.id][0].focus();
      }
    },
    setTab(tab) {
      this.currentTab = tab;
      this.$nextTick(() => this.$emit("on-lighting-changed"));
    },
    navUpdated() {
      this.$nextTick(() => this.$emit("on-lighting-changed"));
    },
    getNodes() {
      return [this.currentTab.id].concat(this.$refs.component.getNodes());
    }
  },

  mounted() {
    this.currentTab = this.getTabById("global");
  }
}
</script>

<template>
  <div class="lighting-stage">
    <CenteredContainer class="sections" role="tablist" :aria-label="$t('message.navigation.accessibilityLightingSection')">
      <button v-for="tab in getTabs()" :key="tab.id" :class="['button', { active: currentTab === tab }]"
              @click="setTab(tab)" role="tab" :aria-selected="currentTab === tab" :aria-controls="tab.id"
              :tabindex="currentTab === tab ? 0 : -1" :ref="tab.id" @keydown="onTabKeydown">
        {{ $t(tab.display) }}
      </button>
    </CenteredContainer>
    <div class="lighting-content">
      <component @nav-updated="navUpdated" ref="component" :is="currentTab.type" role="tabpanel" :aria-label="currentTab.display"/>
    </div>
  </div>
</template>

<style scoped>
.lighting-stage {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  justify-content: flex-start;
  width: 100%;
  height: 100%;
  gap: 12px;
  padding: 2px 18px 16px;
  box-sizing: border-box;
  overflow-x: auto;
  overflow-y: auto;
}

.lighting-content {
  display: flex;
  flex: 1 1 0;
  align-items: stretch;
  justify-content: safe center;
  min-height: 0;
  height: auto;
}

.sections {
  gap: 6px;
  background: rgba(16, 22, 34, 0.78);
  border: 1px solid rgba(255, 255, 255, 0.09);
  border-radius: 999px;
  padding: 4px 6px;
  width: 100%;
  max-width: none;
  box-sizing: border-box;
  backdrop-filter: blur(10px);
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.25);
}

.button {
  flex: 1 1 0;
  min-width: 90px;
  padding: 7px 14px;
  margin-top: 0;
  color: #94a3b8;
  background-color: transparent;
  border: 1px solid transparent;
  border-radius: 999px;
  cursor: pointer;
  font-weight: 500;
  font-size: 0.88rem;
  transition: all 0.2s ease;
}

.button:not(.active):hover {
  background-color: rgba(255, 255, 255, 0.06);
  color: #f8fafc;
}

.button.active {
  color: #081826;
  font-weight: 600;
  background: linear-gradient(90deg, #06b6d4 0%, #38bdf8 100%);
  border-color: rgba(255, 255, 255, 0.28);
  box-shadow: 0 0 16px rgba(14, 165, 233, 0.45);
}
</style>
