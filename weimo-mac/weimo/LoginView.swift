//
//  LoginView.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import AppKit
import SwiftUI

struct LoginView: View {
    let onLogin: () -> Void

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

                    Text("这是一个仅用于 UI 门闸的登录页，输入内容不会被校验或上传。")
                        .font(.body)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }

                VStack(spacing: 16) {
                    TextField("账号", text: $account)
                        .textFieldStyle(.roundedBorder)

                    SecureField("密码", text: $password)
                        .textFieldStyle(.roundedBorder)
                }

                HStack(spacing: 12) {
                    Button("取消", role: .cancel, action: handleCancel)
                        .keyboardShortcut(.cancelAction)

                    Spacer(minLength: 16)

                    Button("登录", action: handleLogin)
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
        onLogin()
    }

    private func handleCancel() {
        NSApplication.shared.terminate(nil)
    }
}

#Preview {
    LoginView(onLogin: {})
}
