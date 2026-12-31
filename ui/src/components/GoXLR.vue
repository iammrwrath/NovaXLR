<template>
  <div id="main">
    <DeviceSelector v-if="!isDeviceSet()"/>
    <template v-if="isDeviceSet()">
      <h1 class="screenreader-only"> {{ $t('message.navigation.accessibilityProfileSection') }}</h1>
      <div class="top-row">
        <div class="top-profiles">
          <FileTabs/>
        </div>
        <div class="top-visualiser">
          <div class="visualiser-title">GoXLR Hardware Visualiser</div>
          <div class="telemetry-hud">
            <div class="chip"><span class="chip-label">Profile</span><span class="chip-value">{{ telemetryProfile() }}</span></div>
            <div class="chip"><span class="chip-label">Mic Profile</span><span class="chip-value">{{ telemetryMicProfile() }}</span></div>
            <div class="chip" :title="telemetryDeviceFull()"><span class="chip-label">Device</span><span class="chip-value">{{ telemetryDevice() }}</span></div>
            <div class="chip"><span class="chip-label">Status</span><span class="chip-value"><span class="status-dot"></span>Connected</span></div>
          </div>
          <div class="visualiser-center" aria-hidden="true">
            <GoXLRVisualiser :highlighted-areas="this.visualiserHighlightAreas" @area-click="onAreaClicked"/>
          </div>
        </div>
      </div>

      
      <h1 class="sr-only">{{ $t('message.navigation.accessibilityDeviceSection') }}</h1>
      <Tabs class="device-tabs-component" ref="device-tabs" @on-change="onTabChange" :label="$t('message.navigation.accessibilityDeviceSection')">
        <Tab id="mic" :name="$t('message.navigation.microphone')">
          <Mic/>
        </Tab>
        <Tab id="mixer" :name="$t('message.navigation.mixer')" selected>
          <ContentContainer>
            <Mixer/>
          </ContentContainer>
        </Tab>
        <Tab id="configuration" :name="$t('message.navigation.configuration')">
          <ContentContainer>
            <CenteredContainer class="config-grid">
              <Faders ref="faders" @on-fader-channel-change="onFaderChannelChange"/>
              <Cough/>
              <ButtonMappings/>
            </CenteredContainer>
          </ContentContainer>
        </Tab>
        <Tab id="effects" :name="$t('message.navigation.effects')">
          <EffectsTab ref="effects" @on-effect-preset-change="onEffectPresetChange"/>
        </Tab>
        <Tab id="sampler" v-if="!isDeviceMini()" :name="$t('message.navigation.sampler')">
          <ContentContainer>
            <SamplerTab ref="sampler" @on-sample-bank-change="onSampleBankChange"/>
          </ContentContainer>
        </Tab>
        <Tab id="soundboard" name="Soundboard">
          <ContentContainer>
            <SoundboardTab/>
          </ContentContainer>
        </Tab>
        <Tab id="lighting" :name="$t('message.navigation.lighting')">
          <LightingTab ref="lighting" @on-lighting-changed="onLightingDataChange"/>
        </Tab>
        <Tab id="routing" :name="$t('message.navigation.routing')">
          <ContentContainer>
            <Routing/>
          </ContentContainer>
        </Tab>
        <Tab id="system" :name="$t('message.navigation.system')">
          <ContentContainer>
            <SystemComponent/>
          </ContentContainer>
        </Tab>
      </Tabs>
    </template>
    <VersionCheck @firmware-click="onFirmwareClicked" />
    <Language v-if="!utilitySupportsLanguages()" />
    <A11yNotifications/>

    <AccessibleModal id="firmware_update_progress_modal" ref="firmware_update_progress_modal" width="620px" :show_footer=false :show_close=false>
      <template v-slot:title>{{$t('message.system.firmwareUpdate.title')}}</template>

      <div v-if="getFirmwareUpdateState() == 'Pause'">
        {{ $t('message.system.firmwareUpdate.updatePaused', {version: getFirmwareTargetVersion()}) }}

        <ProgressBar
            :progress="getUpdateProgress()"
            :status_message="getFirmwareUpdateStateLocalized()"
            status_position="top"
        />

        <div class="modalButtonBox">
          <button @click="continueFirmwareUpdate">{{$t('message.modalButtons.continue')}}</button>
          <button @click="completeFirmwareUpdate" class="cancel">{{$t('message.modalButtons.cancel')}}</button>
        </div>
      </div>

      <div v-else-if="getFirmwareUpdateState() == 'Complete'">
        {{ $t('message.system.firmwareUpdate.completed') }}

        <ProgressBar
            :progress="getUpdateProgress()"
            :status_message="getFirmwareUpdateStateLocalized()"
            status_position="top"
        />

        <div class="modalButtonBox">
          <button @click="completeFirmwareUpdate" class="close">{{$t('message.modalButtons.close')}}</button>
        </div>
      </div>

      <div v-else-if="getFirmwareUpdateState() == 'Failed'">
        {{ $t('message.system.firmwareUpdate.failed') }}

        <ProgressBar
            :progress="getUpdateProgress()"
            :status_message="getFirmwareUpdateStateLocalized()"
            status_position="top"
        />

        <div class="modalButtonBox">
          <button @click="completeFirmwareUpdate" class="close">{{$t('message.modalButtons.close')}}</button>
        </div>
      </div>

      <div v-else>
        {{ $t('message.system.firmwareUpdate.updateInProgress') }}

        <ProgressBar
            :progress="getUpdateProgress()"
            :status_message="getFirmwareUpdateStateLocalized()"
            status_position="top"
        />
      </div>

      <!--<textarea :value="JSON.stringify(firmwareUpdateStatus, null, 2)"></textarea>-->

    </AccessibleModal>
  </div>
</template>

<script>
import A11yNotifications from "./A11yNotifications.vue";
import Faders from "./sections/Faders.vue";
import Mixer from "./sections/Mixer.vue";
import Tabs from "@/components/tabs/Tabs.vue";
import Tab from "@/components/tabs/Tab.vue";
import Routing from "@/components/sections/Routing.vue";
import Mic from "@/components/sections/Mic.vue";
import DeviceSelector from "@/components/sections/DeviceSelector.vue";
import {store} from "@/store";
import Cough from "@/components/sections/Cough.vue";
import ButtonMappings from "@/components/sections/ButtonMappings.vue";
import {runWebsocket, websocket} from "@/util/sockets";
import SystemComponent from "@/components/sections/System.vue";
import FileTabs from "@/components/sections/files/FileTabs.vue";
import EffectsTab from "@/components/sections/EffectsTab.vue";
import {isDeviceMini} from "@/util/util";
import LightingTab from "@/components/sections/lighting/LightingTab.vue";
import SamplerTab from "@/components/sections/SamplerTab.vue";
import SoundboardTab from "@/components/sections/SoundboardTab.vue";
import ContentContainer from "@/components/containers/ContentContainer.vue";
import CenteredContainer from "@/components/containers/CenteredContainer.vue";
import GoXLRVisualiser from "@/components/visualisation/GoXLRVisualiser.vue";
import VersionCheck from "@/components/VersionCheck.vue";
import {HighlightArea} from "@/components/visualisation/VisualiserHelper";
import Language from "@/components/Language.vue";
import AccessibleModal from "@/components/design/modal/AccessibleModal.vue";
import ProgressBar from "@/components/design/ProgressBar.vue";

export default {
  name: "GoXLR",
  expose: ['openFirmwareUpdateProgressModal'],
  components: {
    ProgressBar,
    AccessibleModal,
    Language,
    VersionCheck,
    GoXLRVisualiser,
    A11yNotifications,
    CenteredContainer,
    ContentContainer,
    SamplerTab,
    SoundboardTab,
    LightingTab,
    EffectsTab,
    FileTabs,
    SystemComponent,
    Cough,
    ButtonMappings,
    DeviceSelector,
    Routing,
    Tab,
    Tabs,
    Mixer,
    Faders,
    Mic,
  },

  computed: {
    HighlightArea() {
      return HighlightArea
    },
    firmwareUpdateStatus() {
      const updateState = store.status.firmware;

      if (this.$refs.firmware_update_progress_modal === undefined)
        return updateState;

      // open progress modal if there is an update in progress
      const isPerformingUpdate = updateState !== undefined && Object.keys(updateState).length > 0;
      if (isPerformingUpdate && !this.$refs.firmware_update_progress_modal.isOpen()) {
        this.$refs.firmware_update_progress_modal.openModal(undefined, undefined);
      } else if (!isPerformingUpdate && this.$refs.firmware_update_progress_modal.isOpen()){
        this.$refs.firmware_update_progress_modal.closeModal();
      }

      return updateState;
    }
  },

  data() {
    return {
      visualiserHighlightAreas: [],
    }
  },

  methods: {
    isDeviceMini,
    telemetryProfile() {
      const d = store.getActiveDevice();
      return (d && d.profile_name) ? d.profile_name : '-';
    },
    telemetryMicProfile() {
      const d = store.getActiveDevice();
      return (d && d.mic_profile_name) ? d.mic_profile_name : '-';
    },
    telemetryDevice() {
      return isDeviceMini() ? 'GoXLR Mini' : 'GoXLR';
    },
    telemetryDeviceFull() {
      const base = isDeviceMini() ? 'GoXLR Mini' : 'GoXLR';
      const serial = store.getActiveSerial();
      return serial ? `${base} · ${serial}` : base;
    },

    loadLocale() {
      if (!this.utilitySupportsLanguages()) {
        return;
      }

      // Load up the Locale..
      let locale = store.getConfig().locale.system_locale;
      if (store.getConfig().locale.user_locale !== null) {
        locale = store.getConfig().locale.user_locale;
      }
      this.$i18n.locale = locale;
    },

    utilitySupportsLanguages() {
      if (!store.isConnected()) {
        return false;
      }

      if (store.getConfig() == undefined) {
        return false;
      }

      return store.getConfig().hasOwnProperty("locale");
    },

    isDeviceSet() {
      let ready = store.hasActiveDevice() && store.isConnected();
      return ready;
    },

    onTabChange(tab) {
      let id = tab.id;
      if (id === "configuration") {
        this.visualiserHighlightAreas = [
          HighlightArea.COUGH,
          HighlightArea.CHANNEL_A
        ];
      } else if (id === "effects" && this.$refs.effects) {
        // This one comes initially from the store...
        const preset = this.$refs.effects.getActivePreset?.();
        this.visualiserHighlightAreas = preset
          ? [HighlightArea[`EFFECTS_PRESET${preset.slice(-1)}`]]
          : [];
      } else if (id === "sampler" && this.$refs.sampler) {
        this.visualiserHighlightAreas = [
          HighlightArea[`SAMPLER_BANK_${this.$refs.sampler.activeBank}`]
        ];
      } else {
        this.visualiserHighlightAreas = []
      }
    },

    onFaderChannelChange(activeChannel) {
      this.visualiserHighlightAreas[this.visualiserHighlightAreas.length - 1] = HighlightArea[`CHANNEL_${activeChannel}`];
    },

    onEffectPresetChange(activePreset) {
      this.visualiserHighlightAreas = [HighlightArea[`EFFECTS_PRESET${activePreset.slice(-1)}`]];
    },

    onSampleBankChange(activeBank) {
      this.visualiserHighlightAreas = [HighlightArea[`SAMPLER_BANK_${activeBank}`]];
    },

    onLightingDataChange() {
      let lightingData = this.$refs.lighting.getNodes();

      // mixer channels
      if (lightingData[0] === "mixer")
        this.visualiserHighlightAreas = [HighlightArea[`CHANNEL_${lightingData[1]}`]];

      // effect presets
      else if (lightingData[0] === "effects")
        this.visualiserHighlightAreas = [HighlightArea[`EFFECTS_PRESET${lightingData[1].slice(-1)}`]];

      // sampler banks
      else if (lightingData[0] === "sampler")
        this.visualiserHighlightAreas = [HighlightArea[`SAMPLER_BANK_${lightingData[1].slice(-1)}`]];

      // cough
      else if (lightingData[0] === "cough")
        this.visualiserHighlightAreas = [HighlightArea.COUGH];

      // nothing
      else this.visualiserHighlightAreas = [];
    },

    onFirmwareClicked() {
      if (store.getActiveDevice() === null || store.getActiveDevice() === undefined) {
        // This should never happen, the message only shows if there's an active device!
        return;
      }
      this.loadSystemTab();
    },

    onAreaClicked(area) {
      if (area.alt) {
        // All right click behaviour is handled by the Lighting Tab (saves sub-tab headaches)
        this.$refs["device-tabs"].selectTabById("lighting");
        this.$nextTick(() => this.$refs.lighting.activateArea(area.area));
        return;
      }

      switch (area.area) {
        case HighlightArea.COUGH: {
          this.loadConfigurationTab();
          break;
        }
        case HighlightArea.CHANNEL_A:
          this.loadConfigurationTab("A");
          break;
        case HighlightArea.CHANNEL_B:
          this.loadConfigurationTab("B");
          break;
        case HighlightArea.CHANNEL_C:
          this.loadConfigurationTab("C");
          break;
        case HighlightArea.CHANNEL_D: {
          this.loadConfigurationTab("D");
          break;
        }
        case HighlightArea.SAMPLER_BANK_A: {
          this.loadSampleBank("A");
          break;
        }
        case HighlightArea.SAMPLER_BANK_B: {
          this.loadSampleBank("B");
          break;
        }
        case HighlightArea.SAMPLER_BANK_C: {
          this.loadSampleBank("C");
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

    loadConfigurationTab(channel = undefined) {
      this.$refs['device-tabs'].selectTabById("configuration");
      if (channel !== undefined) {
        this.$nextTick(() => {
          this.$refs.faders.channelChanged(channel);
        });
      }
    },

    loadSampleBank(bank) {
      this.$refs['device-tabs'].selectTabById("sampler");
      this.$nextTick(() => {
        this.$refs.sampler.setActiveBank(bank);
      })
    },

    loadEffectsTab(preset) {
      this.$refs['device-tabs'].selectTabById("effects");
      this.$nextTick(() => {
        this.$refs.effects.onEffectSelectionChange(preset);
      });
    },

    loadSystemTab() {
      this.$refs['device-tabs'].selectTabById("system");
    },

    getFirmwareUpdateState() {
      if (this.firmwareUpdateStatus === undefined)
        return false;

      const firstDevice = Object.values(store.status.firmware)[0];
      if (firstDevice === undefined)
        return false;

      if (typeof firstDevice.state === "string")
        return firstDevice.state;

      return Object.keys(firstDevice.state)[0];
    },

    getFirmwareUpdateStateLocalized() {
      const state = this.getFirmwareUpdateState();
      if (state === false) return "";

      return this.$t(`message.system.firmwareUpdate.progress.${state[0].toLowerCase() + state.slice(1)}`) ;
    },

    continueFirmwareUpdate() {
      if (this.firmwareUpdateStatus  === undefined)
        return false;

      const firstDeviceSerial = Object.keys(store.status.firmware)[0];
      websocket.continue_firmware_update(firstDeviceSerial);
    },

    completeFirmwareUpdate() {
      if (this.firmwareUpdateStatus  === undefined)
        return false;

      const firstDeviceSerial = Object.keys(store.status.firmware)[0];
      websocket.clear_firmware_state(firstDeviceSerial);
    },

    getUpdateProgress() {
      if (this.firmwareUpdateStatus  === undefined)
        return 0;

      if (this.getFirmwareUpdateState() === "Complete")
        return 100;

      const firstDevice = Object.values(store.status.firmware)[0];
      if (firstDevice === undefined)
        return 0;

      return firstDevice.progress;
    },

    getFirmwareTargetVersion() {
      if (this.firmwareUpdateStatus  === undefined)
        return this.$t('message.common.unknown');

      if (this.getFirmwareUpdateState() !== "Pause")
        return this.$t('message.common.unknown');

      const firstDevice = Object.values(store.status.firmware)[0];
      const firmwareInfo = firstDevice.state["Pause"];
      return firmwareInfo.version.join('.');
    }
  },

  created() {
    runWebsocket();
  },

  mounted() {
    store.onConnected(() => {
      this.loadLocale();
    });
  }
};
</script>

<style>
.screenreader-only, .sr-only {
  position: absolute;
  left: -10000px;
  top: auto;
  width: 1px;
  height: 1px;
  overflow: hidden;
}

#main {
  width: 100%;
  height: 100%;
  font-size: 10.5pt;
  color: var(--text-main);
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
  box-sizing: border-box;
}

.top-row {
  display: flex;
  flex-direction: row;
  gap: 14px;
  align-items: stretch;
  margin-bottom: 0;
  padding: 4px 18px 12px;
  width: 100%;
  flex: 1 1 0;
  min-height: 220px;
  box-sizing: border-box;
}

.top-profiles {
  flex: 0 0 clamp(240px, 23vw, 330px);
  width: clamp(240px, 23vw, 330px);
  display: flex;
  flex-direction: column;
  min-height: 0;
  height: 100%;
}

.top-visualiser {
  position: relative;
  flex: 1;
  min-width: 0;
  height: 100%;
  margin: 0;
  display: flex;
  flex-direction: row;
  align-items: center;
  justify-content: center;
  gap: clamp(12px, 1.5vw, 24px);
  background: rgba(18, 25, 38, 0.72);
  border: 1px solid rgba(255, 255, 255, 0.09);
  border-radius: 14px;
  padding: clamp(12px, 1.4vh, 18px) clamp(14px, 1.8vw, 24px);
  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.35);
  backdrop-filter: blur(10px);
  box-sizing: border-box;
  overflow: hidden;
}

.visualiser-title {
  position: absolute;
  top: 14px;
  left: 18px;
  font-size: 0.92rem;
  font-weight: 500;
  color: #e2e8f0;
  letter-spacing: 0.01em;
  pointer-events: none;
  z-index: 2;
}

.visualiser-center {
  display: flex;
  align-items: center;
  justify-content: center;
  flex: 1 1 auto;
  width: 100%;
  height: 100%;
  min-height: 0;
  min-width: 0;
  padding-top: 14px;
  box-sizing: border-box;
  order: 1;
}

.telemetry-hud {
  flex: 0 0 auto;
  order: 2;
  display: flex;
  flex-direction: column;
  align-items: stretch;
  justify-content: center;
  gap: 8px;
  width: 175px;
  pointer-events: auto;
}

.chip {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  gap: 2px;
  padding: 6px 12px;
  background: rgba(12, 18, 30, 0.78);
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 10px;
  width: 100%;
  box-sizing: border-box;
  backdrop-filter: blur(8px);
}

.chip-label {
  font-size: 0.62rem;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: #64748b;
}

.chip-value {
  font-size: 0.82rem;
  font-weight: 600;
  color: #f8fafc;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 100%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.status-dot {
  display: inline-block;
  width: 8px;
  height: 8px;
  margin-right: 6px;
  border-radius: 50%;
  background: #10b981;
  box-shadow: 0 0 8px rgba(16, 185, 129, 0.8);
}

.config-grid {
  display: flex !important;
  flex-direction: row;
  gap: 14px;
  width: 100%;
  height: auto;
  min-height: 0;
  align-items: stretch !important;
  justify-content: safe center;
}

@media (max-width: 1024px) {
  .telemetry-hud {
    display: none;
  }
}

@media (max-height: 760px) {
  .top-row {
    height: clamp(200px, 36vh, 300px);
  }
  .telemetry-hud {
    gap: 4px;
  }
  .chip {
    padding: 3px 8px;
  }
}
.modern-divider {
  height: 1px;
  margin: 6px 0 8px 0;
  flex-shrink: 0;
  background: linear-gradient(90deg, transparent 0%, rgba(255, 255, 255, 0.08) 20%, rgba(14, 165, 233, 0.4) 50%, rgba(255, 255, 255, 0.08) 80%, transparent 100%);
}

.device-tabs-component {
  flex: 1 1 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  width: 100%;
}
</style>

<style scoped>
.modalButtonBox {
  display: flex;
  flex-direction: row;
  justify-content: right;
  gap: 5px;

  button {
    padding: 5px;
    color: #ccc;
    border: 1px solid #CCCCCC;
    background-color: transparent;
    padding: 4px 8px;
    cursor: pointer;

    &:hover {
      color: #fff;
      border-color: #fff;
    }

    &.cancel {
      border-color: #c00;

      &:hover {
        border-color: #ff0000;
      }
    }

    &.close {
      border-color: #417b80;

      &:hover {
        border-color: #59b1b6;
      }
    }
  }
}
</style>