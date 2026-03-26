import SwiftUI

struct SettingsView: View {
    @AppStorage(AppStorageKeys.serverBaseURL)
    private var serverBaseURL = AppSettings.defaultServerBaseURL

    @AppStorage(AppStorageKeys.appearancePreference)
    private var appearanceRawValue = AppearancePreference.system.rawValue

    var body: some View {
        Form {
            Section("服务端") {
                TextField("Server URL", text: $serverBaseURL)
                    .textFieldStyle(.roundedBorder)

                Text("支持填写 `http://127.0.0.1:8000` 或带 `/api` 的代理地址。")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }

            Section("外观") {
                Picker("主题", selection: $appearanceRawValue) {
                    ForEach(AppearancePreference.allCases) { preference in
                        Text(preference.title).tag(preference.rawValue)
                    }
                }
                .pickerStyle(.segmented)
            }
        }
        .padding(20)
        .frame(width: 520)
        .onDisappear {
            serverBaseURL = normalized(serverBaseURL)
        }
    }

    private func normalized(_ input: String) -> String {
        let trimmed = input.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? AppSettings.defaultServerBaseURL : trimmed
    }
}
