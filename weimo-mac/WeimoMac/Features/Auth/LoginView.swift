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
        VStack(spacing: 18) {
            VStack(spacing: 6) {
                Text("weimo")
                    .font(.system(size: 38, weight: .bold, design: .rounded))

                Text("记录、标记、回看。")
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
            }
            .padding(.top, 8)

            Form {
                Section("账号") {
                    TextField("用户名", text: $username)
                        .textFieldStyle(.roundedBorder)
                        .focused($focusedField, equals: .username)
                        .accessibilityLabel("用户名")
                        .accessibilityIdentifier("login.username")

                    SecureField("密码", text: $password)
                        .textFieldStyle(.roundedBorder)
                        .focused($focusedField, equals: .password)
                        .accessibilityLabel("密码")
                        .accessibilityIdentifier("login.password")
                }

                Section("服务器") {
                    Text(serverBaseURL)
                        .font(.system(.footnote, design: .monospaced))
                        .textSelection(.enabled)
                        .foregroundStyle(.secondary)
                }

                if let errorMessage {
                    Section {
                        Label(errorMessage, systemImage: "exclamationmark.triangle.fill")
                            .font(.callout)
                            .foregroundStyle(.red)
                            .accessibilityIdentifier("login.error")
                    }
                }
            }
            .formStyle(.grouped)
            .frame(maxWidth: 520)

            HStack(spacing: 10) {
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
                    .frame(minWidth: 96)
                }
                .buttonStyle(.borderedProminent)
                .keyboardShortcut(.defaultAction)
                .disabled(isSubmitting || username.isEmpty || password.isEmpty)
                .accessibilityIdentifier("login.submit")

                SettingsLink {
                    Label("设置", systemImage: "gearshape")
                }
                .buttonStyle(.bordered)
                .accessibilityIdentifier("login.settings")
            }
            .padding(.bottom, 6)
        }
        .padding(24)
        .frame(minWidth: 560, minHeight: 480)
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
