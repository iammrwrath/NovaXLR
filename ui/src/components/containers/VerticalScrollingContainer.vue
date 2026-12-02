<script>
export default {
  name: "VerticalScrollingContainer",
  props: {
    maxHeight: { type: String, optional: true, default: "inherit" },
    padding: { type: String, required: false, default: "4px" }
  },

  methods: {
    getMainRef() {
      return this.$refs.scrollRef;
    }
  }
}


</script>

<template>
  <div class="scroll" ref="scrollRef">
    <slot></slot>
  </div>
</template>

<style scoped>
.scroll {
  display: flex;
  flex-direction: column;
  flex-wrap: nowrap;
  gap: 8px;
  flex: 1 1 auto;
  min-height: 0;

  margin-top: 4px;
  margin-bottom: 4px;

  padding: 4px;
  box-sizing: border-box;
  width: 100%;

  max-height: v-bind(maxHeight);

  overflow-x: hidden;
  overflow-y: auto;
}

.scroll::-webkit-scrollbar {
  height: 6px;
  width: 6px;
}

.scroll::-webkit-scrollbar-track {
  background-color: transparent;
}

.scroll::-webkit-scrollbar-thumb {
  background-color: rgba(255, 255, 255, 0.18);
  border-radius: 3px;
}

.scroll::-webkit-scrollbar-thumb:hover {
  background-color: rgba(255, 255, 255, 0.35);
}
</style>

