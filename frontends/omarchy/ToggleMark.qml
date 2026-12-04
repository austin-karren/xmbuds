pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import qs.Commons
import "Model.js" as Model

// Read-only row. Layout follows superultrainc/pods @ 661ebdd (MIT) ToggleRow.qml.
Rectangle {
  id: mark
  property var colors: ({})
  property bool checked: false
  readonly property real knobSize: Math.max(Style.spacing.md, Math.round(height * 0.72))
  readonly property real knobInset: Math.max(Style.spacing.hairline, Math.round((height - knobSize) / 2))
  implicitHeight: Math.max(Style.space(22), Math.round(Style.spacing.controlHeight * 0.55))
  implicitWidth: Math.round(implicitHeight * 1.9)
  radius: Style.cornerRadius > 0 ? height / 2 : 0
  color: checked ? colors.trackFill : colors.toggleOffFill
  border.width: Style.spacing.hairline
  border.color: checked ? colors.toggleOn : colors.toggleOff

  Rectangle {
    width: mark.knobSize
    height: width
    anchors.verticalCenter: parent.verticalCenter
    x: mark.checked ? mark.width - width - mark.knobInset : mark.knobInset
    radius: Style.cornerRadius > 0 ? width / 2 : 0
    color: mark.checked ? colors.toggleOnKnob : colors.toggleOffKnob
  }
}
