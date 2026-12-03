<script>
export default {
  name: "GroupContainer",
  props: {
    label: String,
    title: String,
    level: {
      type: Number,
      default: 2
    },
    role: {
      type: String,
      default: "region"
    },

    sidePadding: {type: String, required: false, default: "24px"}
  },

  data() {
    return {
      observer: null,
      width: 0,
    }
  },

  mounted() {
    if (this.$refs.right) {
      this.observer = new ResizeObserver(() => {
        if (this.$refs.right !== null) {
          this.width = this.$refs.right.clientWidth;
        }
      });
      this.observer.observe(this.$refs.right);
    }
  },

  beforeUnmount() {
    if (this.observer) {
      this.observer.disconnect();
    }
  },

  computed: {
    rightWidth() {
      if (this.width === 0) {
        return "0px";
      }
      return (this.width + 2) + "px";
    }
  }
}
</script>

<template>
  <div class="container" :role="role" :aria-label="label || title || ''">
    <div class="group-header" v-if="(title !== '' && title !== undefined) || $slots.right">
      <div v-if="title !== '' && title !== undefined" class="title" role="heading" :aria-level="level">
        {{ title }}
      </div>
      <div ref="right" class="right">
        <slot name="right"></slot>
      </div>
    </div>

    <div class="content">
      <slot></slot>
    </div>
  </div>
</template>

<style scoped>
* {
  margin: 0;
  padding: 0;
}

.container {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  flex: 0 0 auto;
  height: auto;
  min-width: 0;
  box-sizing: border-box;
  overflow: visible;

  padding: 14px v-bind(sidePadding) 16px;

  background: rgba(18, 25, 38, 0.72);
  border: 1px solid rgba(255, 255, 255, 0.09);
  border-radius: 14px;
  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.28);
  backdrop-filter: blur(10px);
}

.group-header {
  display: flex;
  flex-direction: row;
  align-items: center;
  justify-content: space-between;
  width: 100%;
  margin-bottom: 10px;
  flex-shrink: 0;
  gap: 12px;
}

.title {
  flex: 1;
  color: #e2e8f0;
  font-size: 0.85rem;
  font-weight: 600;
  letter-spacing: 0.08em;
  text-align: left;
  text-transform: uppercase;
  padding: 2px 0;
}

.content {
  display: flex;
  flex-direction: row;
  gap: 12px;
  justify-content: space-evenly;
  align-items: flex-start;
  flex: 1 1 auto;

  min-height: 0;
  width: 100%;
}

.right {
  flex-shrink: 0;
  display: flex;
  align-items: center;
  gap: 8px;
}
</style>
