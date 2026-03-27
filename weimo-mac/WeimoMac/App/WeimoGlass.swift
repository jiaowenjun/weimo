import AppKit
import SwiftUI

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

    var defaultTint: Color? {
        switch self {
        case .hero:
            return Color.white.opacity(0.06)
        case .panel, .toolbar, .card, .chip, .editorPane, .overlay:
            return nil
        }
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
        switch self {
        case .hero:
            return Color(nsColor: .windowBackgroundColor).opacity(colorScheme == .dark ? 0.78 : 0.88)
        case .panel, .overlay:
            return Color(nsColor: .windowBackgroundColor).opacity(colorScheme == .dark ? 0.72 : 0.82)
        case .toolbar:
            return Color(nsColor: .windowBackgroundColor).opacity(colorScheme == .dark ? 0.68 : 0.78)
        case .card:
            return Color(nsColor: .controlBackgroundColor).opacity(colorScheme == .dark ? 0.62 : 0.76)
        case .chip:
            return Color(nsColor: .controlBackgroundColor).opacity(colorScheme == .dark ? 0.5 : 0.64)
        case .editorPane:
            return Color(nsColor: .windowBackgroundColor).opacity(colorScheme == .dark ? 0.7 : 0.8)
        }
    }
}

struct WeimoSceneBackground: View {
    enum Style {
        case auth
        case workspace
        case editor
        case settings

        var gradient: [Color] {
            switch self {
            case .auth:
                return [
                    Color(red: 0.98, green: 0.99, blue: 0.97),
                    Color(red: 0.92, green: 0.96, blue: 0.93),
                    Color(red: 0.87, green: 0.92, blue: 0.96),
                ]
            case .workspace:
                return [
                    Color(red: 0.97, green: 0.98, blue: 0.99),
                    Color(red: 0.93, green: 0.95, blue: 0.98),
                    Color(red: 0.91, green: 0.95, blue: 0.94),
                ]
            case .editor:
                return [
                    Color(red: 0.98, green: 0.98, blue: 0.99),
                    Color(red: 0.94, green: 0.95, blue: 0.98),
                    Color(red: 0.93, green: 0.96, blue: 0.95),
                ]
            case .settings:
                return [
                    Color(red: 0.98, green: 0.98, blue: 0.97),
                    Color(red: 0.95, green: 0.96, blue: 0.98),
                    Color(red: 0.94, green: 0.97, blue: 0.95),
                ]
            }
        }

        var orbTints: [Color] {
            switch self {
            case .auth:
                return [
                    Color(red: 0.54, green: 0.74, blue: 0.61).opacity(0.18),
                    Color(red: 0.62, green: 0.74, blue: 0.95).opacity(0.16),
                ]
            case .workspace:
                return [
                    Color(red: 0.55, green: 0.73, blue: 0.95).opacity(0.14),
                    Color(red: 0.45, green: 0.78, blue: 0.63).opacity(0.14),
                ]
            case .editor:
                return [
                    Color(red: 0.7, green: 0.74, blue: 0.96).opacity(0.14),
                    Color(red: 0.62, green: 0.82, blue: 0.76).opacity(0.12),
                ]
            case .settings:
                return [
                    Color(red: 0.63, green: 0.76, blue: 0.95).opacity(0.12),
                    Color(red: 0.62, green: 0.8, blue: 0.69).opacity(0.11),
                ]
            }
        }
    }

    let style: Style

    var body: some View {
        GeometryReader { proxy in
            let size = proxy.size

            ZStack {
                LinearGradient(
                    colors: style.gradient,
                    startPoint: .topLeading,
                    endPoint: .bottomTrailing
                )

                Circle()
                    .fill(style.orbTints[0])
                    .frame(width: size.width * 0.55, height: size.width * 0.55)
                    .blur(radius: 30)
                    .offset(x: -size.width * 0.22, y: -size.height * 0.18)

                Circle()
                    .fill(style.orbTints[1])
                    .frame(width: size.width * 0.48, height: size.width * 0.48)
                    .blur(radius: 36)
                    .offset(x: size.width * 0.28, y: size.height * 0.18)

                Rectangle()
                    .fill(.white.opacity(0.16))
                    .blendMode(.softLight)
            }
            .ignoresSafeArea()
        }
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
        .foregroundStyle(.secondary)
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
                .fill(.black.opacity(0.12))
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
                    .foregroundStyle(tint ?? .accentColor)

                Text(title)
                    .font(.title3.weight(.semibold))
            }

            Text(message)
                .foregroundStyle(.secondary)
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
            shape.strokeBorder(Color.white.opacity(role.borderOpacity), lineWidth: 1)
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
        let resolvedTint = tint ?? role.defaultTint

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
                    .fill(
                        Color(nsColor: .textBackgroundColor)
                            .opacity(colorScheme == .dark ? 0.72 : 0.78)
                    )
            )
            .overlay {
                RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                    .strokeBorder(Color.white.opacity(0.12), lineWidth: 1)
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
