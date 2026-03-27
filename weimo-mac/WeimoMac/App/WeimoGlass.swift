import AppKit
import SwiftUI

struct WeimoPalette {
    let background: NSColor
    let foreground: NSColor
    let muted: NSColor
    let mutedForeground: NSColor
    let panel: NSColor
    let panelSoft: NSColor
    let border: NSColor
    let input: NSColor
    let primary: NSColor
    let accent: NSColor
}

enum WeimoTheme {
    static let light = WeimoPalette(
        background: .weimoHex(0xF8F5F1),
        foreground: .weimoHex(0x1B232C),
        muted: .weimoHex(0xEFEBE7),
        mutedForeground: .weimoHex(0x646F7D),
        panel: .weimoHex(0xFFFFFF),
        panelSoft: .weimoHex(0xF4F1EB),
        border: .weimoHex(0xDCD6D0),
        input: .weimoHex(0xE6E0DB),
        primary: .weimoHex(0xCA4E21),
        accent: .weimoHex(0xEEE9E2)
    )

    static let dark = WeimoPalette(
        background: .weimoHex(0x161B22),
        foreground: .weimoHex(0xF3F1EC),
        muted: .weimoHex(0x252A32),
        mutedForeground: .weimoHex(0xBEB6AC),
        panel: .weimoHex(0x191E24),
        panelSoft: .weimoHex(0x222830),
        border: .weimoHex(0x343A42),
        input: .weimoHex(0x2C323A),
        primary: .weimoHex(0xF38144),
        accent: .weimoHex(0x272D35)
    )

    enum NSColors {
        static let background = dynamic("background", \.background)
        static let foreground = dynamic("foreground", \.foreground)
        static let muted = dynamic("muted", \.muted)
        static let mutedForeground = dynamic("mutedForeground", \.mutedForeground)
        static let panel = dynamic("panel", \.panel)
        static let panelSoft = dynamic("panelSoft", \.panelSoft)
        static let border = dynamic("border", \.border)
        static let input = dynamic("input", \.input)
        static let primary = dynamic("primary", \.primary)
        static let accent = dynamic("accent", \.accent)
    }

    static let background = Color(nsColor: NSColors.background)
    static let foreground = Color(nsColor: NSColors.foreground)
    static let muted = Color(nsColor: NSColors.muted)
    static let secondaryText = Color(nsColor: NSColors.mutedForeground)
    static let panel = Color(nsColor: NSColors.panel)
    static let panelSoft = Color(nsColor: NSColors.panelSoft)
    static let border = Color(nsColor: NSColors.border)
    static let input = Color(nsColor: NSColors.input)
    static let primary = Color(nsColor: NSColors.primary)
    static let accentFill = Color(nsColor: NSColors.accent)
    static let tertiaryText = Color(nsColor: NSColors.mutedForeground).opacity(0.72)

    static func palette(for colorScheme: ColorScheme) -> WeimoPalette {
        colorScheme == .dark ? dark : light
    }

    static func palette(for appearance: NSAppearance) -> WeimoPalette {
        switch appearance.bestMatch(from: [.darkAqua, .vibrantDark, .aqua, .vibrantLight]) {
        case .some(.darkAqua), .some(.vibrantDark):
            return dark
        default:
            return light
        }
    }

    static func glassFallbackFill(for role: WeimoGlassRole, colorScheme: ColorScheme) -> Color {
        switch role {
        case .hero:
            return panel.opacity(colorScheme == .dark ? 0.82 : 0.9)
        case .panel, .overlay:
            return panel.opacity(colorScheme == .dark ? 0.78 : 0.86)
        case .toolbar:
            return panelSoft.opacity(colorScheme == .dark ? 0.84 : 0.9)
        case .card:
            return panel.opacity(colorScheme == .dark ? 0.74 : 0.82)
        case .chip:
            return accentFill.opacity(colorScheme == .dark ? 0.94 : 0.98)
        case .editorPane:
            return panel.opacity(colorScheme == .dark ? 0.76 : 0.84)
        }
    }

    static func glassDefaultTint(for role: WeimoGlassRole, colorScheme: ColorScheme) -> Color? {
        switch role {
        case .hero:
            return primary.opacity(colorScheme == .dark ? 0.16 : 0.08)
        case .panel, .toolbar, .card, .chip, .editorPane, .overlay:
            return nil
        }
    }

    static func sceneGradient(for colorScheme: ColorScheme) -> [Color] {
        let palette = palette(for: colorScheme)

        if colorScheme == .dark {
            return [
                Color(nsColor: mix(palette.panel, with: palette.background, fraction: 0.16)),
                Color(nsColor: mix(palette.panelSoft, with: palette.background, fraction: 0.08)),
                Color(nsColor: palette.background),
            ]
        }

        return [
            Color(nsColor: mix(palette.panel, with: palette.background, fraction: 0.2)),
            Color(nsColor: mix(palette.panelSoft, with: palette.background, fraction: 0.08)),
            Color(nsColor: palette.background),
        ]
    }

    static func sceneOrbTints(for style: WeimoSceneBackground.Style, colorScheme: ColorScheme) -> [Color] {
        let palette = palette(for: colorScheme)
        let warmOrb = Color(nsColor: palette.primary)
        let softOrb = Color(nsColor: mix(palette.primary, with: palette.accent, fraction: 0.72))

        return [
            warmOrb.opacity(style.primaryOrbOpacity(for: colorScheme)),
            softOrb.opacity(style.secondaryOrbOpacity(for: colorScheme)),
        ]
    }

    static func sceneWash(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark ? panel.opacity(0.12) : Color.white.opacity(0.16)
    }

    static func inputFill(for colorScheme: ColorScheme) -> Color {
        input.opacity(colorScheme == .dark ? 0.9 : 0.96)
    }

    static func heatmapBackground(for colorScheme: ColorScheme) -> Color {
        Color(nsColor: heatmapBackgroundResolvedColor(for: colorScheme))
    }

    static func heatmapBackgroundResolvedColor(for colorScheme: ColorScheme) -> NSColor {
        let palette = palette(for: colorScheme)
        return mix(palette.panelSoft, with: palette.panel, fraction: colorScheme == .dark ? 0.08 : 0.14)
    }

    static func heatmapResolvedColor(for count: Int, colorScheme: ColorScheme) -> NSColor {
        let palette = palette(for: colorScheme)

        switch count {
        case ..<1:
            return mix(palette.accent, with: palette.border, fraction: colorScheme == .dark ? 0.42 : 0.34)
        case 1:
            return palette.primary.withAlphaComponent(colorScheme == .dark ? 0.28 : 0.2)
        case 2...3:
            return palette.primary.withAlphaComponent(colorScheme == .dark ? 0.45 : 0.38)
        case 4...5:
            return palette.primary.withAlphaComponent(colorScheme == .dark ? 0.62 : 0.56)
        default:
            return palette.primary.withAlphaComponent(colorScheme == .dark ? 0.82 : 0.78)
        }
    }

    static func heatmapColor(for count: Int, colorScheme: ColorScheme) -> Color {
        Color(nsColor: heatmapResolvedColor(for: count, colorScheme: colorScheme))
    }

    private static func dynamic(
        _ name: String,
        _ keyPath: KeyPath<WeimoPalette, NSColor>
    ) -> NSColor {
        NSColor(name: NSColor.Name("WeimoTheme.\(name)")) { appearance in
            palette(for: appearance)[keyPath: keyPath]
        }
    }

    private static func mix(_ start: NSColor, with end: NSColor, fraction: CGFloat) -> NSColor {
        let from = start.usingColorSpace(.sRGB) ?? start
        let to = end.usingColorSpace(.sRGB) ?? end

        return NSColor(
            srgbRed: from.redComponent + ((to.redComponent - from.redComponent) * fraction),
            green: from.greenComponent + ((to.greenComponent - from.greenComponent) * fraction),
            blue: from.blueComponent + ((to.blueComponent - from.blueComponent) * fraction),
            alpha: from.alphaComponent + ((to.alphaComponent - from.alphaComponent) * fraction)
        )
    }
}

enum WeimoGlassRole {
    case hero
    case panel
    case toolbar
    case card
    case chip
    case editorPane
    case overlay

    var cornerRadius: CGFloat {
        switch self {
        case .hero:
            return 30
        case .panel, .overlay:
            return 26
        case .toolbar, .editorPane:
            return 22
        case .card:
            return 20
        case .chip:
            return 999
        }
    }

    func defaultTint(for colorScheme: ColorScheme) -> Color? {
        WeimoTheme.glassDefaultTint(for: self, colorScheme: colorScheme)
    }

    var borderOpacity: Double {
        switch self {
        case .hero:
            return 0.2
        case .panel, .toolbar, .overlay:
            return 0.16
        case .card, .editorPane:
            return 0.14
        case .chip:
            return 0.12
        }
    }

    var shadowOpacity: Double {
        switch self {
        case .hero:
            return 0.12
        case .panel, .toolbar, .overlay:
            return 0.08
        case .card, .editorPane:
            return 0.06
        case .chip:
            return 0.03
        }
    }

    var shadowRadius: CGFloat {
        switch self {
        case .hero:
            return 28
        case .panel, .overlay:
            return 18
        case .toolbar, .card, .editorPane:
            return 14
        case .chip:
            return 8
        }
    }

    var shadowYOffset: CGFloat {
        switch self {
        case .hero:
            return 18
        case .panel, .overlay:
            return 12
        case .toolbar, .card, .editorPane:
            return 8
        case .chip:
            return 4
        }
    }

    func fallbackFill(for colorScheme: ColorScheme) -> Color {
        WeimoTheme.glassFallbackFill(for: self, colorScheme: colorScheme)
    }
}

struct WeimoSceneBackground: View {
    @Environment(\.colorScheme) private var colorScheme

    enum Style {
        case auth
        case workspace
        case editor
        case settings

        func primaryOrbOpacity(for colorScheme: ColorScheme) -> Double {
            switch self {
            case .auth:
                return colorScheme == .dark ? 0.2 : 0.14
            case .workspace:
                return colorScheme == .dark ? 0.18 : 0.12
            case .editor:
                return colorScheme == .dark ? 0.16 : 0.1
            case .settings:
                return colorScheme == .dark ? 0.14 : 0.09
            }
        }

        func secondaryOrbOpacity(for colorScheme: ColorScheme) -> Double {
            switch self {
            case .auth:
                return colorScheme == .dark ? 0.14 : 0.12
            case .workspace:
                return colorScheme == .dark ? 0.12 : 0.1
            case .editor:
                return colorScheme == .dark ? 0.1 : 0.08
            case .settings:
                return colorScheme == .dark ? 0.09 : 0.07
            }
        }

        func leadingOrbOffset(in size: CGSize) -> CGSize {
            switch self {
            case .auth:
                return CGSize(width: -size.width * 0.24, height: -size.height * 0.2)
            case .workspace:
                return CGSize(width: -size.width * 0.2, height: -size.height * 0.16)
            case .editor:
                return CGSize(width: -size.width * 0.18, height: -size.height * 0.22)
            case .settings:
                return CGSize(width: -size.width * 0.22, height: -size.height * 0.14)
            }
        }

        func trailingOrbOffset(in size: CGSize) -> CGSize {
            switch self {
            case .auth:
                return CGSize(width: size.width * 0.28, height: size.height * 0.18)
            case .workspace:
                return CGSize(width: size.width * 0.24, height: size.height * 0.14)
            case .editor:
                return CGSize(width: size.width * 0.3, height: size.height * 0.2)
            case .settings:
                return CGSize(width: size.width * 0.26, height: size.height * 0.12)
            }
        }
    }

    let style: Style

    var body: some View {
        GeometryReader { proxy in
            let size = proxy.size
            let orbTints = WeimoTheme.sceneOrbTints(for: style, colorScheme: colorScheme)

            ZStack {
                LinearGradient(
                    colors: WeimoTheme.sceneGradient(for: colorScheme),
                    startPoint: .topLeading,
                    endPoint: .bottomTrailing
                )

                Circle()
                    .fill(orbTints[0])
                    .frame(width: size.width * 0.55, height: size.width * 0.55)
                    .blur(radius: 30)
                    .offset(style.leadingOrbOffset(in: size))

                Circle()
                    .fill(orbTints[1])
                    .frame(width: size.width * 0.48, height: size.width * 0.48)
                    .blur(radius: 36)
                    .offset(style.trailingOrbOffset(in: size))

                Rectangle()
                    .fill(WeimoTheme.sceneWash(for: colorScheme))
                    .blendMode(.softLight)
            }
            .ignoresSafeArea()
        }
    }
}

private extension NSColor {
    static func weimoHex(_ value: UInt32, alpha: CGFloat = 1) -> NSColor {
        let red = CGFloat((value >> 16) & 0xFF) / 255
        let green = CGFloat((value >> 8) & 0xFF) / 255
        let blue = CGFloat(value & 0xFF) / 255
        return NSColor(srgbRed: red, green: green, blue: blue, alpha: alpha)
    }
}

struct WeimoGlassGroup<Content: View>: View {
    let spacing: CGFloat
    private let content: () -> Content

    init(spacing: CGFloat = 18, @ViewBuilder content: @escaping () -> Content) {
        self.spacing = spacing
        self.content = content
    }

    var body: some View {
        if #available(macOS 26.0, *), !WeimoGlassEnvironment.reduceTransparency {
            GlassEffectContainer(spacing: spacing) {
                content()
            }
        } else {
            content()
        }
    }
}

struct WeimoGlassPanel<Content: View>: View {
    let title: String?
    let icon: String?
    let role: WeimoGlassRole
    let spacing: CGFloat
    let padding: CGFloat
    let tint: Color?
    let interactive: Bool
    private let content: () -> Content

    init(
        title: String? = nil,
        icon: String? = nil,
        role: WeimoGlassRole = .panel,
        spacing: CGFloat = 16,
        padding: CGFloat = 20,
        tint: Color? = nil,
        interactive: Bool = false,
        @ViewBuilder content: @escaping () -> Content
    ) {
        self.title = title
        self.icon = icon
        self.role = role
        self.spacing = spacing
        self.padding = padding
        self.tint = tint
        self.interactive = interactive
        self.content = content
    }

    var body: some View {
        VStack(alignment: .leading, spacing: spacing) {
            if let title {
                WeimoGlassSectionHeader(title: title, icon: icon)
            }
            content()
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(padding)
        .weimoGlassSurface(role, tint: tint, interactive: interactive)
    }
}

struct WeimoGlassSectionHeader: View {
    let title: String
    let icon: String?

    var body: some View {
        HStack(spacing: 8) {
            if let icon {
                Image(systemName: icon)
                    .font(.subheadline.weight(.semibold))
            }

            Text(title)
                .font(.headline)

            Spacer()
        }
        .foregroundStyle(WeimoTheme.secondaryText)
    }
}

struct WeimoGlassOverlay<Content: View>: View {
    private let content: () -> Content

    init(@ViewBuilder content: @escaping () -> Content) {
        self.content = content
    }

    var body: some View {
        ZStack {
            Rectangle()
                .fill(WeimoTheme.foreground.opacity(0.12))
                .ignoresSafeArea()

            content()
        }
    }
}

struct WeimoGlassDialog<Actions: View>: View {
    let title: String
    let message: String
    let systemImage: String
    let tint: Color?
    private let actions: () -> Actions

    init(
        title: String,
        message: String,
        systemImage: String,
        tint: Color? = nil,
        @ViewBuilder actions: @escaping () -> Actions
    ) {
        self.title = title
        self.message = message
        self.systemImage = systemImage
        self.tint = tint
        self.actions = actions
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            HStack(spacing: 12) {
                Image(systemName: systemImage)
                    .font(.title2.weight(.semibold))
                    .foregroundStyle(tint ?? WeimoTheme.primary)

                Text(title)
                    .font(.title3.weight(.semibold))
            }

            Text(message)
                .foregroundStyle(WeimoTheme.secondaryText)
                .fixedSize(horizontal: false, vertical: true)

            HStack(spacing: 12) {
                Spacer()
                actions()
            }
        }
        .padding(24)
        .frame(width: 420)
        .weimoGlassSurface(.overlay, tint: tint)
    }
}

struct WeimoGlassSurface: ViewModifier {
    @Environment(\.colorScheme) private var colorScheme

    let role: WeimoGlassRole
    let tint: Color?
    let interactive: Bool

    func body(content: Content) -> some View {
        let shape = RoundedRectangle(cornerRadius: role.cornerRadius, style: .continuous)

        Group {
            if #available(macOS 26.0, *), !WeimoGlassEnvironment.reduceTransparency {
                glass(content: content)
            } else {
                content
                    .background(role.fallbackFill(for: colorScheme), in: shape)
            }
        }
        .overlay {
            shape.strokeBorder(
                WeimoTheme.border.opacity(colorScheme == .dark ? role.borderOpacity * 1.3 : role.borderOpacity),
                lineWidth: 1
            )
        }
        .shadow(
            color: .black.opacity(role.shadowOpacity),
            radius: role.shadowRadius,
            x: 0,
            y: role.shadowYOffset
        )
    }

    @available(macOS 26.0, *)
    @ViewBuilder
    private func glass(content: Content) -> some View {
        let resolvedTint = tint ?? role.defaultTint(for: colorScheme)

        if let resolvedTint {
            if interactive {
                content.glassEffect(
                    .regular.tint(resolvedTint).interactive(),
                    in: .rect(cornerRadius: role.cornerRadius)
                )
            } else {
                content.glassEffect(
                    .regular.tint(resolvedTint),
                    in: .rect(cornerRadius: role.cornerRadius)
                )
            }
        } else if interactive {
            content.glassEffect(.regular.interactive(), in: .rect(cornerRadius: role.cornerRadius))
        } else {
            content.glassEffect(.regular, in: .rect(cornerRadius: role.cornerRadius))
        }
    }
}

struct WeimoInputFieldStyle: ViewModifier {
    @Environment(\.colorScheme) private var colorScheme

    private let cornerRadius: CGFloat = 16

    func body(content: Content) -> some View {
        content
            .textFieldStyle(.plain)
            .padding(.horizontal, 14)
            .padding(.vertical, 12)
            .background(
                RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                    .fill(WeimoTheme.inputFill(for: colorScheme))
            )
            .overlay {
                RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                    .strokeBorder(
                        WeimoTheme.border.opacity(colorScheme == .dark ? 0.46 : 0.3),
                        lineWidth: 1
                    )
            }
    }
}

extension View {
    func weimoGlassSurface(
        _ role: WeimoGlassRole,
        tint: Color? = nil,
        interactive: Bool = false
    ) -> some View {
        modifier(WeimoGlassSurface(role: role, tint: tint, interactive: interactive))
    }

    @ViewBuilder
    func weimoGlassButton(prominent: Bool = false) -> some View {
        if #available(macOS 26.0, *), !WeimoGlassEnvironment.reduceTransparency {
            if prominent {
                buttonStyle(.glassProminent)
            } else {
                buttonStyle(.glass)
            }
        } else {
            if prominent {
                buttonStyle(.borderedProminent)
            } else {
                buttonStyle(.bordered)
            }
        }
    }

    func weimoInputFieldStyle() -> some View {
        modifier(WeimoInputFieldStyle())
    }
}

private enum WeimoGlassEnvironment {
    static var reduceTransparency: Bool {
        NSWorkspace.shared.accessibilityDisplayShouldReduceTransparency
    }
}
