pragma ComponentBehavior: Bound

import QtQuick
import qs.Commons
import qs.Commons as Commons
import qs.Ui
import "Model.js" as Model

// The bar mark and its panel. Read-only in m2: the mark opens the panel, and nothing sends a command.
// Structure follows superultrainc/pods @ 661ebdd Panel.qml (MIT).
Panel {
  id: root
  moduleName: "xmbuds.panel"
  ipcTarget: "xmbuds"
  manageIpc: false

  readonly property var hideSetting: setting("hideWhenDisconnected", true)
  readonly property bool hideWhenDisconnected: typeof hideSetting === "boolean" ? hideSetting : true
  readonly property color markInk: svc.lowBattery ? Commons.Color.urgent
    : svc.connected ? button.foregroundDefault : Qt.rgba(button.foregroundDefault.r, button.foregroundDefault.g, button.foregroundDefault.b, 0.5)

  // Shown while earbuds are connected, or a battery is still known, or another app holds them.
  visible: !hideWhenDisconnected || svc.connected || svc.hasBattery || svc.status.inUseByOther
  implicitWidth: button.implicitWidth
  implicitHeight: button.implicitHeight

  onOpenedChanged: if (opened) {
    svc.refresh()
    Qt.callLater(function () {
      if (root.opened && panel.loadedContent) panel.loadedContent.forceActiveFocus()
    })
  }

  Service { id: svc }

  Commons.ShellIpc {
    target: root.ipcTarget
    function open(): void { root.open() }
    function close(): void { root.close() }
    function show(): void { root.open() }
    function hide(): void { root.close() }
    function toggle(): void { root.toggle() }
    function refresh(): string { svc.refresh(); return "ok" }
    function status(): string { return Model.barTooltip(svc.daemonReachable, svc.status) }
  }

  BarIconButton {
    id: button
    readonly property color foregroundDefault: root.barForeground
    anchors.fill: parent
    bar: root.bar
    foreground: root.markInk
    tooltipText: Model.barTooltip(svc.daemonReachable, svc.status)
    iconComponent: Component {
      BudsIcon { iconSize: button.iconSize; color: button.foreground; mono: true }
    }
    onPressed: function (buttonCode) { root.toggle() }
  }

  KeyboardPanel {
    id: panel
    anchorItem: button
    owner: root
    bar: root.bar
    open: root.opened
    focusTarget: panel.loadedContent
    contentWidth: panel.fittedContentWidth(Style.space(380))
    contentHeight: panel.fittedContentHeight(panel.loadedContentHeight, Style.space(560))

    content: PanelKeyCatcher {
      implicitHeight: body.implicitHeight
      anchors.fill: parent
      onCloseRequested: root.close()
      onTabRequested: function (direction) { root.switchPanel(direction) }
      onTextKey: function (t) { if (String(t).toLowerCase() === "r") svc.refresh() }

      PanelBody { id: body; service: svc }
    }
  }
}
