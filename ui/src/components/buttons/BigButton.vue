<template>
  <button ref="button" role="button" :aria-labelledby="`button_title_${id}`" class="content" @click="clicked">
    <div class="img-section">
      <slot/>
    </div>
    <div class="iconTitle"><span :id="`button_title_${id}`" class="filler">{{ title }}</span></div>
  </button>
</template>

<script>
export default {
  name: "BigButton",

  props: {
    id: { type: String, required: true },
    title: String,
  },

  methods: {
    clicked: function (eventData){
      this.$emit("button-clicked", eventData)
    },
    focus: function() {
      this.$refs.button.focus();
    }
  }
}
</script>

<style scoped>
button.content {
  width: 100%;
  min-width: 110px;
  height: auto;
  background: transparent;
  border-radius: 8px;
  border: none;
  margin: 0;
  padding: 4px 0 0;
  overflow: visible;
  box-shadow: none;
  transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
}

button.content:hover {
  cursor: pointer;
}

button .img-section {
  text-align: center;
  height: 52px;
  font-size: 40px;
  color: #38bdf8;

  display: flex;
  justify-content: center;
  align-items: center;
  transition: color 0.2s ease, transform 0.2s ease;
}

button:hover .img-section {
  color: #67e8f9;
  transform: scale(1.06);
}

button .iconTitle {
  height: auto;
  line-height: 1.25;
  background: transparent;
  color: #38bdf8;
  font-family: inherit;
  font-weight: 600;
  font-size: 0.88rem;
  letter-spacing: 0.01em;
  text-align: center;
  padding: 0 4px;
  border-top: none;
  transition: color 0.2s ease;
}

button:hover .iconTitle {
  color: #67e8f9;
}



</style>
