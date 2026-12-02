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
  gap: 16px;
  align-items: stretch;
  box-sizing: border-box;
}

.mic-profiles-section {
  flex: 0 0 260px;
  width: 260px;
  min-height: 0;
  padding: 20px 0 20px 8px;
  box-sizing: border-box;
  overflow-y: auto;
  overflow-x: hidden;
  position: sticky;
  top: 0;
}

.mic-content-section {
  flex: 1 1 auto;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
}

/* Equaliser always gets its own full-width row */
.mic-grid > :nth-child(3) {
  grid-column: 1 / -1;
}
</style>
