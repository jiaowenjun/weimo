import SwiftUI

enum WeimoGlassRole {
    case profile
    case panel
    case toolbarField
    case hero

    var cornerRadius: CGFloat {
        switch self {
        case .profile:
            return 22
        case .panel:
            return 26
        case .toolbarField:
            return 18
        case .hero:
            return 34
        }
    }

    var shadowRadius: CGFloat {
        switch self {
        case .hero:
            return 26
        case .panel:
            return 20
        case .profile, .toolbarField:
            return 16
        }
    }

    func borderOpacity(for colorScheme: ColorScheme) -> Double {
        switch self {
        case .hero:
            return colorScheme == .dark ? 0.22 : 0.34
        case .panel:
            return colorScheme == .dark ? 0.18 : 0.28
        case .profile, .toolbarField:
            return colorScheme == .dark ? 0.16 : 0.24
        }
    }

    func fallbackFill(for colorScheme: ColorScheme) -> Color {
        switch self {
        case .hero:
            return colorScheme == .dark ? .white.opacity(0.09) : .white.opacity(0.62)
        case .panel:
            return colorScheme == .dark ? .white.opacity(0.05) : .white.opacity(0.46)
        case .profile:
            return colorScheme == .dark ? .white.opacity(0.06) : .white.opacity(0.54)
        case .toolbarField:
            return colorScheme == .dark ? .white.opacity(0.07) : .white.opacity(0.52)
        }
    }
}

private struct WeimoGlassSurface: ViewModifier {
    @Environment(\.colorScheme) private var colorScheme

    let role: WeimoGlassRole
    let tint: Color?
    let interactive: Bool

    func body(content: Content) -> some View {
        content
            .background {
                RoundedRectangle(cornerRadius: role.cornerRadius, style: .continuous)
                    .fill(role.fallbackFill(for: colorScheme))
                    .overlay {
                        RoundedRectangle(cornerRadius: role.cornerRadius, style: .continuous)
                            .strokeBorder(.white.opacity(role.borderOpacity(for: colorScheme)), lineWidth: 1)
                    }
            }
            .glassEffect(glassStyle, in: .rect(cornerRadius: role.cornerRadius))
            .shadow(color: .black.opacity(colorScheme == .dark ? 0.22 : 0.10), radius: role.shadowRadius, y: 10)
    }

    private var glassStyle: Glass {
        var style = Glass.regular

        if let tint {
            style = style.tint(tint)
        }

        if interactive {
            style = style.interactive()
        }

        return style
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
}

struct WeimoSceneBackground: View {
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        ZStack {
            LinearGradient(
                colors: gradientColors,
                startPoint: .topLeading,
                endPoint: .bottomTrailing
            )

            Circle()
                .fill(.indigo.opacity(colorScheme == .dark ? 0.30 : 0.24))
                .frame(width: 420, height: 420)
                .blur(radius: 18)
                .offset(x: -260, y: -180)

            Circle()
                .fill(.cyan.opacity(colorScheme == .dark ? 0.18 : 0.16))
                .frame(width: 360, height: 360)
                .blur(radius: 16)
                .offset(x: 260, y: -140)

            Circle()
                .fill(.mint.opacity(colorScheme == .dark ? 0.12 : 0.10))
                .frame(width: 480, height: 480)
                .blur(radius: 28)
                .offset(x: 120, y: 220)
        }
        .ignoresSafeArea()
    }

    private var gradientColors: [Color] {
        if colorScheme == .dark {
            return [
                Color(red: 0.08, green: 0.10, blue: 0.14),
                Color(red: 0.10, green: 0.12, blue: 0.18),
                Color(red: 0.05, green: 0.06, blue: 0.10),
            ]
        }

        return [
            Color(red: 0.94, green: 0.96, blue: 0.99),
            Color(red: 0.91, green: 0.95, blue: 0.98),
            Color(red: 0.96, green: 0.97, blue: 0.99),
        ]
    }
}
