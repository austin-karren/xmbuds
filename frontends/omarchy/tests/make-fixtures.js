// Writes fixtures/*.json in the shape docs/status-json.md describes (compact, sorted keys).
const fs = require("fs"), path = require("path")
const bat = (level, charging = false) => ({ available: true, charging, level })
const none = { available: false, charging: false, level: 0 }
const caps = {
  ambient_level: { max: 20, min: 1 }, battery_case: true, battery_left_right: true,
  connection_mode: true, connection_modes: ["sound_quality", "connection_quality", "low_latency_beta"],
  listening_mode: true, speak_to_chat: true
}
const base = {
  ambient_level: "auto", battery: { case: bat(48), left: bat(85), right: bat(84) }, capabilities: caps,
  connected: true, connection: { codec: "LC3", mode: "sound_quality" }, firmware: "2.0.5",
  in_use_by_other: false, listening_mode: "noise_canceling", model: "WF-1000XM6",
  schema_version: 1, speak_to_chat: false
}
const away = {
  ambient_level: null, battery: { case: none, left: none, right: none },
  capabilities: { ambient_level: null, battery_case: false, battery_left_right: false, connection_mode: false, connection_modes: [], listening_mode: false, speak_to_chat: false },
  connected: false, connection: null, firmware: null, in_use_by_other: null, listening_mode: null,
  model: null, schema_version: 1, speak_to_chat: null
}
const fixtures = {
  "nc": { ...base, speak_to_chat: true },
  "ambient-auto": { ...base, listening_mode: "ambient", ambient_level: "auto" },
  "ambient-12": { ...base, listening_mode: "ambient", ambient_level: 12, speak_to_chat: true },
  "classic-aac": { ...base, listening_mode: "ambient", connection: { codec: "AAC", mode: "connection_quality" } },
  "low-bud": { ...base, battery: { case: bat(48), left: bat(14), right: bat(72, true) } },
  "in-use-by-other": { ...away, connected: false, in_use_by_other: true, model: "WF-1000XM6" },
  "not-connected": away
}
const dir = path.join(__dirname, "..", "fixtures")
fs.mkdirSync(dir, { recursive: true })
const sort = v => Array.isArray(v) || v === null || typeof v !== "object" ? v
  : Object.fromEntries(Object.keys(v).sort().map(k => [k, sort(v[k])]))
for (const [name, doc] of Object.entries(fixtures)) fs.writeFileSync(path.join(dir, name + ".json"), JSON.stringify(sort(doc)) + "\n")
