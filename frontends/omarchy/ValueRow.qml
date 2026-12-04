pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import qs.Commons
import "Model.js" as Model

// Read-only row. Layout follows superultrainc/pods @ 661ebdd (MIT) ValueRow.qml.
Item {
  id: valueRow
  property var colors: ({})
  property string label: ""
  property string value: ""
  implicitHeight: valueLabel.implicitHeight + Style.spacing.rowPaddingX

  RowLayout {
    anchors.left: parent.left
    anchors.right: parent.right
    anchors.verticalCenter: parent.verticalCenter
    anchors.leftMargin: Style.spacing.controlPaddingX
    anchors.rightMargin: Style.spacing.controlPaddingX
    spacing: Style.spacing.rowGap

    Text {
      id: valueLabel
      textFormat: Text.PlainText
      text: valueRow.label
      color: colors.foreground
      font.family: Style.font.family
      font.pixelSize: Style.font.body
    }
    Text {
      textFormat: Text.PlainText
      Layout.fillWidth: true
      text: valueRow.value
      color: colors.quiet
      font.family: Style.font.family
      font.pixelSize: Style.font.bodySmall
      elide: Text.ElideRight
      horizontalAlignment: Text.AlignRight
    }
  }
}
