import SwiftUI

enum AppStorageKeys {
    static let serverBaseURL = "weimo.mac.serverBaseURL"
    static let appearancePreference = "weimo.mac.appearancePreference"
}

enum AppearancePreference: String, CaseIterable, Codable, Identifiable {
    case system
    case light
    case dark

    var id: String { rawValue }

    var title: String {
        switch self {
        case .system:
            return "跟随系统"
        case .light:
            return "浅色"
        case .dark:
            return "深色"
        }
    }

    var colorScheme: ColorScheme? {
        switch self {
        case .system:
            return nil
        case .light:
            return .light
        case .dark:
            return .dark
        }
    }
}

struct AppSettings: Codable, Equatable {
    static let defaultServerBaseURL = "http://127.0.0.1:8000/api"

    var serverBaseURL: String
    var appearancePreference: AppearancePreference

    init(
        serverBaseURL: String = AppSettings.defaultServerBaseURL,
        appearancePreference: AppearancePreference = .system
    ) {
        self.serverBaseURL = serverBaseURL
        self.appearancePreference = appearancePreference
    }

    static func load(from defaults: UserDefaults = .standard) -> AppSettings {
        let url = defaults.string(forKey: AppStorageKeys.serverBaseURL)?
            .trimmingCharacters(in: .whitespacesAndNewlines)
        let appearance = defaults.string(forKey: AppStorageKeys.appearancePreference)
            .flatMap(AppearancePreference.init(rawValue:))

        return AppSettings(
            serverBaseURL: url?.isEmpty == false ? url! : defaultServerBaseURL,
            appearancePreference: appearance ?? .system
        )
    }

    func persist(to defaults: UserDefaults = .standard) {
        defaults.set(serverBaseURL, forKey: AppStorageKeys.serverBaseURL)
        defaults.set(appearancePreference.rawValue, forKey: AppStorageKeys.appearancePreference)
    }
}
