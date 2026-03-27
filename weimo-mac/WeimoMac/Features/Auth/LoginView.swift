import SwiftUI

struct LoginView: View {
    let service: any WeimoServicing

    @State private var username = ""
    @State private var password = ""
    @State private var isSubmitting = false
    @State private var errorMessage: String?

    @AppStorage(AppStorageKeys.serverBaseURL)
    private var serverBaseURL = AppSettings.defaultServerBaseURL

    @FocusState private var focusedField: Field?

    private enum Field {
        case username
        case password
    }

    var body: some View {
        ZStack {
            WeimoSceneBackground(style: .auth)

            VStack(spacing: 28) {
                heroHeader

                WeimoGlassGroup(spacing: 20) {
                    VStack(spacing: 18) {
                        formPanel
                        serverPanel
                    }
                    .frame(width: 500)
                }
            }
            .padding(40)
        }
        .onAppear {
            focusedField = .username
        }
    }

    private var heroHeader: some View {
        VStack(spacing: 8) {
            Text("weimo")
                .font(.system(size: 44, weight: .bold, design: .rounded))

            Text("记录、标记、回看。")
                .font(.body)
                .foregroundStyle(WeimoTheme.secondaryText)
                .multilineTextAlignment(.center)
        }
    }

    private var formPanel: some View {
        WeimoGlassPanel(role: .hero, spacing: 20, padding: 24) {
            VStack(alignment: .leading, spacing: 18) {
                VStack(alignment: .leading, spacing: 6) {
                    Text("登录")
                        .font(.title2.weight(.semibold))

                    Text("使用已有账号继续进入笔记工作台。")
                        .foregroundStyle(WeimoTheme.secondaryText)
                }

                VStack(alignment: .leading, spacing: 14) {
                    fieldLabel("用户名")
                    TextField("", text: $username)
                        .weimoInputFieldStyle()
                        .focused($focusedField, equals: .username)
                        .accessibilityLabel("用户名")
                        .accessibilityIdentifier("login.username")

                    fieldLabel("密码")
                    SecureField("", text: $password)
                        .weimoInputFieldStyle()
                        .focused($focusedField, equals: .password)
                        .accessibilityLabel("密码")
                        .accessibilityIdentifier("login.password")
                }

                if let errorMessage {
                    Label(errorMessage, systemImage: "exclamationmark.triangle.fill")
                        .font(.callout)
                        .foregroundStyle(.red)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 10)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .weimoGlassSurface(.chip, tint: Color.red.opacity(0.12))
                        .accessibilityIdentifier("login.error")
                }

                WeimoGlassGroup(spacing: 12) {
                    HStack(spacing: 12) {
                        Button {
                            Task { await submit() }
                        } label: {
                            HStack(spacing: 8) {
                                if isSubmitting {
                                    ProgressView()
                                        .controlSize(.small)
                                }
                                Text("登录")
                            }
                            .frame(minWidth: 108)
                        }
                        .weimoGlassButton(prominent: true)
                        .keyboardShortcut(.defaultAction)
                        .disabled(isSubmitting || username.isEmpty || password.isEmpty)
                        .accessibilityIdentifier("login.submit")

                        SettingsLink {
                            Label("设置", systemImage: "gearshape")
                        }
                        .weimoGlassButton()
                        .accessibilityIdentifier("login.settings")
                    }
                }
            }
        }
    }

    private var serverPanel: some View {
        WeimoGlassPanel(role: .panel, spacing: 8, padding: 18) {
            VStack(alignment: .leading, spacing: 8) {
                fieldLabel("服务器")

                Text(serverBaseURL)
                    .font(.system(.caption, design: .monospaced))
                    .textSelection(.enabled)
                    .foregroundStyle(WeimoTheme.foreground)
            }
        }
    }

    private func fieldLabel(_ text: String) -> some View {
        Text(text)
            .font(.subheadline.weight(.semibold))
            .foregroundStyle(WeimoTheme.secondaryText)
    }

    private func submit() async {
        isSubmitting = true
        defer { isSubmitting = false }

        do {
            errorMessage = nil
            try await service.login(username: username, password: password)
        } catch {
            errorMessage = (error as? LocalizedError)?.errorDescription ?? error.localizedDescription
        }
    }
}
