import AppKit
import SwiftUI

struct LoginView: View {
    private enum Field: Hashable {
        case account
        case password
    }

    let sessionStore: SessionStore

    @State private var account = ""
    @State private var password = ""
    @State private var isShowingLoginErrorAlert = false
    @FocusState private var focusedField: Field?

    var body: some View {
        ZStack {
            WindowBackgroundView()
                .ignoresSafeArea()

            VStack(alignment: .leading, spacing: 22) {
                Text("登录到 weimo")
                    .font(.title2)
                    .bold()
                    .accessibilityIdentifier("loginTitle")

                VStack(alignment: .leading, spacing: 18) {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("用户名")
                            .font(.callout)
                            .foregroundStyle(.secondary)

                        TextField("输入用户名", text: $account)
                            .textFieldStyle(.plain)
                            .focused($focusedField, equals: .account)
                            .submitLabel(.next)
                            .onSubmit {
                                focusedField = .password
                            }
                            .disabled(sessionStore.isLoggingIn)
                            .accessibilityLabel("用户名")
                            .accessibilityIdentifier("loginUsernameField")
                            .padding(.horizontal, 12)
                            .padding(.vertical, 10)
                            .background(Color(nsColor: .textBackgroundColor), in: RoundedRectangle(cornerRadius: 12))
                            .overlay {
                                RoundedRectangle(cornerRadius: 12)
                                    .strokeBorder(borderColor(for: .account), lineWidth: borderLineWidth(for: .account))
                            }
                    }

                    VStack(alignment: .leading, spacing: 8) {
                        Text("密码")
                            .font(.callout)
                            .foregroundStyle(.secondary)

                        SecureField("输入密码", text: $password)
                            .textFieldStyle(.plain)
                            .focused($focusedField, equals: .password)
                            .submitLabel(.go)
                            .onSubmit(handleLogin)
                            .disabled(sessionStore.isLoggingIn)
                            .accessibilityLabel("密码")
                            .accessibilityIdentifier("loginPasswordField")
                            .padding(.horizontal, 12)
                            .padding(.vertical, 10)
                            .background(Color(nsColor: .textBackgroundColor), in: RoundedRectangle(cornerRadius: 12))
                            .overlay {
                                RoundedRectangle(cornerRadius: 12)
                                    .strokeBorder(borderColor(for: .password), lineWidth: borderLineWidth(for: .password))
                            }
                    }
                }

                HStack(spacing: 10) {
                    Button("取消", role: .cancel, action: handleCancel)
                        .keyboardShortcut(.cancelAction)
                        .disabled(sessionStore.isLoggingIn)

                    Spacer(minLength: 16)

                    Button("登录", action: handleLogin)
                        .keyboardShortcut(.defaultAction)
                        .disabled(sessionStore.isLoggingIn)
                        .accessibilityIdentifier("loginSubmitButton")

                    if sessionStore.isLoggingIn {
                        ProgressView()
                            .controlSize(.small)
                            .accessibilityIdentifier("loginProgressIndicator")
                    }
                }
            }
            .padding(28)
            .frame(width: 372)
            .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 24))
            .overlay {
                RoundedRectangle(cornerRadius: 24)
                    .strokeBorder(.quaternary, lineWidth: 1)
            }
            .shadow(color: .black.opacity(0.08), radius: 18, y: 10)
            .padding(40)
            .accessibilityIdentifier("loginPanel")
            .defaultFocus($focusedField, .account)
        }
        .frame(minWidth: 820, minHeight: 560)
        .onChange(of: sessionStore.loginError) { _, newValue in
            isShowingLoginErrorAlert = newValue != nil
        }
        .alert("无法登录", isPresented: $isShowingLoginErrorAlert, presenting: sessionStore.loginError) { _ in
            Button("好", role: .cancel, action: dismissLoginError)
        } message: { loginError in
            Text(loginError)
        }
    }

    private func handleLogin() {
        Task {
            await sessionStore.login(username: account, password: password)
        }
    }

    private func dismissLoginError() {
        isShowingLoginErrorAlert = false
        sessionStore.clearLoginError()
    }

    private func borderColor(for field: Field) -> Color {
        if focusedField == field {
            return .accentColor.opacity(0.55)
        }

        return Color(nsColor: .separatorColor).opacity(0.45)
    }

    private func borderLineWidth(for field: Field) -> CGFloat {
        focusedField == field ? 1.5 : 1
    }

    private func handleCancel() {
        NSApplication.shared.terminate(nil)
    }
}

#Preview {
    LoginView(sessionStore: SessionStore())
}
