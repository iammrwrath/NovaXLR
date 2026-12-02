<template>
  <CenteredContainer class="system-wrap">
    <GroupContainer :title="$t('message.system.title')" class="system-group">
      <div class="buttons">
        <div class="sys-card"><MicSetupButton /><span class="sub">Calibrate your microphone input and levels</span></div>
        <div class="sys-card"><DeviceSettingsButton /><span class="sub">Hardware behaviour, mute and sampler options</span></div>
        <div class="sys-card"><SettingsButton /><span class="sub">App preferences, language and daemon settings</span></div>
        <div class="sys-card"><AppUpdateButton /><span class="sub">Check for and install NovaXLR updates</span></div>
        <div class="sys-card"><ShutdownButton /><span class="sub">Shutdown and wake behaviour for your device</span></div>
        <div class="sys-card"><AboutButton /><span class="sub">Version, credits and project information</span></div>
        <div class="sys-card"><LicenseButton /><span class="sub">Open-source licences and attributions</span></div>
        <div class="sys-card"><HelpButton /><span class="sub">Documentation and community support</span></div>
        <div class="sys-card"><FirmwareUpdateButton /><span class="sub">Update your GoXLR firmware</span></div>
        <div v-if="store.getDeviceCount() > 1" class="sys-card"><SwitchDeviceButton /><span class="sub">Switch between connected devices</span></div>
      </div>
    </GroupContainer>
  </CenteredContainer>
</template>

<script>
import MicSetupButton from "@/components/sections/system/modals/MicSetupButton.vue";
import CenteredContainer from "@/components/containers/CenteredContainer.vue";
import GroupContainer from "@/components/containers/GroupContainer.vue";
import LicenseButton from "@/components/sections/system/modals/LicenseButton.vue";
import AboutButton from "@/components/sections/system/modals/AboutButton.vue";
import SettingsButton from "@/components/sections/system/modals/SettingsButton.vue";
import HelpButton from "@/components/sections/system/HelpButton.vue";
import ShutdownButton from "@/components/sections/system/modals/PowerButton.vue";
import DeviceSettingsButton from "@/components/sections/system/modals/DeviceSettingsButton.vue";
import SwitchDeviceButton from "@/components/sections/system/modals/SwitchDeviceButton.vue";
import {store} from "@/store";
import FirmwareUpdateButton from "@/components/sections/system/modals/FirmwareUpdateButton.vue";
import AppUpdateButton from "@/components/sections/system/modals/AppUpdateButton.vue";

export default {
  name: "SystemComponent",
  computed: {
    store() {
      return store
    }
  },
  components: {
    AppUpdateButton,
    FirmwareUpdateButton,
    SwitchDeviceButton,
    DeviceSettingsButton,
    ShutdownButton,
    HelpButton,
    SettingsButton,
    AboutButton,
    LicenseButton,
    GroupContainer,
    CenteredContainer,
    MicSetupButton
  },
}
</script>

<style scoped>
.system-wrap {
  align-items: center;
  justify-content: center;
}

.system-group {
  width: auto;
  max-width: 100%;
}

.buttons {
  display: flex;
  flex-direction: row;
  gap: 14px;
  justify-content: center;
  align-items: stretch;
  flex-wrap: nowrap;
  padding: 8px 4px;
}

.sys-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  gap: 10px;
  width: 130px;
  flex-shrink: 0;
  padding: 14px 10px;
  background: rgba(15, 20, 30, 0.7);
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 12px;
  box-sizing: border-box;
  min-width: 0;
}

.sys-card .sub {
  font-size: 0.75rem;
  line-height: 1.3;
  color: #94a3b8;
}
</style>