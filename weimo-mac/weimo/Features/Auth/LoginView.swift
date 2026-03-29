import AppKit
import SwiftUI

struct LoginView: View {
    private enum Field: Hashable {
        case account
        case password
    }

    @State private var store: LoginStore
    @State private var isShowingErrorAlert = false
    @FocusState private var focusedField: Field?

    init(authService: any AuthService, sessionStore: AppSessionStore) {
        _store = State(initialValue: LoginStore(authService: authService, sessionStore: sessionStore))
    }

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

                        TextField("输入用户名", text: $store.username)
                            .textFieldStyle(.plain)
                            .focused($focusedField, equals: .account)
                            .submitLabel(.next)
                            .onSubmit {
                                focusedField = .password
                            }
                            .disabled(store.isSubmitting)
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

                        SecureField("输入密码", text: $store.password)
                            .textFieldStyle(.plain)
                            .focused($focusedField, equals: .password)
                            .submitLabel(.go)
                            .onSubmit(handleLogin)
                            .disabled(store.isSubmitting)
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
                        .disabled(store.isSubmitting)

                    Spacer(minLength: 16)

                    Button("登录", action: handleLogin)
                        .keyboardShortcut(.defaultAction)
                        .disabled(store.isSubmitting)
                        .accessibilityIdentifier("loginSubmitButton")

                    if store.isSubmitting {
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
        .onChange(of: store.error) { _, newValue in
            isShowingErrorAlert = newValue != nil
        }
        .alert("无法登录", isPresented: $isShowingErrorAlert, presenting: store.error) { _ in
            Button("好", role: .cancel, action: dismissError)
        } message: { error in
            Text(error.userMessage)
        }
    }

    private func handleLogin() {
        Task {
            await store.login()
        }
    }

    private func dismissError() {
        isShowingErrorAlert = false
        store.clearError()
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
    let composition = AppComposition.mock()
    LoginView(
        authService: composition.authService,
        sessionStore: AppSessionStore(
            tokenStore: composition.tokenStore,
            userService: composition.userService
        )
    )
}
