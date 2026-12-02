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
    width: 100%;
    min-width: 0;
    box-sizing: border-box;

    display: flex;
    flex-direction: row;
    justify-content: center;
    align-items: stretch;
    gap: 20px;
    flex-wrap: wrap;
  }

  .centered > * {
    min-width: 0;
  }
</style>