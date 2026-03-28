import SwiftUI

struct WorkspaceRootView: View {
    @State private var shellState = WorkspaceShellState.preview
    @State private var searchText = ""

    var body: some View {
        NavigationSplitView {
            WorkspaceSidebar(selection: $shellState.selection, userName: shellState.userName)
                .navigationSplitViewColumnWidth(min: 292, ideal: 328, max: 360)
        } detail: {
            WorkspaceDetailView(
                title: shellState.title,
                activeDestination: shellState.selection ?? .weimo,
                searchText: $searchText
            )
        }
        .navigationSplitViewStyle(.balanced)
    }
}

private struct WorkspaceSidebar: View {
    @Binding var selection: SidebarDestination?
    let userName: String

    var body: some View {
        ZStack {
            WeimoSceneBackground()

            VStack(spacing: 16) {
                GlassEffectContainer(spacing: 16) {
                    WorkspaceProfileCard(userName: userName)

                    List(SidebarDestination.allCases, selection: $selection) { destination in
                        Label(destination.title, systemImage: destination.systemImage)
                            .tag(destination)
                            .accessibilityIdentifier("workspace.sidebar.destination.\(destination.rawValue)")
                    }
                    .scrollContentBackground(.hidden)
                    .listStyle(.sidebar)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .weimoGlassSurface(.panel, tint: .white.opacity(0.06))
                    .accessibilityIdentifier("workspace.sidebar.list")
                }
            }
            .padding(18)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
    }
}

private struct WorkspaceProfileCard: View {
    let userName: String

    var body: some View {
        HStack(spacing: 14) {
            ZStack {
                Circle()
                    .fill(
                        LinearGradient(
                            colors: [.indigo.opacity(0.85), .cyan.opacity(0.72)],
                            startPoint: .topLeading,
                            endPoint: .bottomTrailing
                        )
                    )

                Image(systemName: "person.fill")
                    .font(.system(size: 18, weight: .semibold))
                    .foregroundStyle(.white)
            }
            .frame(width: 40, height: 40)

            VStack(alignment: .leading, spacing: 2) {
                Text(userName)
                    .font(.headline)
                    .accessibilityIdentifier("workspace.sidebar.user")

                Text("macOS 26 Shell")
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
            }

            Spacer()
        }
        .padding(.horizontal, 18)
        .padding(.vertical, 16)
        .weimoGlassSurface(.profile, tint: .indigo.opacity(0.10))
    }
}

private struct WorkspaceDetailView: View {
    let title: String
    let activeDestination: SidebarDestination
    @Binding var searchText: String

    var body: some View {
        ZStack {
            WeimoSceneBackground()

            ScrollView {
                VStack(alignment: .leading, spacing: 28) {
                    GlassEffectContainer(spacing: 24) {
                        VStack(alignment: .leading, spacing: 20) {
                            HStack {
                                Label(activeDestination.title, systemImage: activeDestination.systemImage)
                                    .font(.subheadline.weight(.semibold))
                                    .foregroundStyle(.secondary)

                                Spacer()

                                Text("Native front-end shell")
                                    .font(.subheadline)
                                    .foregroundStyle(.secondary)
                            }

                            VStack(alignment: .leading, spacing: 10) {
                                Text(title)
                                    .font(.system(size: 58, weight: .bold, design: .rounded))
                                    .tracking(-1.2)
                                    .accessibilityIdentifier("workspace.hero.title")

                                Text("A native macOS 26 workspace shell built with SwiftUI and Liquid Glass.")
                                    .font(.title3)
                                    .foregroundStyle(.secondary)
                                    .fixedSize(horizontal: false, vertical: true)
                            }

                            HStack(spacing: 12) {
                                HeroInfoChip(title: "Sidebar", value: "Native")
                                HeroInfoChip(title: "Material", value: "Liquid Glass")
                                HeroInfoChip(title: "State", value: "UI only")
                            }
                        }
                        .padding(34)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .weimoGlassSurface(.hero, tint: .indigo.opacity(0.08))
                        .accessibilityIdentifier("workspace.hero.card")
                    }

                    Spacer(minLength: 0)
                }
                .padding(.horizontal, 32)
                .padding(.vertical, 28)
                .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .toolbar {
            ToolbarItem(placement: .principal) {
                WorkspaceToolbarControls(searchText: $searchText)
            }
        }
    }
}

private struct WorkspaceToolbarControls: View {
    @Binding var searchText: String

    var body: some View {
        GlassEffectContainer(spacing: 14) {
            HStack(spacing: 14) {
                TextField("Search", text: $searchText)
                    .textFieldStyle(.plain)
                    .padding(.horizontal, 14)
                    .padding(.vertical, 10)
                    .frame(width: 280)
                    .weimoGlassSurface(.toolbarField, tint: .white.opacity(0.05), interactive: true)
                    .accessibilityIdentifier("workspace.search")

                Button {
                } label: {
                    Label("Compose", systemImage: "square.and.pencil")
                        .font(.subheadline.weight(.semibold))
                }
                .buttonStyle(.glassProminent)
                .accessibilityIdentifier("workspace.compose")
            }
        }
    }
}

private struct HeroInfoChip: View {
    let title: String
    let value: String

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(title)
                .font(.caption)
                .foregroundStyle(.secondary)

            Text(value)
                .font(.subheadline.weight(.semibold))
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 10)
        .weimoGlassSurface(.toolbarField, tint: .white.opacity(0.04))
    }
}

#Preview("Light") {
    WorkspaceRootView()
        .frame(width: 1200, height: 760)
        .preferredColorScheme(.light)
}

#Preview("Dark Narrow") {
    WorkspaceRootView()
        .frame(width: 820, height: 640)
        .preferredColorScheme(.dark)
}
