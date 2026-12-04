import QtQuick
import QtQuick.Window

// The WF-1000XM6 pair, drawn for this project from the bud's silhouette: a rounded capsule body
// with the eartip stub low on the inner side and two microphone meshes. Style follows Pods'
// AirPodsIcon.qml (superultrainc/pods @ 661ebdd, MIT): one filled silhouette, cutouts for the
// mesh, a simplified outline when the mesh would fall under a pixel. The outline itself is ours;
// no Apple artwork and no Sony photo is traced.
Item {
  id: root
  property real iconSize: 16
  property color color: "white"
  width: iconSize
  height: iconSize
  implicitWidth: iconSize
  implicitHeight: iconSize

  // Ink box of the pair in artboard units (x, y, width, height). The glyph is fitted to it, so
  // the mark is centred and fills the square.
  readonly property var ink: [4.04, 3.08, 59.92, 33.54]
  readonly property real side: Math.max(ink[2], ink[3])
  readonly property string viewBox: [
    ink[0] - (side - ink[2]) / 2,
    ink[1] - (side - ink[3]) / 2,
    side,
    side
  ].join(" ")

  // Wayland reports the true fractional scale on the window; Screen.devicePixelRatio rounds up.
  readonly property real devicePixelRatio: Window.window ? Window.window.devicePixelRatio : Screen.devicePixelRatio
  readonly property int devicePixels: Math.max(1, Math.round(iconSize * devicePixelRatio))
  // Below this physical size the mesh cutouts shrink under a pixel and read as noise.
  readonly property int detailThresholdPixels: 28
  readonly property bool simplified: devicePixels < detailThresholdPixels

  // Qt formats translucent colours as #AARRGGBB, which SVG rejects, so opacity rides on the Image.
  readonly property string opaqueFill: Qt.rgba(color.r, color.g, color.b, 1).toString()

  // One bud, left side, tilted 10 degrees; the right bud is the same path mirrored across x = 34.
  readonly property string budSolid: "M15.5 3H15.5A10.5 10.5 0 0 1 26 13.5V24.5A10.5 10.5 0 0 1 15.5 35H15.5A10.5 10.5 0 0 1 5 24.5V13.5A10.5 10.5 0 0 1 15.5 3Z M25 29H25A4 4 0 0 1 29 33V34.5A4 4 0 0 1 25 38.5H25A4 4 0 0 1 21 34.5V33A4 4 0 0 1 25 29Z"
  readonly property string budMesh: "M11.5 9.3A2.5 2.5 0 1 0 16.5 9.3A2.5 2.5 0 1 0 11.5 9.3ZM15.3 28.6A2.2 2.2 0 1 0 19.7 28.6A2.2 2.2 0 1 0 15.3 28.6Z"
  readonly property string svgSource: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="' + viewBox + '">'
    + '<path fill="' + opaqueFill + '" transform="rotate(-10 15.5 19)" d="' + budSolid + (simplified ? "" : " " + budMesh) + '"/>'
    + '<path fill="' + opaqueFill + '" transform="translate(68 0) scale(-1 1) rotate(-10 15.5 19)" d="' + budSolid + (simplified ? "" : " " + budMesh) + '"/>'
    + '</svg>'

  // Rasterised at whole device pixels, so the mark is as sharp as the output allows at 1x, 1.5x and 2x.
  Image {
    width: root.devicePixels / root.devicePixelRatio
    height: width
    anchors.centerIn: parent
    opacity: root.color.a
    smooth: true
    sourceSize: Qt.size(root.devicePixels, root.devicePixels)
    source: "data:image/svg+xml;utf8," + encodeURIComponent(root.svgSource)
  }
}
