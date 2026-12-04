pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import qs.Commons
import "Model.js" as Model

// Read-only row. Layout follows superultrainc/pods @ 661ebdd (MIT) ModeRow.qml.
Item {
  id: modeRow
  property var colors: ({})
  property string label: ""
  property bool selected: false
  implicitHeight: modeLabel.implicitHeight + Style.spacing.rowPaddingX

  RowLayout {
    anchors.left: parent.left
    anchors.right: parent.right
    anchors.verticalCenter: parent.verticalCenter
    anchors.leftMargin: Style.spacing.controlPaddingX
    anchors.rightMargin: Style.spacing.controlPaddingX
    spacing: Style.spacing.rowGap

    Text {
      id: modeLabel
      textFormat: Text.PlainText
      Layout.fillWidth: true
      text: modeRow.label
      color: modeRow.selected ? colors.foreground : colors.quiet
      font.family: Style.font.family
      font.pixelSize: Style.font.body
      elide: Text.ElideRight
    }

    Text {
      textFormat: Text.PlainText
      text: Model.GLYPH_CHECK
      color: colors.glyph
      font.family: Style.font.family
      font.pixelSize: Style.font.icon
      opacity: modeRow.selected ? 1.0 : 0.0
    }
  }
}
