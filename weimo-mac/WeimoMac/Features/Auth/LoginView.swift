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
            LinearGradient(
                colors: [
                    Color(red: 0.97, green: 0.98, blue: 0.96),
                    Color(red: 0.91, green: 0.95, blue: 0.92),
                ],
                startPoint: .topLeading,
                endPoint: .bottomTrailing
            )
            .ignoresSafeArea()

            VStack(spacing: 28) {
                VStack(spacing: 10) {
                    Text("weimo")
                        .font(.system(size: 38, weight: .bold, design: .rounded))
                    Text("Mac 原生工作台")
                        .font(.headline)
                        .foregroundStyle(.secondary)
                }

                VStack(alignment: .leading, spacing: 16) {
                    TextField("用户名", text: $username)
                        .textFieldStyle(.roundedBorder)
                        .focused($focusedField, equals: .username)
                        .accessibilityIdentifier("login.username")

                    SecureField("密码", text: $password)
                        .textFieldStyle(.roundedBorder)
                        .focused($focusedField, equals: .password)
                        .accessibilityIdentifier("login.password")

                    if let errorMessage {
                        Text(errorMessage)
                            .font(.callout)
                            .foregroundStyle(.red)
                            .accessibilityIdentifier("login.error")
                    }

                    HStack {
                        Button("登录") {
                            Task { await submit() }
                        }
                        .buttonStyle(.borderedProminent)
                        .keyboardShortcut(.defaultAction)
                        .disabled(isSubmitting || username.isEmpty || password.isEmpty)
                        .accessibilityIdentifier("login.submit")

                        SettingsLink {
                            Label("服务器设置", systemImage: "gearshape")
                        }
                        .buttonStyle(.bordered)
                    }
                }

                VStack(spacing: 6) {
                    Text("当前服务器")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Text(serverBaseURL)
                        .font(.system(.caption, design: .monospaced))
                        .foregroundStyle(.primary)
                        .textSelection(.enabled)
                }
            }
            .padding(36)
            .frame(width: 420)
            .background(
                RoundedRectangle(cornerRadius: 28, style: .continuous)
                    .fill(.ultraThickMaterial)
                    .shadow(color: .black.opacity(0.08), radius: 30, x: 0, y: 18)
            )
            .padding(32)
        }
        .onAppear {
            focusedField = .username
        }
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
