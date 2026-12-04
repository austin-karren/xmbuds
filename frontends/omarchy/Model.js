// No QML imports on purpose, so every function here runs in plain node (tests/model.test.js).
// Structure follows superultrainc/pods @ 661ebdd Model.js (MIT); the schema is docs/status-json.md.

var SUPPORTED_SCHEMA = 1
var MAX_STATUS_BYTES = 65536
var LOW_BATTERY_PERCENT = 20
var LEVEL_UNKNOWN = -1

var MODE_NC = "noise_canceling"
var MODE_AMBIENT = "ambient"
var MODE_OFF = "off"

var LABEL_BATTERY = "Battery"
var LABEL_LISTENING_MODE = "Listening mode"
var LABEL_CONNECTION = "Connection"
var LABEL_AMBIENT_LEVEL = "Ambient level"
var LABEL_SPEAK_TO_CHAT = "Speak-to-Chat"
var CAPTION_SPEAK_TO_CHAT = "Lower the volume when you start talking"
var LABEL_LEFT = "Left"
var LABEL_RIGHT = "Right"
var LABEL_CASE = "Case"
var LABEL_MODE = "Mode"
var LABEL_CODEC = "Codec"
var DEFAULT_NAME = "WF-1000XM6"
var CONNECTED_TEXT = "Connected"
var NOT_CONNECTED_TEXT = "Not connected"
var IN_USE_TEXT = "In use by another app"
var DAEMON_DOWN_TEXT = "Daemon not running"
var DAEMON_DOWN_GUIDANCE = "Run systemctl --user start xmbudsd to see your earbuds."
var LE_AUDIO_HINT_TITLE = "Switch to LE Audio"
var LE_AUDIO_HINT = "These earbuds are on Classic audio. To switch, choose LE Audio in Sony Sound Connect on your phone. XMBuds never switches this for you."

// nf-md-check U+F012C and nf-md-chevron_down U+F0140, as Pods uses them.
var GLYPH_CHECK = "\uDB80\uDD2C"

var CLASSIC_CODECS = ["SBC", "AAC", "LDAC", "aptX", "aptX HD"]

function defaultBattery() {
  return { available: false, charging: false, level: LEVEL_UNKNOWN }
}

function defaultStatus() {
  return {
    ok: false,
    lastError: "",
    schemaTooNew: false,
    connected: false,
    model: "",
    firmware: "",
    left: defaultBattery(),
    right: defaultBattery(),
    caseBattery: defaultBattery(),
    listeningMode: "",
    ambientLevel: null,
    speakToChat: null,
    connectionMode: "",
    codec: "",
    inUseByOther: false,
    caps: {
      batteryLeftRight: false, batteryCase: false, listeningMode: false,
      ambientLevel: null, speakToChat: false, connectionMode: false
    }
  }
}

function intOr(value, fallback) {
  var n = parseInt(value, 10)
  return isFinite(n) ? n : fallback
}

// available:false marks an unknown reading; a level of 0 alone is not an empty battery.
function batteryFrom(raw) {
  var b = defaultBattery()
  if (!raw || typeof raw !== "object" || raw.available !== true) return b
  b.available = true
  b.level = Math.max(0, Math.min(100, intOr(raw.level, 0)))
  b.charging = raw.charging === true
  return b
}

function rangeFrom(raw) {
  if (!raw || typeof raw !== "object") return null
  var min = intOr(raw.min, NaN)
  var max = intOr(raw.max, NaN)
  return isFinite(min) && isFinite(max) && min < max ? { min: min, max: max } : null
}

// Cut at a byte count by the reader, so the length is in UTF-8 bytes.
function utf8Length(text) {
  var bytes = 0
  for (var i = 0; i < text.length; i++) {
    var unit = text.charCodeAt(i)
    if (unit < 0x80) bytes += 1
    else if (unit < 0x800 || (unit >= 0xD800 && unit <= 0xDFFF)) bytes += 2
    else bytes += 3
  }
  return bytes
}

function parseStatus(raw) {
  var status = defaultStatus()
  var text = String(raw || "")
  if (utf8Length(text) > MAX_STATUS_BYTES) {
    status.lastError = "The xmbuds status file is too large to read"
    return status
  }
  text = text.trim()
  if (text === "") {
    status.lastError = "The xmbuds status file is empty"
    return status
  }
  var p
  try { p = JSON.parse(text) } catch (e) {
    status.lastError = "Could not read the xmbuds status file"
    return status
  }
  if (!p || typeof p !== "object" || p.schema_version === undefined) {
    status.lastError = "The xmbuds status file carried no schema_version"
    return status
  }
  var version = intOr(p.schema_version, 0)
  if (version > SUPPORTED_SCHEMA) {
    status.schemaTooNew = true
    status.lastError = "xmbuds speaks status schema " + version + ", this panel reads " + SUPPORTED_SCHEMA
    return status
  }

  status.ok = true
  status.connected = p.connected === true
  status.model = typeof p.model === "string" ? p.model : ""
  status.firmware = typeof p.firmware === "string" ? p.firmware : ""
  var bat = p.battery && typeof p.battery === "object" ? p.battery : {}
  status.left = batteryFrom(bat.left)
  status.right = batteryFrom(bat.right)
  status.caseBattery = batteryFrom(bat["case"])
  status.listeningMode = [MODE_NC, MODE_AMBIENT, MODE_OFF].indexOf(p.listening_mode) >= 0 ? p.listening_mode : ""
  if (p.ambient_level === "auto") status.ambientLevel = "auto"
  else if (typeof p.ambient_level === "number" && isFinite(p.ambient_level)) status.ambientLevel = Math.round(p.ambient_level)
  status.speakToChat = typeof p.speak_to_chat === "boolean" ? p.speak_to_chat : null
  var c = p.connection && typeof p.connection === "object" ? p.connection : {}
  status.connectionMode = typeof c.mode === "string" ? c.mode : ""
  status.codec = typeof c.codec === "string" ? c.codec : ""
  status.inUseByOther = p.in_use_by_other === true
  var k = p.capabilities && typeof p.capabilities === "object" ? p.capabilities : {}
  status.caps = {
    batteryLeftRight: k.battery_left_right === true,
    batteryCase: k.battery_case === true,
    listeningMode: k.listening_mode === true,
    ambientLevel: rangeFrom(k.ambient_level),
    speakToChat: k.speak_to_chat === true,
    connectionMode: k.connection_mode === true
  }
  // Clamp a level the device reports outside its own range.
  if (typeof status.ambientLevel === "number" && status.caps.ambientLevel)
    status.ambientLevel = Math.max(status.caps.ambientLevel.min, Math.min(status.caps.ambientLevel.max, status.ambientLevel))
  return status
}

function levelText(level) { return level < 0 ? "–" : level + "%" }

function levelFraction(level) { return level < 0 ? 0 : Math.max(0, Math.min(100, level)) / 100 }

function isLow(b) { return b.available && !b.charging && b.level <= LOW_BATTERY_PERCENT }

function batteryMeta(b) { return b.available && b.charging ? "Charging" : "" }

// The lowest known bud level, for the bar mark and tooltip.
function lowestLevel(left, right) {
  var levels = []
  if (left.available) levels.push(left.level)
  if (right.available) levels.push(right.level)
  return levels.length ? Math.min.apply(null, levels) : LEVEL_UNKNOWN
}

function anyLow(left, right) { return isLow(left) || isLow(right) }

function hasBattery(s) {
  return (s.caps.batteryLeftRight && (s.left.available || s.right.available))
    || (s.caps.batteryCase && s.caseBattery.available)
}

function modeName(mode) {
  if (mode === MODE_NC) return "Noise Canceling"
  if (mode === MODE_AMBIENT) return "Ambient Sound"
  if (mode === MODE_OFF) return "Off"
  return "Unknown"
}

// ADR-0003's order. The panel draws only what the device reports; with listening_mode unlisted, nothing.
function availableModes(caps) {
  return caps.listeningMode ? [MODE_NC, MODE_AMBIENT, MODE_OFF] : []
}

function ambientText(level) {
  return level === "auto" ? "Auto" : level === null || level === undefined ? "" : String(level)
}

function connectionModeName(mode) {
  if (mode === "sound_quality") return "Priority on sound quality"
  if (mode === "connection_quality") return "Priority on stable connection"
  if (mode === "low_latency_beta") return "Low latency (beta)"
  return "Unknown"
}

// LC3 is LE Audio; any other real codec means Classic.
function codecName(codec) {
  if (codec === "LC3") return "LC3 (LE Audio)"
  if (codec === "unsettled") return "No stream yet"
  if (codec === "" || codec === "unknown") return "Unknown"
  return codec
}

function onClassic(codec) { return CLASSIC_CODECS.indexOf(codec) >= 0 }

function showsLeAudioHint(s) { return s.connected && s.caps.connectionMode && onClassic(s.codec) }

function showsConnection(s) { return s.connected && s.caps.connectionMode }

// One line under the model name.
function caption(daemonReachable, s) {
  if (!daemonReachable) return DAEMON_DOWN_TEXT
  if (s.inUseByOther) return IN_USE_TEXT
  return s.connected ? CONNECTED_TEXT : NOT_CONNECTED_TEXT
}

function barTooltip(daemonReachable, s) {
  if (!daemonReachable) return DAEMON_DOWN_TEXT
  var name = s.model || DEFAULT_NAME
  if (!s.connected) return name + ": " + (s.inUseByOther ? IN_USE_TEXT : NOT_CONNECTED_TEXT)
  var parts = [name]
  if (s.left.available) parts.push("L " + levelText(s.left.level))
  if (s.right.available) parts.push("R " + levelText(s.right.level))
  if (s.caseBattery.available) parts.push("Case " + levelText(s.caseBattery.level))
  if (s.listeningMode) parts.push(modeName(s.listeningMode))
  return parts.join(" · ")
}

if (typeof module !== "undefined") module.exports = {
  parseStatus: parseStatus, defaultStatus: defaultStatus, levelText: levelText, levelFraction: levelFraction,
  isLow: isLow, anyLow: anyLow, lowestLevel: lowestLevel, hasBattery: hasBattery, batteryMeta: batteryMeta,
  availableModes: availableModes, modeName: modeName, ambientText: ambientText,
  connectionModeName: connectionModeName, codecName: codecName, onClassic: onClassic,
  showsLeAudioHint: showsLeAudioHint, showsConnection: showsConnection, caption: caption,
  barTooltip: barTooltip, utf8Length: utf8Length, MAX_STATUS_BYTES: MAX_STATUS_BYTES
}
