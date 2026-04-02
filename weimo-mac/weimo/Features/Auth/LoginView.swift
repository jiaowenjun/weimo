import AppKit
import SwiftUI

struct LoginView: View {
    private enum AuthMode {
        case login
        case register

        var title: String {
            switch self {
            case .login: "登录到 weimo"
            case .register: "注册 weimo 账号"
            }
        }

        var alertTitle: String {
            switch self {
            case .login: "无法登录"
            case .register: "无法注册"
            }
        }
    }

    @State private var mode: AuthMode = .login
    @State private var loginStore: LoginStore
    @State private var registerStore: RegisterStore

    init(authService: any AuthService, sessionStore: AppSessionStore) {
        _loginStore = State(initialValue: LoginStore(authService: authService, sessionStore: sessionStore))
        _registerStore = State(initialValue: RegisterStore(authService: authService, sessionStore: sessionStore))
    }

    var body: some View {
        ZStack {
            WindowBackgroundView()
                .ignoresSafeArea()

            AuthCard(title: mode.title, titleIdentifier: titleIdentifier) {
                switch mode {
                case .login:
                    LoginFormContent(
                        store: loginStore,
                        onCancel: handleCancel,
                        onShowRegister: showRegister
                    )
                case .register:
                    RegisterFormContent(
                        store: registerStore,
                        onCancel: handleCancel,
                        onShowLogin: showLogin
                    )
                }
            }
            .accessibilityIdentifier("loginPanel")
        }
        .frame(minWidth: 820, minHeight: 560)
        .alert(mode.alertTitle, isPresented: activeErrorPresented) {
            Button("好", role: .cancel, action: clearActiveError)
        } message: {
            Text(activeError?.userMessage ?? "")
        }
    }

    private var activeError: AppError? {
        switch mode {
        case .login: loginStore.error
        case .register: registerStore.error
        }
    }

    private var activeErrorPresented: Binding<Bool> {
        Binding(
            get: { activeError != nil },
            set: { newValue in
                if !newValue {
                    clearActiveError()
                }
            }
        )
    }

    private var titleIdentifier: String {
        switch mode {
        case .login: "loginTitle"
        case .register: "registerTitle"
        }
    }

    private func showRegister() {
        loginStore.clearError()
        registerStore.clearError()
        mode = .register
    }

    private func showLogin() {
        loginStore.clearError()
        registerStore.clearError()
        mode = .login
    }

    private func clearActiveError() {
        switch mode {
        case .login:
            loginStore.clearError()
        case .register:
            registerStore.clearError()
        }
    }

    private func handleCancel() {
        NSApplication.shared.terminate(nil)
    }
}

private struct AuthCard<Content: View>: View {
    let title: String
    let titleIdentifier: String
    let content: Content

    init(
        title: String,
        titleIdentifier: String,
        @ViewBuilder content: () -> Content
    ) {
        self.title = title
        self.titleIdentifier = titleIdentifier
        self.content = content()
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 22) {
            Text(title)
                .font(.title2)
                .bold()
                .accessibilityIdentifier(titleIdentifier)

            content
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
    }
}

private struct LoginFormContent: View {
    private enum Field: Hashable {
        case account
        case password
    }

    @Bindable var store: LoginStore
    let onCancel: () -> Void
    let onShowRegister: () -> Void

    @FocusState private var focusedField: Field?

    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            VStack(alignment: .leading, spacing: 8) {
                Text("用户名")
                    .font(.callout)
                    .foregroundStyle(.secondary)

                TextField("输入用户名", text: $store.username)
                    .focused($focusedField, equals: .account)
                    .submitLabel(.next)
                    .onSubmit {
                        focusedField = .password
                    }
                    .disabled(store.isSubmitting)
                    .accessibilityLabel("用户名")
                    .accessibilityIdentifier("loginUsernameField")
                    .authInputChrome(isFocused: focusedField == .account)
            }

            VStack(alignment: .leading, spacing: 8) {
                Text("密码")
                    .font(.callout)
                    .foregroundStyle(.secondary)

                SecureField("输入密码", text: $store.password)
                    .focused($focusedField, equals: .password)
                    .submitLabel(.go)
                    .onSubmit(handleLogin)
                    .disabled(store.isSubmitting)
                    .accessibilityLabel("密码")
                    .accessibilityIdentifier("loginPasswordField")
                    .authInputChrome(isFocused: focusedField == .password)
            }

            HStack(spacing: 10) {
                Button("取消", role: .cancel, action: onCancel)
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

            HStack(spacing: 4) {
                Text("还没有账号？")
                    .foregroundStyle(.secondary)

                Button("去注册", action: onShowRegister)
                    .buttonStyle(.plain)
                    .foregroundStyle(Color.accentColor)
                    .accessibilityIdentifier("switchToRegisterButton")
            }
            .font(.footnote)
            .padding(.top, 4)
        }
        .defaultFocus($focusedField, .account)
    }

    private func handleLogin() {
        Task {
            await store.login()
        }
    }
}

private struct RegisterFormContent: View {
    private enum Field: Hashable {
        case username
        case nickname
        case password
    }

    @Bindable var store: RegisterStore
    let onCancel: () -> Void
    let onShowLogin: () -> Void

    @FocusState private var focusedField: Field?

    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            VStack(alignment: .leading, spacing: 8) {
                Text("用户名")
                    .font(.callout)
                    .foregroundStyle(.secondary)

                TextField("输入用户名", text: $store.username)
                    .focused($focusedField, equals: .username)
                    .submitLabel(.next)
                    .onSubmit {
                        focusedField = .nickname
                    }
                    .disabled(store.isSubmitting)
                    .accessibilityLabel("用户名")
                    .accessibilityIdentifier("registerUsernameField")
                    .authInputChrome(isFocused: focusedField == .username)
            }

            VStack(alignment: .leading, spacing: 8) {
                Text("昵称（可选）")
                    .font(.callout)
                    .foregroundStyle(.secondary)

                TextField("输入昵称", text: $store.nickname)
                    .focused($focusedField, equals: .nickname)
                    .submitLabel(.next)
                    .onSubmit {
                        focusedField = .password
                    }
                    .disabled(store.isSubmitting)
                    .accessibilityLabel("昵称")
                    .accessibilityIdentifier("registerNicknameField")
                    .authInputChrome(isFocused: focusedField == .nickname)
            }

            VStack(alignment: .leading, spacing: 8) {
                Text("密码")
                    .font(.callout)
                    .foregroundStyle(.secondary)

                SecureField("输入密码", text: $store.password)
                    .focused($focusedField, equals: .password)
                    .submitLabel(.go)
                    .onSubmit(handleRegister)
                    .disabled(store.isSubmitting)
                    .accessibilityLabel("密码")
                    .accessibilityIdentifier("registerPasswordField")
                    .authInputChrome(isFocused: focusedField == .password)
            }

            HStack(spacing: 10) {
                Button("取消", role: .cancel, action: onCancel)
                    .keyboardShortcut(.cancelAction)
                    .disabled(store.isSubmitting)

                Spacer(minLength: 16)

                Button("注册并登录", action: handleRegister)
                    .keyboardShortcut(.defaultAction)
                    .disabled(store.isSubmitting)
                    .accessibilityIdentifier("registerSubmitButton")

                if store.isSubmitting {
                    ProgressView()
                        .controlSize(.small)
                        .accessibilityIdentifier("registerProgressIndicator")
                }
            }

            HStack(spacing: 4) {
                Text("已有账号？")
                    .foregroundStyle(.secondary)

                Button("去登录", action: onShowLogin)
                    .buttonStyle(.plain)
                    .foregroundStyle(Color.accentColor)
                    .accessibilityIdentifier("switchToLoginButton")
            }
            .font(.footnote)
            .padding(.top, 4)
        }
        .defaultFocus($focusedField, .username)
    }

    private func handleRegister() {
        Task {
            await store.register()
        }
    }
}

private struct AuthInputChrome: ViewModifier {
    let isFocused: Bool

    func body(content: Content) -> some View {
        content
            .textFieldStyle(.plain)
            .padding(.horizontal, 12)
            .padding(.vertical, 10)
            .background(Color(nsColor: .textBackgroundColor), in: RoundedRectangle(cornerRadius: 12))
            .overlay {
                RoundedRectangle(cornerRadius: 12)
                    .strokeBorder(borderColor, lineWidth: isFocused ? 1.5 : 1)
            }
    }

    private var borderColor: Color {
        if isFocused {
            return .accentColor.opacity(0.55)
        }

        return Color(nsColor: .separatorColor).opacity(0.45)
    }
}

private extension View {
    func authInputChrome(isFocused: Bool) -> some View {
        modifier(AuthInputChrome(isFocused: isFocused))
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
