import SwiftUI

enum WeimoGlassRole {
    case profile
    case panel
    case hero

    var cornerRadius: CGFloat {
        switch self {
        case .profile:
            return 22
        case .panel:
            return 26
        case .hero:
            return 34
        }
    }

    func surfaceFill(for colorScheme: ColorScheme) -> Color {
        switch self {
        case .hero:
            return Color(nsColor: colorScheme == .dark ? .windowBackgroundColor : .textBackgroundColor)
        case .panel:
            return Color(nsColor: .controlBackgroundColor)
        case .profile:
            return Color(nsColor: .controlBackgroundColor)
        }
    }

    func borderColor(for colorScheme: ColorScheme) -> Color {
        switch self {
        case .hero:
            return colorScheme == .dark ? .white.opacity(0.10) : .black.opacity(0.08)
        case .panel, .profile:
            return colorScheme == .dark ? .white.opacity(0.08) : .black.opacity(0.06)
        }
    }
}

private struct WeimoSurface: ViewModifier {
    @Environment(\.colorScheme) private var colorScheme

    let role: WeimoGlassRole

    func body(content: Content) -> some View {
        content
            .background {
                surfaceShape
                    .fill(role.surfaceFill(for: colorScheme))
                    .overlay {
                        surfaceShape
                            .strokeBorder(role.borderColor(for: colorScheme), lineWidth: 1)
                    }
            }
            .clipShape(surfaceShape)
    }

    private var surfaceShape: RoundedRectangle {
        RoundedRectangle(cornerRadius: role.cornerRadius, style: .continuous)
    }
}

extension View {
    func weimoSurface(_ role: WeimoGlassRole) -> some View {
        modifier(WeimoSurface(role: role))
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
