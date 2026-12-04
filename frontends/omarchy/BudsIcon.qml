import QtQuick

// A plain earbud pair, drawn from rounded rectangles so it takes the bar's ink at any size.
// (Pods draws Apple's own outlines; there is no Sony equivalent to copy.)
Item {
  id: root
  property real iconSize: 16
  property color color: "white"
  width: iconSize
  height: iconSize
  implicitWidth: iconSize
  implicitHeight: iconSize

  component Bud: Item {
    property bool mirror: false
    width: root.iconSize * 0.46
    height: root.iconSize
    // Head and stem.
    Rectangle {
      x: parent.mirror ? parent.width - width : 0
      y: root.iconSize * 0.08
      width: root.iconSize * 0.42
      height: width
      radius: width / 2
      color: root.color
    }
    Rectangle {
      x: parent.mirror ? parent.width - width - root.iconSize * 0.04 : root.iconSize * 0.04
      y: root.iconSize * 0.3
      width: Math.max(2, root.iconSize * 0.14)
      height: root.iconSize * 0.62
      radius: width / 2
      color: root.color
    }
  }

  Bud { x: 0 }
  Bud { x: root.iconSize * 0.54; mirror: true }
}
