import QtQuick
import Quickshell
import Quickshell.Io
import "Model.js" as Model

// Reads $XDG_STATE_HOME/xmbuds/status.json and nothing else. No polling, no device access,
// no writes. Shape follows superultrainc/pods @ 661ebdd Service.qml (MIT), minus every setter.
Item {
  id: root

  // The file alone proves nothing: a crash leaves a stale one that still says connected
  // (docs/status-json.md). The panel treats it as unknown unless the daemon is active.
  property bool fileReadable: false
  property bool daemonActive: false
  readonly property bool daemonReachable: fileReadable && daemonActive
  property string lastError: ""
  property bool schemaUnsupported: false
  property var fileStatus: Model.defaultStatus()
  readonly property var status: daemonReachable ? fileStatus : Model.defaultStatus()

  readonly property bool connected: daemonReachable && status.connected
  readonly property bool hasBattery: daemonReachable && Model.hasBattery(status)
  readonly property bool lowBattery: daemonReachable && Model.anyLow(status.left, status.right)
  readonly property int lowestLevel: daemonReachable ? Model.lowestLevel(status.left, status.right) : -1

  readonly property string stateHome: Quickshell.env("XDG_STATE_HOME") || Quickshell.env("HOME") + "/.local/state"
  readonly property string stateDirectory: stateHome + "/xmbuds"
  readonly property string statePath: stateDirectory + "/status.json"

  // A change during a read is kept so the reader runs once more with the newer file.
  property bool _rereadState: false

  function refresh() {
    checkDaemon()
    if (stateReader.running) { _rereadState = true; return }
    stateReader.running = true
  }

  function checkDaemon() {
    if (!activeCheck.running) activeCheck.running = true
  }

  function applyText(raw) {
    var parsed = Model.parseStatus(raw)
    // A line we cannot read still proves the daemon is running and writing.
    fileReadable = true
    schemaUnsupported = parsed.schemaTooNew
    lastError = parsed.lastError
    fileStatus = parsed.ok ? parsed : Model.defaultStatus()
  }

  // The daemon removes the file when it stops, so an absent file is a stopped daemon.
  function stateGone() {
    fileReadable = false
    schemaUnsupported = false
    lastError = ""
    fileStatus = Model.defaultStatus()
  }

  function rearmStateWatch() {
    stateWatch.watchChanges = false
    stateWatch.watchChanges = true
    refresh()
  }

  // Only watches: FileView would buffer the whole file with no size cap, so the reader below reads it.
  FileView {
    id: stateWatch
    path: root.statePath
    watchChanges: true
    preload: false
    printErrors: false
    onFileChanged: root.refresh()
  }

  // FileView watches one parent level, so a new xmbuds directory re-arms the file watch.
  FileView {
    path: root.stateDirectory
    watchChanges: !root.fileReadable
    preload: false
    printErrors: false
    onFileChanged: root.rearmStateWatch()
  }

  FileView {
    path: root.stateHome
    watchChanges: !root.fileReadable
    preload: false
    printErrors: false
    onFileChanged: root.rearmStateWatch()
  }

  // `systemctl --user is-active` exits 0 only for an active unit. Run on start and on every file
  // change or refresh, never on a timer. XMBUDS_PREVIEW_DAEMON (active|inactive) is for the preview.
  Process {
    id: activeCheck
    running: false
    command: {
      var forced = Quickshell.env("XMBUDS_PREVIEW_DAEMON")
      if (forced) return [forced === "inactive" ? "false" : "true"]
      return ["systemctl", "--user", "is-active", "--quiet", "xmbudsd"]
    }
    onExited: function (exitCode) { root.daemonActive = exitCode === 0 }
  }

  Process {
    id: stateReader
    running: false
    command: ["head", "-c", String(Model.MAX_STATUS_BYTES + 1), "--", root.statePath]
    stdout: StdioCollector { id: stateOut; waitForEnd: true }
    onExited: function (exitCode) {
      if (exitCode !== 0) root.stateGone()
      else root.applyText(stateOut.text)
      if (root._rereadState) { root._rereadState = false; root.refresh() }
    }
  }

  Component.onCompleted: refresh()
}
