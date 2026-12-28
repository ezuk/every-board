import CoreText
import SwiftUI

/// The typefaces of the two looks: Instrument Sans by day, Figtree with titles in Gloock by night.
/// A letter that the first file of a face lacks comes from the second, and then from the system.
enum Typeface {
    case day, night, nightTitle

    static func of(dark: Bool, title: Bool) -> Typeface {
        dark ? title ? .nightTitle : .night : .day
    }

    private var files: (String, String) {
        switch self {
        case .day: ("instrument-sans-latin-wght-normal", "instrument-sans-latin-ext-wght-normal")
        case .night: ("figtree-latin-wght-normal", "figtree-latin-ext-wght-normal")
        case .nightTitle: ("gloock-latin-400-normal", "gloock-latin-ext-400-normal")
        }
    }

    // A descriptor never changes once it is made.
    private nonisolated(unsafe) static let descriptors: [Typeface: CTFontDescriptor] = {
        var found: [Typeface: CTFontDescriptor] = [:]
        for face in [Typeface.day, .night, .nightTitle] {
            guard let main = read(face.files.0) else { continue }
            let more = [read(face.files.1)].compactMap(\.self)
            found[face] = CTFontDescriptorCreateCopyWithAttributes(
                main, [kCTFontCascadeListAttribute: more] as CFDictionary)
        }
        return found
    }()

    private static func read(_ file: String) -> CTFontDescriptor? {
        guard let url = Bundle.main.url(forResource: file, withExtension: "woff2"),
            let data = try? Data(contentsOf: url)
        else { return nil }
        return CTFontManagerCreateFontDescriptorFromData(data as CFData)
    }

    /// The font at a size in points and a weight from 400 to 700. Nothing if the files are missing.
    func font(size: CGFloat, weight: Int) -> UIFont? {
        guard var descriptor = Self.descriptors[self] else { return nil }
        if self != .nightTitle {
            let axis = 0x7767_6874 as NSNumber  // "wght"
            descriptor = CTFontDescriptorCreateCopyWithAttributes(
                descriptor, [kCTFontVariationAttribute: [axis: weight]] as CFDictionary)
        }
        return CTFontCreateWithFontDescriptor(descriptor, size, nil) as UIFont
    }
}

/// The few sizes of the app. Each follows the text size that the player has set.
enum TypeSize {
    /// The name of the app and of a game on its page.
    case huge
    /// The names on the large cards, and whose turn it is.
    case large
    /// Headings.
    case heading
    case body
    /// Second lines.
    case small

    var points: CGFloat {
        switch self {
        case .huge: 36
        case .large: 26
        case .heading: 21
        case .body: 17
        case .small: 15
        }
    }

    var style: (UIFont.TextStyle, Font.TextStyle) {
        switch self {
        case .huge: (.largeTitle, .largeTitle)
        case .large: (.title1, .title)
        case .heading: (.title3, .title3)
        case .body: (.body, .body)
        case .small: (.subheadline, .subheadline)
        }
    }

    /// Whether by night this is set in the serif of titles.
    var isTitle: Bool { self == .huge || self == .large || self == .heading }

    func font(dark: Bool, weight: Int, textSize: DynamicTypeSize, title: Bool? = nil) -> Font {
        let traits = UITraitCollection(preferredContentSizeCategory: UIContentSizeCategory(textSize))
        let size = UIFontMetrics(forTextStyle: style.0).scaledValue(
            for: points, compatibleWith: traits)
        let face = Typeface.of(dark: dark, title: title ?? isTitle)
        if let font = face.font(size: size, weight: weight) { return Font(font) }
        return .system(style.1, weight: weight >= 700 ? .bold : weight >= 600 ? .semibold : .regular)
    }
}

private struct Typed: ViewModifier {
    @Environment(\.colorScheme) private var scheme
    @Environment(\.dynamicTypeSize) private var textSize
    let size: TypeSize
    let weight: Int?
    let title: Bool?

    func body(content: Content) -> some View {
        let dark = scheme == .dark
        let serif = dark && (title ?? size.isTitle)
        let weight = weight ?? (size.isTitle ? 700 : 500)
        content
            .font(size.font(dark: dark, weight: weight, textSize: textSize, title: title))
            // Titles sit tight by day. The serif keeps its own spacing.
            .tracking(size.isTitle && !serif ? -size.points * 0.028 : 0)
    }
}

extension View {
    /// Sets the text in the typeface of the look, in one of the sizes of the app.
    func type(_ size: TypeSize, weight: Int? = nil, title: Bool? = nil) -> some View {
        modifier(Typed(size: size, weight: weight, title: title))
    }
}
