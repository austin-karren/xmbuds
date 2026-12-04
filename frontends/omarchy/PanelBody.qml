pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Layouts
import qs.Commons
import qs.Commons as Commons
import qs.Ui
import "Model.js" as Model
import "Palette.js" as Palette

// The panel's sections, in Pods' order and style (superultrainc/pods @ 661ebdd Panel.qml, MIT):
// header, battery, listening mode, Speak-to-Chat, connection. Read-only: nothing here takes input.
Column {
  id: body
  // The Service the panel reads.
  required property var service

  readonly property var s: service.status
  readonly property color fg: Commons.Color.popups.text
  readonly property color bg: Commons.Color.popups.background
  readonly property var inks: Palette.inks(fg, bg, Commons.Color.accent, Commons.Color.urgent, 0.6)
  readonly property var colors: ({
    foreground: inks.foreground, quiet: inks.quiet, urgent: inks.urgent,
    trackFill: Style.selectedFillFor(fg, Commons.Color.accent, Commons.Color.urgent),
    toggleOffFill: Style.normalFillFor(fg, Commons.Color.accent, Commons.Color.urgent),
    meterTrack: inks.meterTrack, meterFill: inks.meterFill, lowBattery: inks.lowBattery,
    glyph: inks.glyph, sliderTrack: inks.sliderTrack, sliderFill: inks.sliderFill,
    toggleOn: inks.toggleOn, toggleOff: inks.toggleOff,
    toggleOnKnob: inks.toggleOnKnob, toggleOffKnob: inks.toggleOffKnob
  })

  // A control shows only when the device lists it, and only while connected.
  readonly property bool live: service.connected
  readonly property bool batteryVisible: service.hasBattery
  readonly property var modes: live ? Model.availableModes(s.caps) : []
  readonly property bool modesVisible: modes.length > 0
  readonly property bool ambientVisible: modesVisible && s.listeningMode === Model.MODE_AMBIENT
    && s.caps.ambientLevel !== null && s.ambientLevel !== null
  readonly property bool chatVisible: live && s.caps.speakToChat && s.speakToChat !== null
  readonly property bool connectionVisible: Model.showsConnection(s)
  readonly property bool guidanceVisible: !live && !batteryVisible

  width: parent ? parent.width : implicitWidth
  spacing: Style.spacing.xxl

  RowLayout {
    width: parent.width
    spacing: Style.spacing.panelGap

    BudsIcon {
      iconSize: Math.round(Style.font.displayLarge * 1.2)
      color: body.live ? body.inks.foreground : body.inks.quiet
      detail: Qt.tint(body.bg, Qt.rgba(body.fg.r, body.fg.g, body.fg.b, 0.38))
    }

    ColumnLayout {
      Layout.fillWidth: true
      spacing: Style.spacing.xxs

      Text {
        Layout.fillWidth: true
        textFormat: Text.PlainText
        text: body.s.model || Model.DEFAULT_NAME
        color: body.inks.foreground
        font.family: Style.font.family
        font.pixelSize: Style.font.title
        font.bold: true
        elide: Text.ElideRight
      }

      Text {
        Layout.fillWidth: true
        textFormat: Text.PlainText
        text: Model.caption(body.service.daemonReachable, body.s).toUpperCase()
        color: body.s.inUseByOther ? body.inks.urgent : body.inks.quiet
        font.family: Style.font.family
        font.pixelSize: Style.font.caption
        font.bold: true
        font.letterSpacing: 1.2
        elide: Text.ElideRight
      }
    }
  }

  Text {
    visible: body.service.lastError !== "" && body.service.daemonReachable
    width: parent.width
    textFormat: Text.PlainText
    text: body.service.lastError
    color: body.inks.urgent
    font.family: Style.font.family
    font.pixelSize: Style.font.bodySmall
    wrapMode: Text.WordWrap
  }

  Column {
    visible: body.batteryVisible
    width: parent.width
    spacing: Style.spacing.xl

    PanelSectionHeader {
      text: Model.LABEL_BATTERY.toUpperCase()
      foreground: body.inks.foreground
      fontFamily: Style.font.family
    }

    Column {
      width: parent.width
      spacing: Style.spacing.md
      BatteryRow { colors: body.colors; visible: body.s.caps.batteryLeftRight; width: parent.width; label: Model.LABEL_LEFT; battery: body.s.left }
      BatteryRow { colors: body.colors; visible: body.s.caps.batteryLeftRight; width: parent.width; label: Model.LABEL_RIGHT; battery: body.s.right }
      BatteryRow { colors: body.colors; visible: body.s.caps.batteryCase; width: parent.width; label: Model.LABEL_CASE; battery: body.s.caseBattery }
    }
  }

  PanelSeparator { visible: body.batteryVisible && (body.modesVisible || body.chatVisible || body.connectionVisible); foreground: body.inks.foreground }

  Column {
    visible: body.modesVisible
    width: parent.width
    spacing: Style.spacing.xl

    PanelSectionHeader {
      text: Model.LABEL_LISTENING_MODE.toUpperCase()
      foreground: body.inks.foreground
      fontFamily: Style.font.family
    }

    Column {
      width: parent.width
      spacing: Style.spacing.md

      Repeater {
        model: body.modes
        ModeRow {
          required property string modelData
          colors: body.colors
          width: parent.width
          label: Model.modeName(modelData)
          selected: body.s.listeningMode === modelData
        }
      }

      LevelRow {
        colors: body.colors
        visible: body.ambientVisible
        width: parent.width
        level: body.s.ambientLevel
        range: body.s.caps.ambientLevel
      }
    }
  }

  PanelSeparator { visible: body.chatVisible && (body.modesVisible || body.batteryVisible); foreground: body.inks.foreground }

  SwitchRow {
    colors: body.colors
    visible: body.chatVisible
    width: parent.width
    label: Model.LABEL_SPEAK_TO_CHAT
    caption: Model.CAPTION_SPEAK_TO_CHAT
    checked: body.s.speakToChat === true
  }

  PanelSeparator { visible: body.connectionVisible; foreground: body.inks.foreground }

  Column {
    visible: body.connectionVisible
    width: parent.width
    spacing: Style.spacing.md

    PanelSectionHeader {
      text: Model.LABEL_CONNECTION.toUpperCase()
      foreground: body.inks.foreground
      fontFamily: Style.font.family
    }

    ValueRow { colors: body.colors; width: parent.width; label: Model.LABEL_MODE; value: Model.connectionModeName(body.s.connectionMode) }
    ValueRow { colors: body.colors; width: parent.width; label: Model.LABEL_CODEC; value: Model.codecName(body.s.codec) }

    // Explains how to switch and never switches (ADR-0003). It takes no click.
    Rectangle {
      visible: Model.showsLeAudioHint(body.s)
      width: parent.width
      implicitHeight: hint.implicitHeight + Style.spacing.rowPaddingX * 2
      radius: Style.cornerRadius
      color: body.inks.hint
      border.width: Style.spacing.hairline
      border.color: body.inks.hintBorder

      Column {
        id: hint
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        anchors.leftMargin: Style.spacing.controlPaddingX
        anchors.rightMargin: Style.spacing.controlPaddingX
        spacing: Style.spacing.labelGap

        Text {
          width: parent.width
          textFormat: Text.PlainText
          text: Model.LE_AUDIO_HINT_TITLE
          color: body.inks.foreground
          font.family: Style.font.family
          font.pixelSize: Style.font.body
          font.bold: true
        }
        Text {
          width: parent.width
          textFormat: Text.PlainText
          text: Model.LE_AUDIO_HINT
          color: body.inks.quiet
          font.family: Style.font.family
          font.pixelSize: Style.font.caption
          wrapMode: Text.WordWrap
        }
      }
    }
  }

  Text {
    visible: body.guidanceVisible
    width: parent.width
    textFormat: Text.PlainText
    text: body.service.daemonReachable
      ? (body.s.inUseByOther ? "Another app holds the control link. Close Sony Sound Connect to see your earbuds here." : "Connect your earbuds to see battery and listening mode.")
      : Model.DAEMON_DOWN_GUIDANCE
    color: body.inks.quiet
    font.family: Style.font.family
    font.pixelSize: Style.font.bodySmall
    wrapMode: Text.WordWrap
    horizontalAlignment: Text.AlignHCenter
  }
}
