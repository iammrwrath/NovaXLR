<template>
  <div class="button" style="display: flex" :class="{ selected: isSelected, active: isActive }" @click="handleClick">
    <div class="left_side">
      <span v-show="showCheck" class="check_icon">
        <font-awesome-icon :title="$t('message.common.activeProfile')" v-show="isActive" icon="fa-solid fa-check"/>
      </span>
      <span>{{ label }}</span>
    </div>
    <div ref="right" class="right_side">
      <slot name="right"></slot>
    </div>
  </div>
</template>

<script>
export default {
  name: "ProfileButton",

  props: {
    buttonId: String,
    label: String,
    isActive: Boolean,
    isSelected: Boolean,

    showCheck: {type: Boolean, default: true},
    padding: {type: String, required: false, default: "8px"},
  },

  data() {
    return {
      timeout: null,
    }
  },

  methods: {
    handleClick() {
      let self = this;
      if (!this.timeout) {
        // Emit the first click regardless..
        self.$emit('button-clicked', self.buttonId);

        this.timeout = setTimeout(() => {
          self.timeout = null;
        }, 350);
      } else {
        clearTimeout(this.timeout);
        this.timeout = null;
        this.$emit('button-double-clicked', this.buttonId);
      }
    },
  },

  computed: {
    right_width: function () {
      return this.$refs.right.clientWidth + "px";
    }
  }

}
</script>

<style scoped>
.button {
  box-sizing: border-box;
  width: calc(100% - 16px);
  margin: 2px 8px;
  padding: v-bind(padding);
  text-align: left;
  color: #cbd5e1;
  border-radius: 8px;
  border: 1px solid transparent;
  cursor: pointer;
  transition: all 0.15s ease;
}

.button:hover:not(.active):not(.selected) {
  background-color: rgba(255, 255, 255, 0.05);
  color: #f8fafc;
}

.selected:not(.active) {
  background: rgba(14, 165, 233, 0.14);
  border: 1px solid rgba(56, 189, 248, 0.4);
  color: #f8fafc;
}

.active {
  background: linear-gradient(90deg, #06b6d4 0%, #38bdf8 100%);
  border: 1px solid rgba(255, 255, 255, 0.28);
  color: #081826;
  font-weight: 600;
  box-shadow: 0 0 16px rgba(14, 165, 233, 0.35);
}

.check_icon {
  width: 20px;
  display: inline-block;
  color: #22d3ee;
}

.active .check_icon {
  color: #081826;
}

.button:first-child {
  margin-top: 2px;
}

.button:last-child {
  margin-bottom: 2px;
}

.left_side {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  width: calc(100% - v-bind(right_width));
}

.right_side {
}


</style>
