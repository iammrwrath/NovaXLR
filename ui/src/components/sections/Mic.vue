<template>
  <div class="mic-tab-container">
    <div class="mic-profiles-section">
      <MicProfileHandler />
    </div>
    <div class="mic-content-section">
      <ContentContainer class="mic-grid" :no-left-pad="true">
        <ContentBox>
          <MicSetupButton @mic-setup-open="mic_open" />
        </ContentBox>
        <Gate ref="gate" />
        <Equaliser/>
        <Compressor/>
        <MicExtra />
      </ContentContainer>
    </div>
  </div>
</template>

<script>
import Gate from "./mic/Gate.vue";
import Equaliser from "./mic/Equalizer.vue";
import Compressor from "./mic/Compressor.vue";
import MicExtra from "./mic/MicExtra.vue";
import MicProfileHandler from "@/components/profiles/handlers/MicProfileHandler.vue";
import MicSetupButton from "@/components/sections/system/modals/MicSetupButton.vue";
import ContentBox from "@/components/ContentBox.vue";
import ContentContainer from "@/components/containers/ContentContainer.vue";

export default {
  name: "MicSections",
  components: {
    ContentContainer,
    ContentBox, MicSetupButton, MicProfileHandler, MicExtra, Compressor, Equaliser, Gate},

  methods: {
    mic_open: function() {
      this.$refs.gate.force_stop_graph();
    }
  }
}
</script>

<style scoped>
.mic-tab-container {
  display: flex;
  flex-direction: row;
  width: 100%;
  height: 100%;
  min-height: 0;
  padding: clamp(10px, 1.5vh, 16px) clamp(12px, 2vw, 24px);
  gap: 16px;
  align-items: safe center;
  justify-content: safe center;
  overflow-x: auto;
  overflow-y: auto;
  box-sizing: border-box;
}

.mic-profiles-section {
  flex: 0 0 clamp(210px, 18vw, 250px);
  width: clamp(210px, 18vw, 250px);
  height: auto;
  min-height: 300px;
  padding: 0;
  box-sizing: border-box;
  overflow: visible;
  display: flex;
  flex-direction: column;
}

.mic-content-section {
  flex: 0 0 auto;
  height: auto;
  min-height: 300px;
  min-width: 0;
  display: flex;
  flex-direction: row;
  align-items: stretch;
}

.mic-grid {
  padding: 0 !important;
  overflow: visible !important;
  height: 100%;
}
</style>
