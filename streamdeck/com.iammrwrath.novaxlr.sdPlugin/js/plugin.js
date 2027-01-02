// NovaXLR Stream Deck Plugin
// Developed by iammrwrath

let websocket = null;
let pluginUUID = null;
let destinationObject = null;
let actionList = new Map(); // context -> { action, context, settings }

// NovaXLR Daemon Connection
let daemonWs = null;
let daemonConnected = false;
let daemonStatus = null;
let daemonSerial = null;
let reqId = 1;
let pendingRequests = new Map();

function connectDaemon() {
  if (daemonWs && (daemonWs.readyState === WebSocket.OPEN || daemonWs.readyState === WebSocket.CONNECTING)) {
    return;
  }

  try {
    daemonWs = new WebSocket("ws://localhost:14564/api/websocket");
  } catch (e) {
    console.warn("Daemon WS create error:", e);
    setTimeout(connectDaemon, 2000);
    return;
  }

  daemonWs.onopen = () => {
    daemonConnected = true;
    console.log("Connected to NovaXLR Daemon WebSocket");
    sendDaemonRequest("GetStatus");
  };

  daemonWs.onmessage = (event) => {
    try {
      const msg = JSON.parse(event.data);
      const id = msg.id;
      const data = msg.data;

      if (id !== undefined && pendingRequests.has(id)) {
        const cb = pendingRequests.get(id);
        pendingRequests.delete(id);
        cb(data);
      }

      if (data && data.Status) {
        daemonStatus = data.Status;
        updateActiveSerial();
        updateAllActions();
      } else if (data && data.Patch) {
        // Fast JSON patch update
        applyDaemonPatch(data.Patch);
        updateActiveSerial();
        updateAllActions();
      }
    } catch (err) {
      console.warn("Error processing daemon message:", err);
    }
  };

  daemonWs.onclose = () => {
    daemonConnected = false;
    daemonStatus = null;
    daemonSerial = null;
    pendingRequests.clear();
    updateAllActions();
    setTimeout(connectDaemon, 2000);
  };

  daemonWs.onerror = () => {
    if (daemonWs) daemonWs.close();
  };
}

function updateActiveSerial() {
  if (!daemonStatus || !daemonStatus.mixers) {
    daemonSerial = null;
    return;
  }
  const serials = Object.keys(daemonStatus.mixers);
  daemonSerial = serials.includes(daemonSerial) ? daemonSerial : (serials[0] ?? null);
}

function applyDaemonPatch(patches) {
  if (!daemonStatus) return;
  for (const patch of patches) {
    try {
      const parts = patch.path
        .split("/")
        .filter(p => p.length > 0)
        .map(p => p.replace(/~1/g, "/").replace(/~0/g, "~"));
      let target = daemonStatus;
      for (let i = 0; i < parts.length - 1; i++) {
        if (!target[parts[i]]) target[parts[i]] = {};
        target = target[parts[i]];
      }
      const last = parts[parts.length - 1];
      if (patch.op === "replace" || patch.op === "add") {
        if (Array.isArray(target) && patch.op === "add") {
          if (last === "-") {
            target.push(patch.value);
          } else {
            target.splice(Number(last), 0, patch.value);
          }
        } else {
          target[last] = patch.value;
        }
      } else if (patch.op === "remove") {
        if (Array.isArray(target)) {
          target.splice(Number(last), 1);
        } else {
          delete target[last];
        }
      }
    } catch (e) {
      console.warn("Patch error:", e);
    }
  }
}

function sendDaemonRequest(req, callback) {
  if (!daemonWs || daemonWs.readyState !== WebSocket.OPEN) return;
  const id = reqId++;
  if (callback) {
    pendingRequests.set(id, callback);
  }
  daemonWs.send(JSON.stringify({ id: id, data: req }));
}

function sendDaemonCommand(command) {
  if (!daemonSerial) {
    updateActiveSerial();
    if (!daemonSerial) return;
  }
  sendDaemonRequest({ Command: [daemonSerial, command] });
}

// -------------------------------------------------------------
// Stream Deck Handlers
// -------------------------------------------------------------
function connectElgatoStreamDeckSocket(inPort, inPluginUUID, inRegisterEvent, inInfo) {
  pluginUUID = inPluginUUID;
  websocket = new WebSocket("ws://127.0.0.1:" + inPort);

  websocket.onopen = function () {
    const json = {
      event: inRegisterEvent,
      uuid: inPluginUUID
    };
    websocket.send(JSON.stringify(json));
    connectDaemon();
  };

  websocket.onmessage = function (evt) {
    const jsonObj = JSON.parse(evt.data);
    const event = jsonObj.event;
    const action = jsonObj.action;
    const context = jsonObj.context;
    const payload = jsonObj.payload || {};

    if (event === "willAppear") {
      actionList.set(context, {
        action: action,
        context: context,
        settings: payload.settings || {}
      });
      updateActionUI(context);
    } else if (event === "willDisappear") {
      actionList.delete(context);
    } else if (event === "didReceiveSettings") {
      if (actionList.has(context)) {
        actionList.get(context).settings = payload.settings || {};
        updateActionUI(context);
      }
    } else if (event === "keyDown") {
      handleKeyDown(action, context, payload.settings || {});
    } else if (event === "keyUp") {
      handleKeyUp(action, context, payload.settings || {});
    } else if (event === "dialRotate") {
      handleDialRotate(action, context, payload);
    } else if (event === "dialPress") {
      if (payload.pressed) {
        handleDialPress(action, context, payload.settings || {});
      }
    } else if (event === "touchTap") {
      handleTouchTap(action, context, payload.settings || {});
    } else if (event === "sendToPlugin") {
      handleSendToPlugin(action, context, payload);
    }
  };
}

function normalizeRoutingOutput(output) {
  if (!output || output === "Broadcast") {
    return "BroadcastMix";
  }
  return output;
}

function toggleChannelMute(mixer, channel, muteFunction, context) {
  const faderEntries = Object.entries(mixer.fader_status || {});
  const matchingFaders = faderEntries.filter(([, f]) => f.channel === channel);
  if (matchingFaders.length === 0) {
    showAlert(context);
    return;
  }

  const isMuted = matchingFaders.some(([, f]) => f.mute_state !== "Unmuted");
  const nextState = isMuted ? "Unmuted" : (muteFunction || "MutedToAll");
  for (const [faderKey] of matchingFaders) {
    sendDaemonCommand({ SetFaderMuteState: [faderKey, nextState] });
  }
}

function getConnectedMixer(context, silent) {
  if (!daemonConnected || !daemonStatus || !daemonSerial) {
    if (!silent) showAlert(context);
    return null;
  }
  const mixer = daemonStatus.mixers[daemonSerial];
  if (!mixer) {
    if (!silent) showAlert(context);
    return null;
  }
  return mixer;
}

function handleKeyDown(action, context, settings) {
  const mixer = getConnectedMixer(context, false);
  if (!mixer) return;

  switch (action) {
    case "com.iammrwrath.novaxlr.profile":
      if (settings.profileName) {
        sendDaemonCommand({ LoadProfile: [settings.profileName, true] });
        showOk(context);
      }
      break;

    case "com.iammrwrath.novaxlr.micprofile":
      if (settings.micProfileName) {
        sendDaemonCommand({ LoadMicProfile: [settings.micProfileName, true] });
        showOk(context);
      }
      break;

    case "com.iammrwrath.novaxlr.channelmute": {
      const channel = settings.channel || "Mic";
      toggleChannelMute(mixer, channel, settings.muteFunction, context);
      break;
    }

    case "com.iammrwrath.novaxlr.fadermute": {
      const fader = settings.fader || "A";
      const currentFader = mixer.fader_status && mixer.fader_status[fader];
      const isMuted = currentFader && currentFader.mute_state !== "Unmuted";
      const nextState = isMuted ? "Unmuted" : "MutedToAll";
      sendDaemonCommand({ SetFaderMuteState: [fader, nextState] });
      break;
    }

    case "com.iammrwrath.novaxlr.routing": {
      const input = settings.input || "Microphone";
      const output = normalizeRoutingOutput(settings.output);
      let isEnabled = false;
      if (mixer.router && mixer.router[input]) {
        isEnabled = !!mixer.router[input][output];
      }
      let targetState;
      if (settings.mode === "turn_on") {
        targetState = true;
      } else if (settings.mode === "turn_off") {
        targetState = false;
      } else {
        targetState = !isEnabled;
      }
      sendDaemonCommand({ SetRouter: [input, output, targetState] });
      break;
    }

    case "com.iammrwrath.novaxlr.cough":
      const coughState = mixer.cough_button ? mixer.cough_button.state : "Unmuted";
      const nextCough = coughState !== "Unmuted" ? "Unmuted" : "MutedToAll";
      sendDaemonCommand({ SetCoughMuteState: nextCough });
      break;

    case "com.iammrwrath.novaxlr.fxpreset": {
      const preset = settings.preset || "Preset1";
      if (/^Preset[1-6]$/.test(preset)) {
        sendDaemonCommand({ SetActiveEffectPreset: preset });
      } else {
        sendDaemonCommand({ LoadEffectPreset: preset });
      }
      showOk(context);
      break;
    }

    case "com.iammrwrath.novaxlr.bleep":
      sendDaemonCommand({ SetSwearButtonState: true });
      break;

    case "com.iammrwrath.novaxlr.volume": {
      const channel = settings.channel || "Music";
      const currentVol = (mixer.levels && mixer.levels.volumes && mixer.levels.volumes[channel]) ?? 128;
      const delta = settings.step || 10;
      const newVol = Math.max(0, Math.min(255, currentVol + delta));
      sendDaemonCommand({ SetVolume: [channel, newVol] });
      break;
    }

    case "com.iammrwrath.novaxlr.soundboard":
      if (settings.samplePath) {
        sendDaemonCommand({ PlaySoundboardFile: settings.samplePath });
        showOk(context);
      } else {
        showAlert(context);
      }
      break;

    case "com.iammrwrath.novaxlr.sampler": {
      const bank = settings.bank || "A";
      const button = settings.button || "TopLeft";
      const btnState = mixer.sampler && mixer.sampler.banks && mixer.sampler.banks[bank] && mixer.sampler.banks[bank][button];
      if (btnState && btnState.is_playing) {
        sendDaemonCommand({ StopSamplePlayback: [bank, button] });
      } else {
        sendDaemonCommand({ PlayNextSample: [bank, button] });
      }
      break;
    }

    case "com.iammrwrath.novaxlr.stopsounds":
      sendDaemonCommand("StopAllSamples");
      showOk(context);
      break;
  }
}

function handleKeyUp(action, context, settings) {
  if (!daemonConnected) return;

  if (action === "com.iammrwrath.novaxlr.bleep") {
    sendDaemonCommand({ SetSwearButtonState: false });
  } else if (action === "com.iammrwrath.novaxlr.cough" && settings.isMomentary) {
    sendDaemonCommand({ SetCoughMuteState: "Unmuted" });
  }
}

function handleDialRotate(action, context, payload) {
  const mixer = getConnectedMixer(context, true);
  if (!mixer) return;

  const settings = payload.settings || {};
  const channel = settings.channel || "Music";
  const ticks = payload.ticks || 0;
  const step = 5;

  const currentVol = (mixer.levels && mixer.levels.volumes && mixer.levels.volumes[channel]) ?? 128;
  const newVol = Math.max(0, Math.min(255, currentVol + (ticks * step)));
  sendDaemonCommand({ SetVolume: [channel, newVol] });
}

function handleDialPress(action, context, settings) {
  const mixer = getConnectedMixer(context, false);
  if (!mixer) return;

  if (action === "com.iammrwrath.novaxlr.volume") {
    const channel = settings.channel || "Music";
    toggleChannelMute(mixer, channel, settings.muteFunction, context);
  }
}

function handleTouchTap(action, context, settings) {
  const mixer = getConnectedMixer(context, false);
  if (!mixer) return;

  if (action === "com.iammrwrath.novaxlr.volume") {
    const channel = settings.channel || "Music";
    sendDaemonCommand({ SetVolume: [channel, 128] });
  }
}

function handleSendToPlugin(action, context, payload) {
  if (payload.event === "getProfiles" || payload.event === "getSamples") {
    if (daemonStatus && daemonStatus.files) {
      sendToPropertyInspector(context, {
        event: "profileList",
        profiles: daemonStatus.files.profiles || [],
        micProfiles: daemonStatus.files.mic_profiles || [],
        samples: Object.keys(daemonStatus.files.samples || {})
      });
    }
  }
}

function cleanSampleTitle(samplePath) {
  if (!samplePath) return "";
  const base = samplePath.split(/[/\\]/).pop() || samplePath;
  return base.replace(/\.[^/.]+$/, "");
}

// -------------------------------------------------------------
// UI Updates
// -------------------------------------------------------------
function updateAllActions() {
  for (const [context, data] of actionList.entries()) {
    updateActionUI(context);
  }
}

function updateActionUI(context) {
  if (!actionList.has(context)) return;
  const item = actionList.get(context);
  const action = item.action;
  const settings = item.settings || {};

  if (!daemonConnected || !daemonStatus || !daemonSerial) {
    setTitle(context, "NovaXLR\nOff");
    setState(context, 0);
    return;
  }

  const mixer = daemonStatus.mixers[daemonSerial];
  if (!mixer) return;

  switch (action) {
    case "com.iammrwrath.novaxlr.profile":
      const activeProf = mixer.profile_name || "";
      const targetProf = settings.profileName || "";
      const isProfActive = targetProf && (activeProf.toLowerCase() === targetProf.toLowerCase());
      setState(context, isProfActive ? 1 : 0);
      setTitle(context, targetProf || "Profile");
      break;

    case "com.iammrwrath.novaxlr.micprofile":
      const activeMicProf = mixer.mic_profile_name || "";
      const targetMic = settings.micProfileName || "";
      const isMicActive = targetMic && (activeMicProf.toLowerCase() === targetMic.toLowerCase());
      setState(context, isMicActive ? 1 : 0);
      setTitle(context, targetMic || "Mic Prof");
      break;

    case "com.iammrwrath.novaxlr.channelmute":
      const ch = settings.channel || "Mic";
      let isMuted = false;
      if (mixer.fader_status) {
        for (const f of Object.values(mixer.fader_status)) {
          if (f.channel === ch && f.mute_state !== "Unmuted") {
            isMuted = true;
            break;
          }
        }
      }
      setState(context, isMuted ? 1 : 0);
      setTitle(context, ch + "\n" + (isMuted ? "MUTED" : "ON"));
      break;

    case "com.iammrwrath.novaxlr.fadermute":
      const fader = settings.fader || "A";
      const fData = mixer.fader_status && mixer.fader_status[fader];
      const isFaderMuted = fData && fData.mute_state !== "Unmuted";
      setState(context, isFaderMuted ? 1 : 0);
      setTitle(context, "Fader " + fader + "\n" + (isFaderMuted ? "MUTED" : "ON"));
      break;

    case "com.iammrwrath.novaxlr.routing":
      const inp = settings.input || "Microphone";
      const outp = normalizeRoutingOutput(settings.output);
      let routed = false;
      if (mixer.router && mixer.router[inp]) {
        routed = !!mixer.router[inp][outp];
      }
      setState(context, routed ? 1 : 0);
      setTitle(context, inp + "\n→ " + outp);
      break;

    case "com.iammrwrath.novaxlr.cough":
      const coughMuted = mixer.cough_button && mixer.cough_button.state !== "Unmuted";
      setState(context, coughMuted ? 1 : 0);
      setTitle(context, coughMuted ? "COUGH\nMUTED" : "COUGH");
      break;

    case "com.iammrwrath.novaxlr.fxpreset":
      const targetPreset = settings.preset || "Preset1";
      const activePresetBank = (mixer.effects && mixer.effects.active_preset) || "";
      const activePresetName = (mixer.effects && mixer.effects.preset_names && mixer.effects.preset_names[activePresetBank]) || "";
      const isPresetActive = (activePresetBank === targetPreset) || (activePresetName.toLowerCase() === targetPreset.toLowerCase());
      setState(context, isPresetActive ? 1 : 0);
      setTitle(context, targetPreset.replace(" (Giant)", "").replace(" (Heavy Mech)", ""));
      break;

    case "com.iammrwrath.novaxlr.bleep":
      setTitle(context, "BLEEP");
      break;

    case "com.iammrwrath.novaxlr.volume":
      const volCh = settings.channel || "Music";
      const vol = (mixer.levels && mixer.levels.volumes && mixer.levels.volumes[volCh]) ?? 128;
      const pct = Math.round((vol / 255) * 100);
      setTitle(context, volCh + "\n" + pct + "%");
      break;

    case "com.iammrwrath.novaxlr.soundboard":
      setState(context, 0);
      setTitle(context, settings.samplePath ? cleanSampleTitle(settings.samplePath) : "Soundboard");
      break;

    case "com.iammrwrath.novaxlr.sampler": {
      const bank = settings.bank || "A";
      const button = settings.button || "TopLeft";
      const btnState = mixer.sampler && mixer.sampler.banks && mixer.sampler.banks[bank] && mixer.sampler.banks[bank][button];
      const isPlaying = !!(btnState && btnState.is_playing);
      const firstSample = btnState && btnState.samples && btnState.samples[0];
      const title = firstSample ? cleanSampleTitle(firstSample.name) : (bank + "\n" + button);
      setState(context, isPlaying ? 1 : 0);
      setTitle(context, title);
      break;
    }

    case "com.iammrwrath.novaxlr.stopsounds":
      setTitle(context, "STOP\nSOUNDS");
      break;
  }
}

// -------------------------------------------------------------
// Stream Deck API Wrappers
// -------------------------------------------------------------
function setTitle(context, title) {
  if (!websocket || websocket.readyState !== WebSocket.OPEN) return;
  websocket.send(JSON.stringify({
    event: "setTitle",
    context: context,
    payload: {
      title: title,
      target: 0
    }
  }));
}

function setState(context, state) {
  if (!websocket || websocket.readyState !== WebSocket.OPEN) return;
  websocket.send(JSON.stringify({
    event: "setState",
    context: context,
    payload: {
      state: state
    }
  }));
}

function showAlert(context) {
  if (!websocket || websocket.readyState !== WebSocket.OPEN) return;
  websocket.send(JSON.stringify({
    event: "showAlert",
    context: context
  }));
}

function showOk(context) {
  if (!websocket || websocket.readyState !== WebSocket.OPEN) return;
  websocket.send(JSON.stringify({
    event: "showOk",
    context: context
  }));
}

function sendToPropertyInspector(context, payload) {
  if (!websocket || websocket.readyState !== WebSocket.OPEN) return;
  websocket.send(JSON.stringify({
    event: "sendToPropertyInspector",
    context: context,
    payload: payload
  }));
}
