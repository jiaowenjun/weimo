//
//  LoginView.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import SwiftUI

struct LoginView: View {
    let sessionStore: SessionStore

    @State private var account = ""
    @State private var password = ""

    var body: some View {
        ZStack {
            WindowBackgroundView()
                .ignoresSafeArea()

            VStack(alignment: .leading, spacing: 28) {
                VStack(alignment: .leading, spacing: 10) {
                    Text("欢迎来到 weimo")
                        .font(.largeTitle.weight(.semibold))

                    Text("使用已有账号连接 Weimo 服务并继续进入笔记工作台。")
                        .font(.body)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }

                VStack(spacing: 16) {
                    TextField("用户名", text: $account)
                        .textFieldStyle(.roundedBorder)

                    SecureField("密码", text: $password)
                        .textFieldStyle(.roundedBorder)
                }

                if let loginError = sessionStore.loginError {
                    Text(loginError)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.horizontal, 16)
                        .padding(.vertical, 12)
                        .background(.red.opacity(0.1), in: RoundedRectangle(cornerRadius: 18, style: .continuous))
                        .overlay {
                            RoundedRectangle(cornerRadius: 18, style: .continuous)
                                .strokeBorder(.red.opacity(0.2))
                        }
                        .foregroundStyle(.red)
                        .font(.body)
                }

                HStack(spacing: 12) {
                    Button("取消", role: .cancel, action: handleCancel)
                        .keyboardShortcut(.cancelAction)

                    Spacer(minLength: 16)

                    Button(action: handleLogin) {
                        HStack(spacing: 8) {
                            if sessionStore.isLoggingIn {
                                ProgressView()
                                    .controlSize(.small)
                            }

                            Text(sessionStore.isLoggingIn ? "登录中…" : "登录")
                        }
                        .frame(minWidth: 92)
                    }
                    .disabled(sessionStore.isLoggingIn)
                        .keyboardShortcut(.defaultAction)
                }
            }
            .padding(36)
            .frame(width: 420)
            .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 28, style: .continuous))
            .overlay {
                RoundedRectangle(cornerRadius: 28, style: .continuous)
                    .strokeBorder(.white.opacity(0.22))
            }
            .shadow(color: .black.opacity(0.12), radius: 24, y: 14)
            .padding(40)
        }
        .frame(minWidth: 820, minHeight: 560)
    }

    private func handleLogin() {
        Task {
            await sessionStore.login(username: account, password: password)
        }
    }

    private func handleCancel() {
        NSApplication.shared.terminate(nil)
    }
}

#Preview {
    LoginView(sessionStore: SessionStore())
}
