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
        VStack(spacing: 12) {
            Text("weimo")
                .font(.system(size: 44, weight: .bold, design: .rounded))

            Text("Mac 原生工作台")
                .font(.title3.weight(.semibold))

            Text("用更轻盈的 Liquid Glass 界面整理、回看和创作你的 Markdown 笔记。")
                .font(.body)
                .foregroundStyle(.secondary)
                .multilineTextAlignment(.center)
                .frame(maxWidth: 440)
        }
    }

    private var formPanel: some View {
        WeimoGlassPanel(role: .hero, spacing: 20, padding: 24) {
            VStack(alignment: .leading, spacing: 18) {
                VStack(alignment: .leading, spacing: 6) {
                    Text("欢迎回来")
                        .font(.title2.weight(.semibold))

                    Text("登录后即可继续浏览你的标签树、热力图和编辑器工作流。")
                        .foregroundStyle(.secondary)
                }

                VStack(alignment: .leading, spacing: 14) {
                    fieldLabel("用户名")
                    TextField("请输入用户名", text: $username)
                        .weimoInputFieldStyle()
                        .focused($focusedField, equals: .username)
                        .accessibilityIdentifier("login.username")

                    fieldLabel("密码")
                    SecureField("请输入密码", text: $password)
                        .weimoInputFieldStyle()
                        .focused($focusedField, equals: .password)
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
                            Label("服务器设置", systemImage: "gearshape")
                        }
                        .weimoGlassButton()
                        .accessibilityIdentifier("login.settings")
                    }
                }
            }
        }
    }

    private var serverPanel: some View {
        WeimoGlassPanel(role: .panel, spacing: 10, padding: 18) {
            HStack(alignment: .top, spacing: 12) {
                Image(systemName: "network")
                    .font(.title3.weight(.semibold))
                    .foregroundStyle(.secondary)

                VStack(alignment: .leading, spacing: 6) {
                    Text("当前服务器")
                        .font(.subheadline.weight(.semibold))

                    Text(serverBaseURL)
                        .font(.system(.caption, design: .monospaced))
                        .textSelection(.enabled)
                        .foregroundStyle(.primary)

                    Text("支持填写 `http://127.0.0.1:8000` 或带 `/api` 的代理地址。")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
            }
        }
    }

    private func fieldLabel(_ text: String) -> some View {
        Text(text)
            .font(.subheadline.weight(.semibold))
            .foregroundStyle(.secondary)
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
