import QtQuick
import Quickshell
import qs.Commons
import qs.Commons as Commons
import "../"

// Preview only: draws the panel body in an ordinary window, in the live Omarchy theme, over the
// status.json under $XDG_STATE_HOME/xmbuds. Not installed anywhere; see preview/run.sh.
ShellRoot {
  FloatingWindow {
    title: "xmbuds-preview"
    implicitWidth: Style.space(380) + Style.spacing.popupPadding * 2 + Style.spacing.lg
    implicitHeight: Math.min(900, body.implicitHeight + Style.spacing.popupPadding * 2 + Style.spacing.lg)
    color: Commons.Color.popups.background

    Rectangle {
      anchors.fill: parent
      color: Commons.Color.popups.background
      border.width: Math.max(1, Style.space(2))
      border.color: Commons.Color.popups.border
    }

    Service { id: svc }
    // Lets preview/watch-check.sh see what the Service read, without a screenshot.
    Connections {
      target: svc
      function onStatusChanged() { console.log("watch", JSON.stringify({ reachable: svc.daemonReachable, connected: svc.status.connected, mode: svc.status.listeningMode, inUse: svc.status.inUseByOther })) }
      function onDaemonReachableChanged() { console.log("watch", JSON.stringify({ reachable: svc.daemonReachable })) }
    }
    Timer { interval: 2500; running: true; onTriggered: { console.log("settled", JSON.stringify({ reachable: svc.daemonReachable, connected: svc.status.connected })); console.log("content-height", Math.ceil(body.implicitHeight + Style.spacing.popupPadding * 2 + Style.spacing.lg)) } }

    PanelBody {
      id: body
      service: svc
      x: Style.spacing.popupPadding
      y: Style.spacing.popupPadding
      width: parent.width - Style.spacing.popupPadding * 2 + Style.spacing.lg
    }
  }
}
