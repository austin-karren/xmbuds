// No QML imports. Derives the panel's inks from the Omarchy theme, so a theme change recolours it.
// Simplified from superultrainc/pods @ 661ebdd Contrast.js (MIT), which also repairs low-contrast themes.

function rgba(c, a) { return Qt.rgba(c.r, c.g, c.b, a) }

// fg and bg are theme colours; fill and border alphas come from Omarchy's own Style tokens.
function inks(fg, bg, accent, urgent, quietOpacity) {
  return {
    foreground: fg,
    quiet: rgba(fg, quietOpacity),
    urgent: urgent,
    separator: rgba(fg, 0.12),
    meterTrack: rgba(fg, 0.4),
    meterFill: fg,
    lowBattery: urgent,
    glyph: fg,
    sliderTrack: rgba(fg, 0.18),
    sliderFill: fg,
    toggleOn: accent,
    toggleOff: rgba(fg, 0.4),
    toggleOnKnob: accent,
    toggleOffKnob: rgba(fg, 0.85),
    hint: rgba(accent, 0.12),
    hintBorder: rgba(accent, 0.5)
  }
}
