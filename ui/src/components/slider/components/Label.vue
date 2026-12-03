<template>
  <div class="labelText">
    {{ title }}
  </div>
</template>

<script>
export default {
  name: "SliderLabel",

  props: {
    title: String,
    textColour: { type: String, required: false, default: "#fff" },
  }
}
</script>

<style scoped>
  .labelText {
    padding: 6px 4px 8px;
    color: v-bind(textColour);

    height: 18px;
    font-size: 0.82rem;
    font-weight: 500;

    text-align: center;
    white-space: nowrap;
  }
</style>
