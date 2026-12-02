<template>
  <div class="centered">
    <slot></slot>
  </div>
</template>

<script>
export default {
  name: "CenteredContainer"
}
</script>

<style scoped>
  .centered {
    flex: 0 0 auto;
    width: auto;
    max-width: 100%;
    min-width: 0;
    box-sizing: border-box;

    display: flex;
    flex-direction: row;
    justify-content: center;
    align-items: center;
    gap: 16px;
    flex-wrap: nowrap;
  }

  .centered > * {
    min-width: 0;
  }
</style>