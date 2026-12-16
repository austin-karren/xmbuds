pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import qs.Commons
import qs.Ui
import "Model.js" as Model

// Read-only row. Layout follows superultrainc/pods @ 661ebdd (MIT) ToggleRow.qml.
Item {
  id: switchRow
  property var colors: ({})
  property string label: ""
  property string caption: ""
  property bool checked: false
  implicitHeight: Math.max(content.implicitHeight, mark.implicitHeight) + Style.spacing.rowPaddingX

  RowLayout {
    anchors.left: parent.left
    anchors.right: parent.right
    anchors.verticalCenter: parent.verticalCenter
    anchors.leftMargin: Style.spacing.controlPaddingX
    anchors.rightMargin: Style.spacing.controlPaddingX
    spacing: Style.spacing.rowGap

    ColumnLayout {
      id: content
      Layout.fillWidth: true
      spacing: Style.spacing.hairline
      Text {
        textFormat: Text.PlainText
        Layout.fillWidth: true
        text: switchRow.label
        color: colors.foreground
        font.family: Style.font.family
        font.pixelSize: Style.font.body
        elide: Text.ElideRight
      }
      Text {
        textFormat: Text.PlainText
        Layout.fillWidth: true
        text: switchRow.caption
        color: colors.quiet
        font.family: Style.font.family
        font.pixelSize: Style.font.caption
        wrapMode: Text.WordWrap
      }
    }

    // The shell's own ToggleSwitch (Ui/ToggleSwitch.qml), so it matches every native toggle. Display only:
    // no click, no cursor ring (m2 is read-only).
    ToggleSwitch { id: mark; Layout.alignment: Qt.AlignVCenter; checked: switchRow.checked; interactive: false }
  }
}
