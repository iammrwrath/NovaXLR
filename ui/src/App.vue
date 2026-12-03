<template>
  <div id="app-viewport">
    <TitleBar />
    <main id="app-content-wrapper">
      <GoXLR/>
    </main>
    <AppUpdateModal />
  </div>
</template>

<script>
import TitleBar from "@/components/header/TitleBar.vue";
import GoXLR from "@/components/GoXLR.vue";
import AppUpdateModal from "@/components/modals/AppUpdateModal.vue";

export default {
  name: 'App',
  components: {
    TitleBar,
    GoXLR,
    AppUpdateModal,
  },
}
</script>

<style>
:root {
  --bg-app: #070b14;
  --bg-surface: #0e1523;
  --bg-card: rgba(18, 25, 38, 0.72);
  --bg-card-hover: rgba(26, 36, 54, 0.85);
  --accent-blue: #0284c7;
  --accent-cyan: #22d3ee;
  --accent-glow: rgba(14, 165, 233, 0.45);
  --border-subtle: rgba(255, 255, 255, 0.09);
  --border-card: rgba(255, 255, 255, 0.08);
  --text-main: #f8fafc;
  --text-muted: #94a3b8;
  --radius-sm: 6px;
  --radius-md: 10px;
  --radius-lg: 14px;
}

body {
  background-color: var(--bg-app);
  color: var(--text-main);
  padding: 0;
  margin: 0;
  overflow: hidden;
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
}

#app-viewport {
  width: 100vw;
  height: 100vh;
  box-sizing: border-box;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  background: radial-gradient(circle at 50% 0%, #141e30 0%, #0a0f1a 55%, #070b14 100%);
}

#app-content-wrapper {
  flex: 1;
  width: 100%;
  height: calc(100vh - 44px);
  min-height: 0;
  overflow: hidden;
  position: relative;
  display: flex;
  flex-direction: column;
  box-sizing: border-box;
  padding: 0;
}

#app {
  width: 100%;
  height: 100%;
  margin: 0;
  padding: 0;
  user-select: none;
}

/* Modern smooth scrollbars */
::-webkit-scrollbar {
  width: 6px;
  height: 6px;
}

::-webkit-scrollbar-track {
  background: transparent;
}

::-webkit-scrollbar-thumb {
  background: rgba(255, 255, 255, 0.15);
  border-radius: 3px;
}

::-webkit-scrollbar-thumb:hover {
  background: rgba(255, 255, 255, 0.3);
}

button, input, select, textarea {
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
}
</style>
