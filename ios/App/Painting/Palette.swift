import SwiftUI

extension RGBA {
    var uiColor: UIColor { UIColor(cgColor: cgColor) }

    /// How much light it gives, as WCAG measures contrast.
    var luminance: Double {
        func linear(_ part: Double) -> Double {
            part <= 0.04045 ? part / 12.92 : pow((part + 0.055) / 1.055, 2.4)
        }
        return 0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)
    }

    /// The contrast of two solid colours, from 1 to 21.
    func contrast(with other: RGBA) -> Double {
        let (high, low) = (max(luminance, other.luminance), min(luminance, other.luminance))
        return (high + 0.05) / (low + 0.05)
    }
}

/// A colour with a value for light surroundings and one for dark ones.
struct Tone: Sendable {
    let light: RGBA
    let dark: RGBA

    init(_ light: UInt32, _ dark: UInt32) {
        self.light = RGBA(light)
        self.dark = RGBA(dark)
    }

    init(_ light: RGBA, _ dark: RGBA) {
        self.light = light
        self.dark = dark
    }

    func value(dark isDark: Bool) -> RGBA { isDark ? dark : light }

    /// The colour that follows the surroundings.
    var color: Color {
        let (light, dark) = (light.uiColor, dark.uiColor)
        return Color(UIColor { traits in traits.userInterfaceStyle == .dark ? dark : light })
    }
}

/// The colours of `docs/APPS.md`.
enum Palette {
    /// What everything lies on where no game gives it a colour.
    static let felt = Tone(0xFFFFFF, 0x260F20)
    /// Sheets and panels.
    static let sheet = Tone(0xFFFFFF, 0x3A1A30)
    /// The ground of fields and buttons on a page or a sheet.
    static let soft = Tone(RGBA(0xF3F1F5), RGBA(0xFFFFFF, alpha: 0.08))
    /// The ground of controls that lie on the colours of a world.
    static let floating = Tone(RGBA(0xFFFFFF), RGBA(0xFFFFFF, alpha: 0.09))
    static let ink = Tone(0x2B2140, 0xF4E3D3)
    static let quiet = Tone(0x655B7B, 0xCDB3A9)
    static let line = Tone(0xD9D5E0, 0x5C4153)
    /// What can be done now.
    static let act = Tone(0x2B2140, 0xFF9B85)
    static let onAct = Tone(0xFFFFFF, 0x2B0E1C)
    /// A switch that is on. Its knob is white, so it cannot be as light as the text.
    static let switchedOn = Tone(0x2B2140, 0xC8624F)
    static let danger = Tone(0xB3261E, 0xFFA59B)
    /// A sheet of paper or a plank, for boards that have no large area of their own.
    static let bare = Tone(0xFFFFFF, 0xB98A5C)

    /// The colour of a role in a scene.
    static func colour(of role: Ink.Role) -> Tone {
        switch role {
        case .target: Tone(0x2B2140, 0xFF9B85)
        case .selected: Tone(0xFFC43A, 0xFFD9A0)
        case .recent: Tone(RGBA(0xFFD23F, alpha: 0.6), RGBA(0xFF9B85, alpha: 0.4))
        case .taken: Tone(0xE2341D, 0xFF6A52)
        case .edge: Tone(RGBA(0xFFFFFF, alpha: 0.9), RGBA(0x2A1210, alpha: 0.9))
        case .danger: Tone(0xB3261E, 0xFF8A7A)
        case .label: quiet
        }
    }
}
