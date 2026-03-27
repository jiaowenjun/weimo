import SwiftUI

struct SettingsView: View {
    @AppStorage(AppStorageKeys.serverBaseURL)
    private var serverBaseURL = AppSettings.defaultServerBaseURL

    @AppStorage(AppStorageKeys.appearancePreference)
    private var appearanceRawValue = AppearancePreference.system.rawValue

    var body: some View {
        Form {
            Section("连接") {
                LabeledContent("服务器") {
                    TextField("http://127.0.0.1:8000/api", text: $serverBaseURL)
                        .textFieldStyle(.roundedBorder)
                        .frame(minWidth: 320)
                        .accessibilityLabel("服务器")
                        .accessibilityIdentifier("settings.serverURL")
                }
            }

            Section("外观") {
                Picker("主题", selection: $appearanceRawValue) {
                    ForEach(AppearancePreference.allCases) { preference in
                        Text(preference.title).tag(preference.rawValue)
                    }
                }
                .pickerStyle(.segmented)
                .frame(maxWidth: 280)
                .accessibilityLabel("主题")
                .accessibilityIdentifier("settings.appearance")
            }
        }
        .padding(18)
        .frame(width: 560, height: 360)
        .onDisappear {
            serverBaseURL = normalized(serverBaseURL)
        }
    }

    private func normalized(_ input: String) -> String {
        let trimmed = input.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? AppSettings.defaultServerBaseURL : trimmed
    }
}
