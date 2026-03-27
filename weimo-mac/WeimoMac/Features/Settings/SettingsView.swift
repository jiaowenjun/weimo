import SwiftUI

struct SettingsView: View {
    @AppStorage(AppStorageKeys.serverBaseURL)
    private var serverBaseURL = AppSettings.defaultServerBaseURL

    @AppStorage(AppStorageKeys.appearancePreference)
    private var appearanceRawValue = AppearancePreference.system.rawValue

    var body: some View {
        ZStack {
            WeimoSceneBackground(style: .settings)

            ScrollView {
                VStack(alignment: .leading, spacing: 20) {
                    header

                    WeimoGlassGroup(spacing: 18) {
                        VStack(spacing: 18) {
                            serverPanel
                            appearancePanel
                        }
                    }
                }
                .padding(24)
                .frame(width: 560)
            }
            .scrollIndicators(.hidden)
        }
        .frame(width: 560, height: 420)
        .onDisappear {
            serverBaseURL = normalized(serverBaseURL)
        }
    }

    private var header: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("设置")
                .font(.largeTitle.weight(.bold))
                .accessibilityIdentifier("settings.title")

            Text("保持工作区的服务器连接与外观风格统一。")
                .foregroundStyle(.secondary)
        }
    }

    private var serverPanel: some View {
        WeimoGlassPanel(title: "服务端", icon: "network", role: .panel) {
            VStack(alignment: .leading, spacing: 12) {
                Text("Server URL")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.secondary)

                TextField("http://127.0.0.1:8000/api", text: $serverBaseURL)
                    .weimoInputFieldStyle()
                    .accessibilityIdentifier("settings.serverURL")

                Text("支持填写 `http://127.0.0.1:8000` 或带 `/api` 的代理地址。")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
        }
    }

    private var appearancePanel: some View {
        WeimoGlassPanel(title: "外观", icon: "circle.lefthalf.filled", role: .panel) {
            VStack(alignment: .leading, spacing: 12) {
                Text("主题")
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(.secondary)

                Picker("主题", selection: $appearanceRawValue) {
                    ForEach(AppearancePreference.allCases) { preference in
                        Text(preference.title).tag(preference.rawValue)
                    }
                }
                .pickerStyle(.segmented)
                .accessibilityIdentifier("settings.appearance")

                Text("默认跟随系统，也可以固定在浅色或深色。")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
        }
    }

    private func normalized(_ input: String) -> String {
        let trimmed = input.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? AppSettings.defaultServerBaseURL : trimmed
    }
}
