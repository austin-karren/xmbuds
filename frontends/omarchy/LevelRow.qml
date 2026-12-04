pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import qs.Commons
import "Model.js" as Model

// Read-only row. Layout follows superultrainc/pods @ 661ebdd (MIT) SliderRow.qml.
Item {
  id: levelRow
  property var colors: ({})
  property var level: "auto"
  property var range: ({ min: 1, max: 20 })
  readonly property bool isAuto: level === "auto"
  readonly property real fraction: isAuto || !range ? 0
    : Math.max(0, Math.min(1, (level - range.min) / (range.max - range.min)))
  implicitHeight: column.implicitHeight + Style.spacing.controlGap

  Column {
    id: column
    anchors.left: parent.left
    anchors.right: parent.right
    anchors.verticalCenter: parent.verticalCenter
    anchors.leftMargin: Style.spacing.controlPaddingX
    anchors.rightMargin: Style.spacing.controlPaddingX
    spacing: Style.spacing.labelGap

    RowLayout {
      width: parent.width
      Text {
        Layout.fillWidth: true
        textFormat: Text.PlainText
        text: Model.LABEL_AMBIENT_LEVEL
        color: colors.quiet
        font.family: Style.font.family
        font.pixelSize: Style.font.bodySmall
      }
      Text {
        textFormat: Text.PlainText
        text: Model.ambientText(levelRow.level)
        color: colors.foreground
        font.family: Style.font.family
        font.pixelSize: Style.font.bodySmall
      }
    }

    Item {
      width: parent.width
      height: Math.max(Style.space(22), Style.space(14) + Style.spacing.md)
      opacity: levelRow.isAuto ? 0.4 : 1.0

      Rectangle {
        id: sliderTrack
        anchors.verticalCenter: parent.verticalCenter
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.leftMargin: Style.space(7)
        anchors.rightMargin: Style.space(7)
        height: Math.max(4, Math.round(Style.spacing.controlHeight * 0.11))
        radius: height / 2
        color: colors.sliderTrack

        Rectangle {
          width: sliderTrack.width * levelRow.fraction
          height: parent.height
          radius: parent.radius
          color: colors.sliderFill
        }
      }

      Rectangle {
        visible: !levelRow.isAuto
        width: Style.space(14)
        height: width
        radius: width / 2
        color: colors.sliderFill
        anchors.verticalCenter: sliderTrack.verticalCenter
        x: sliderTrack.x + sliderTrack.width * levelRow.fraction - width / 2
      }
    }
  }
}
