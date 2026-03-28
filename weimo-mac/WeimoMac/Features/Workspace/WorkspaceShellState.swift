import Foundation

enum SidebarDestination: String, CaseIterable, Hashable, Identifiable {
    case weimo

    var id: Self { self }

    var title: String {
        switch self {
        case .weimo:
            return "Weimo"
        }
    }

    var systemImage: String {
        switch self {
        case .weimo:
            return "square.grid.2x2.fill"
        }
    }
}

struct WorkspaceShellState: Equatable {
    var userName: String = "user"
    var title: String = "weimo"
    var selection: SidebarDestination? = .weimo

    static let preview = WorkspaceShellState()
}
