// Run: node --test frontends/omarchy/tests/ — plain node, no Quickshell, no device.
const test = require("node:test"), assert = require("node:assert")
const fs = require("fs"), path = require("path")
const M = require("../Model.js")
const fx = n => fs.readFileSync(path.join(__dirname, "..", "fixtures", n + ".json"), "utf8")

test("nc fixture: three modes, battery, speak-to-chat on, LE Audio", () => {
  const s = M.parseStatus(fx("nc"))
  assert.ok(s.ok && s.connected)
  assert.deepEqual(M.availableModes(s.caps), ["noise_canceling", "ambient", "off"])
  assert.equal(s.listeningMode, "noise_canceling")
  assert.equal(s.left.level, 85); assert.equal(s.caseBattery.level, 48)
  assert.equal(s.speakToChat, true)
  assert.equal(M.codecName(s.codec), "LC3 (LE Audio)")
  assert.equal(M.showsLeAudioHint(s), false)
})

test("ambient fixtures: auto and level 12", () => {
  assert.equal(M.ambientText(M.parseStatus(fx("ambient-auto")).ambientLevel), "Auto")
  const s = M.parseStatus(fx("ambient-12"))
  assert.equal(s.ambientLevel, 12); assert.deepEqual(s.caps.ambientLevel, { min: 1, max: 20 })
})

test("an ambient level outside the device range is clamped", () => {
  const doc = JSON.parse(fx("ambient-12")); doc.ambient_level = 99
  assert.equal(M.parseStatus(JSON.stringify(doc)).ambientLevel, 20)
})

test("classic AAC shows the LE Audio hint", () => {
  const s = M.parseStatus(fx("classic-aac"))
  assert.equal(M.showsLeAudioHint(s), true)
  assert.equal(M.connectionModeName(s.connectionMode), "Priority on stable connection")
  assert.equal(s.codec, "AAC")
})

test("low bud is low unless charging", () => {
  const s = M.parseStatus(fx("low-bud"))
  assert.equal(M.isLow(s.left), true); assert.equal(M.isLow(s.right), false)
  assert.equal(M.anyLow(s.left, s.right), true); assert.equal(M.lowestLevel(s.left, s.right), 14)
  assert.equal(M.batteryMeta(s.right), "Charging")
})

test("in use by another app", () => {
  const s = M.parseStatus(fx("in-use-by-other"))
  assert.equal(s.inUseByOther, true); assert.equal(s.connected, false)
  assert.equal(M.caption(true, s), "In use by another app")
  assert.equal(M.hasBattery(s), false)
})

test("not connected shows no controls", () => {
  const s = M.parseStatus(fx("not-connected"))
  assert.deepEqual(M.availableModes(s.caps), []); assert.equal(M.hasBattery(s), false)
  assert.equal(M.caption(true, s), "Not connected"); assert.equal(M.caption(false, s), "Daemon not running")
})

test("a stale connected file with the daemon down is captioned as not running", () => {
  const s = M.parseStatus(fx("nc"))
  assert.equal(s.connected, true)
  assert.equal(M.caption(false, s), "Daemon not running"); assert.equal(M.barTooltip(false, s), "Daemon not running")
})

test("capability-gated: an unlisted control is not offered", () => {
  const doc = JSON.parse(fx("nc")); doc.capabilities.listening_mode = false; doc.capabilities.battery_case = false
  const s = M.parseStatus(JSON.stringify(doc))
  assert.deepEqual(M.availableModes(s.caps), []); assert.equal(s.caps.batteryCase, false)
})

test("available:false is unknown, not 0%", () => {
  const doc = JSON.parse(fx("nc")); doc.battery.left = { available: false, charging: false, level: 0 }
  const s = M.parseStatus(JSON.stringify(doc))
  assert.equal(M.levelText(s.left.level), "–"); assert.equal(M.isLow(s.left), false)
})

test("bad input never throws and is never ok", () => {
  for (const raw of ["", "{", "[]", "null", '{"connected":true}', undefined]) assert.equal(M.parseStatus(raw).ok, false)
  assert.equal(M.parseStatus('{"schema_version":2}').schemaTooNew, true)
})

test("an oversized file is refused", () => {
  const s = M.parseStatus("x".repeat(M.MAX_STATUS_BYTES + 1))
  assert.equal(s.ok, false); assert.match(s.lastError, /too large/)
})

test("markup-shaped text stays text: the model is a plain string", () => {
  const doc = JSON.parse(fx("nc")); doc.model = '<img src="https://example.invalid/t">'
  assert.equal(M.parseStatus(JSON.stringify(doc)).model, doc.model)
})

test("fixtures are in sync with make-fixtures.js", () => {
  const before = fs.readdirSync(path.join(__dirname, "..", "fixtures")).sort().map(f => fx(f.replace(".json", "")))
  require("child_process").execFileSync("node", [path.join(__dirname, "make-fixtures.js")])
  const after = fs.readdirSync(path.join(__dirname, "..", "fixtures")).sort().map(f => fx(f.replace(".json", "")))
  assert.deepEqual(after, before)
})
