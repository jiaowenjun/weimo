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
        }
    }

    private var serverPanel: some View {
        WeimoGlassPanel(role: .panel) {
            VStack(alignment: .leading, spacing: 12) {
                fieldLabel("服务器")

                TextField("http://127.0.0.1:8000/api", text: $serverBaseURL)
                    .weimoInputFieldStyle()
                    .accessibilityLabel("服务器")
                    .accessibilityIdentifier("settings.serverURL")
            }
        }
    }

    private var appearancePanel: some View {
        WeimoGlassPanel(role: .panel) {
            VStack(alignment: .leading, spacing: 12) {
                fieldLabel("主题")

                Picker("主题", selection: $appearanceRawValue) {
                    ForEach(AppearancePreference.allCases) { preference in
                        Text(preference.title).tag(preference.rawValue)
                    }
                }
                .pickerStyle(.segmented)
                .accessibilityLabel("主题")
                .accessibilityIdentifier("settings.appearance")
            }
        }
    }

    private func fieldLabel(_ text: String) -> some View {
        Text(text)
            .font(.subheadline.weight(.semibold))
            .foregroundStyle(WeimoTheme.secondaryText)
    }

    private func normalized(_ input: String) -> String {
        let trimmed = input.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? AppSettings.defaultServerBaseURL : trimmed
    }
}
