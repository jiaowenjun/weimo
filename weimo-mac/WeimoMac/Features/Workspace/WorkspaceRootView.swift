import SwiftUI

struct WorkspaceRootView: View {
    @State private var shellState = WorkspaceShellState.preview
    @State private var searchText = ""

    var body: some View {
        NavigationSplitView {
            WorkspaceSidebar(selection: $shellState.selection, userName: shellState.userName)
                .navigationSplitViewColumnWidth(min: 248, ideal: 264, max: 280)
        } detail: {
            WorkspaceDetailView(
                title: shellState.title,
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

            VStack(spacing: 12) {
                WorkspaceProfileCard(userName: userName)

                List(SidebarDestination.allCases, selection: $selection) { destination in
                    Label(destination.title, systemImage: destination.systemImage)
                        .tag(destination)
                        .listRowInsets(.init(top: 6, leading: 12, bottom: 6, trailing: 12))
                        .listRowBackground(Color.clear)
                        .listRowSeparator(.hidden)
                        .accessibilityIdentifier("workspace.sidebar.destination.\(destination.rawValue)")
                }
                .scrollContentBackground(.hidden)
                .background(Color.clear)
                .listStyle(.sidebar)
                .environment(\.defaultMinListRowHeight, 34)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .weimoSurface(.panel)
                .accessibilityIdentifier("workspace.sidebar.list")
            }
            .padding(16)
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
    }
}

private struct WorkspaceProfileCard: View {
    let userName: String

    var body: some View {
        HStack {
            Text(userName)
                .font(.headline.weight(.semibold))
                .accessibilityIdentifier("workspace.sidebar.user")
            Spacer()
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 12)
        .weimoSurface(.profile)
    }
}

private struct WorkspaceDetailView: View {
    let title: String
    @Binding var searchText: String

    var body: some View {
        ZStack {
            WeimoSceneBackground()

            ScrollView {
                VStack(spacing: 0) {
                    Text(title)
                        .font(.system(size: 56, weight: .bold, design: .rounded))
                        .tracking(-0.9)
                        .accessibilityIdentifier("workspace.hero.title")
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.horizontal, 30)
                        .padding(.vertical, 26)
                        .frame(maxWidth: 900, alignment: .leading)
                        .weimoSurface(.hero)
                        .accessibilityIdentifier("workspace.hero.card")

                    Spacer(minLength: 0)
                }
                .frame(maxWidth: .infinity, alignment: .center)
                .padding(.horizontal, 28)
                .padding(.top, 18)
                .padding(.bottom, 24)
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
        HStack(spacing: 10) {
            TextField("Search", text: $searchText)
                .textFieldStyle(.roundedBorder)
                .frame(width: 240)
                .accessibilityIdentifier("workspace.search")

            Button {
            } label: {
                Label("Compose", systemImage: "square.and.pencil")
                    .font(.subheadline.weight(.semibold))
            }
            .buttonStyle(.bordered)
            .accessibilityIdentifier("workspace.compose")
        }
        .controlSize(.large)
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
