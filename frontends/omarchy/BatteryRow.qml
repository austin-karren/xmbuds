pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import qs.Commons
import "Model.js" as Model

// Read-only row. Layout follows superultrainc/pods @ 661ebdd (MIT) PodRow.qml.
Item {
  id: batteryRow
  property var colors: ({})
  property string label: ""
  property var battery: Model.defaultStatus().left
  readonly property bool low: Model.isLow(battery)
  implicitHeight: layout.implicitHeight

  RowLayout {
    id: layout
    anchors.left: parent.left
    anchors.right: parent.right
    anchors.leftMargin: Style.spacing.controlPaddingX
    anchors.rightMargin: Style.spacing.controlPaddingX
    spacing: Style.spacing.rowGap

    Text {
      textFormat: Text.PlainText
      text: batteryRow.label
      color: colors.quiet
      font.family: Style.font.family
      font.pixelSize: Style.font.bodySmall
      Layout.preferredWidth: Math.max(Style.space(44), implicitWidth + Style.spacing.controlPaddingX)
    }

    Rectangle {
      id: track
      Layout.fillWidth: true
      Layout.alignment: Qt.AlignVCenter
      implicitHeight: Style.spacing.md
      radius: height / 2
      color: colors.trackFill
      border.width: Style.spacing.hairline
      border.color: colors.meterTrack

      Rectangle {
        width: track.width * Model.levelFraction(batteryRow.battery.level)
        height: parent.height
        radius: parent.radius
        color: batteryRow.low ? colors.lowBattery : colors.meterFill
      }
    }

    Text {
      textFormat: Text.PlainText
      text: Model.levelText(batteryRow.battery.level)
      color: batteryRow.low ? colors.urgent : colors.foreground
      font.family: Style.font.family
      font.pixelSize: Style.font.bodySmall
      horizontalAlignment: Text.AlignRight
      Layout.preferredWidth: Style.space(38)
    }

    Text {
      textFormat: Text.PlainText
      text: Model.batteryMeta(batteryRow.battery)
      color: colors.quiet
      font.family: Style.font.family
      font.pixelSize: Style.font.caption
      elide: Text.ElideRight
      horizontalAlignment: Text.AlignRight
      Layout.preferredWidth: Style.space(56)
    }
  }
}
