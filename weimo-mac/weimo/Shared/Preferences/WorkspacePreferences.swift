import Foundation
import Observation

@MainActor
@Observable
final class WorkspacePreferences {
    private enum Keys {
        static let theme = "weimo.preferences.theme"
        static let composeWithSelectedTag = "weimo.preferences.composeWithSelectedTag"
        static let showsStatsPanel = "weimo.preferences.showsStatsPanel"
        static let showsDebugDetails = "weimo.preferences.showsDebugDetails"
    }

    var theme: ThemePreference {
        didSet {
            userDefaults?.set(theme.rawValue, forKey: Keys.theme)
        }
    }

    var composeWithSelectedTag: Bool {
        didSet {
            userDefaults?.set(composeWithSelectedTag, forKey: Keys.composeWithSelectedTag)
        }
    }

    var showsStatsPanel: Bool {
        didSet {
            userDefaults?.set(showsStatsPanel, forKey: Keys.showsStatsPanel)
        }
    }

    var showsDebugDetails: Bool {
        didSet {
            userDefaults?.set(showsDebugDetails, forKey: Keys.showsDebugDetails)
        }
    }

    @ObservationIgnored private let userDefaults: UserDefaults?

    init(userDefaults: UserDefaults? = .standard) {
        self.userDefaults = userDefaults
        theme = ThemePreference(
            rawValue: userDefaults?.string(forKey: Keys.theme) ?? ThemePreference.system.rawValue
        ) ?? .system
        composeWithSelectedTag = userDefaults?.object(
            forKey: Keys.composeWithSelectedTag
        ) as? Bool ?? true
        showsStatsPanel = userDefaults?.object(
            forKey: Keys.showsStatsPanel
        ) as? Bool ?? true
        showsDebugDetails = userDefaults?.bool(forKey: Keys.showsDebugDetails) ?? false
    }

    init(
        theme: ThemePreference,
        composeWithSelectedTag: Bool,
        showsStatsPanel: Bool,
        showsDebugDetails: Bool,
        userDefaults: UserDefaults?
    ) {
        self.userDefaults = userDefaults
        self.theme = theme
        self.composeWithSelectedTag = composeWithSelectedTag
        self.showsStatsPanel = showsStatsPanel
        self.showsDebugDetails = showsDebugDetails
    }
}
