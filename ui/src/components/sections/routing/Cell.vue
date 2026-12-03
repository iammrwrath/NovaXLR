<template>
  <td>
    <div @click="clicked" role="checkbox" :aria-valuenow="enabled" :aria-label="`Routing from ${input} to ${output}`"
         :aria-checked="enabled" tabindex="0" :class="{ disabled: cellDisabled, active: enabled && !cellDisabled }" :aria-disabled="cellDisabled">
      <font-awesome-icon v-if="enabled" icon="fa-solid fa-square-check"/>
    </div>
  </td>
</template>

<script>
export default {
  name: "RoutingCell",

  props: {
    input: String,
    output: String,
    enabled: Boolean,
    orange: {type: Boolean, required: false, default: false},
    cellDisabled: {type: Boolean, required: false, default: false}
  },

  computed: {
    textColour() {
      if (this.orange) {
        return "#f97316";
      }
      return "#22d3ee";
    }
  },

  methods: {
    clicked() {
      if (!this.cellDisabled) {
        this.$emit('clicked', this.output, this.input);
      }
    }
  }
}
</script>

<style scoped>
td {
  padding: 0;
}

div {
  text-align: center;
  font-size: 18px;
  color: v-bind(textColour);
  background-color: rgba(12, 18, 30, 0.65);
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 6px;
  margin: 0;
  position: relative;
  height: 30px;
  min-width: 56px;
  cursor: pointer;
  transition: all 0.15s ease;
}

div.active {
  border-color: rgba(34, 211, 238, 0.3);
  background-color: rgba(14, 165, 233, 0.08);
}

div.disabled {
  background-color: rgba(10, 14, 24, 0.45);
  border-color: rgba(255, 255, 255, 0.03);
  cursor: not-allowed;
  opacity: 0.35;
}

div.disabled:hover {
  background-color: rgba(10, 14, 24, 0.45);
}

/* Force SVG to center of the Cell */
div svg {
  position: absolute;
  top: 50%;
  transform: translateY(-50%);
  left: 0;
  right: 0;
  margin: auto;
  text-align: center;
  filter: drop-shadow(0 0 6px rgba(34, 211, 238, 0.65));
}

div:hover:not(.disabled) {
  background-color: rgba(24, 34, 54, 0.85);
  border-color: rgba(34, 211, 238, 0.45);
}
</style>
