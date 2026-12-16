import QtQuick
import QtQuick.Window

// The WF-1000XM6 pair, drawn for this project from the bud's silhouette: a rounded capsule body
// with the eartip low on the inner side and two microphone meshes. Two tones: the body in `color`,
// the eartip and mic meshes in `detail`. With `mono` (the bar button) it is one tone: the tip joins
// the body in `color` and the meshes are dropped, so it reads at about 12 px on any bar.
// Follows Pods' AirPodsIcon.qml (superultrainc/pods @ 661ebdd, MIT) in how it is fitted and
// rasterised, and in dropping the fine detail below a pixel threshold. The outline itself is ours;
// no Apple artwork and no Sony photo is traced.
Item {
  id: root
  property real iconSize: 16
  property color color: "white"
  // Muted tone for the grilles and eartip; opaque. Callers mix it from the theme (foreground toward background).
  property color detail: Qt.rgba(color.r * 0.35, color.g * 0.35, color.b * 0.35, 1)
  // One tone, no meshes: for the bar.
  property bool mono: false
  // Width over height. 1 is a square slot; 1.15 keeps the pair close to the footprint of the earlier mark.
  property real aspect: 1.15
  width: iconSize * aspect
  height: iconSize
  implicitWidth: iconSize * aspect
  implicitHeight: iconSize

  readonly property var ink: [3.6, 1.7, 66.8, 39.5]
  readonly property real boxAspect: aspect
  readonly property real vbW: Math.max(ink[2], ink[3] * aspect)
  readonly property real vbH: vbW / aspect
  readonly property string viewBox: [ink[0] - (vbW - ink[2]) / 2, ink[1] - (vbH - ink[3]) / 2, vbW, vbH].join(" ")

  readonly property real devicePixelRatio: Window.window ? Window.window.devicePixelRatio : Screen.devicePixelRatio
  readonly property int pixelsH: Math.max(1, Math.round(iconSize * devicePixelRatio))
  readonly property int pixelsW: Math.max(1, Math.round(iconSize * aspect * devicePixelRatio))
  // Below this physical height the mic rings fall under a pixel and read as noise.
  readonly property int detailThresholdPixels: 28
  readonly property bool simplified: mono || pixelsH < detailThresholdPixels

  // Qt formats translucent colours as #AARRGGBB, which SVG rejects, so colours go in opaque and alpha rides on the Image.
  function hex(c) { return Qt.rgba(c.r, c.g, c.b, 1).toString() }

  function bud() {
    const c = hex(color), d = hex(detail)
    let s = '<rect x="22" y="25" width="12" height="12" rx="6" transform="rotate(-20 28 31)" fill="' + (mono ? c : d) + '"/>'
      + '<rect x="5" y="2" width="22" height="34" rx="11" fill="' + c + '"/>'
    if (!mono) s += '<circle cx="16" cy="8.6" r="2.5" fill="' + d + '"/>'
      + '<circle cx="16" cy="29.6" r="2.5" fill="' + d + '"/>'
    if (!simplified) {
      s += '<circle cx="16" cy="8.6" r="3.7" fill="none" stroke="' + d + '" stroke-width="0.7"/>'
        + '<circle cx="16" cy="29.6" r="3.7" fill="none" stroke="' + d + '" stroke-width="0.7"/>'
    }
    return s
  }

  readonly property string svgSource: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="' + viewBox + '">'
    + '<g transform="rotate(-12 16 19)">' + bud() + '</g>'
    + '<g transform="translate(74 0) scale(-1 1) rotate(-12 16 19)">' + bud() + '</g></svg>'

  // Rasterised at whole device pixels, so the mark is as sharp as the output allows at 1x, 1.5x and 2x.
  Image {
    width: root.pixelsW / root.devicePixelRatio
    height: root.pixelsH / root.devicePixelRatio
    anchors.centerIn: parent
    opacity: root.color.a
    smooth: true
    sourceSize: Qt.size(root.pixelsW, root.pixelsH)
    source: "data:image/svg+xml;utf8," + encodeURIComponent(root.svgSource)
  }
}
