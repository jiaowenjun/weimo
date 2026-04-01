import SwiftUI

struct WorkspaceSettingsView: View {
    @Environment(AppSessionStore.self) private var sessionStore
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            Form {
                Section("账户") {
                    LabeledContent("显示名称", value: sessionStore.currentUser?.displayName ?? "未登录")
                    LabeledContent("用户名", value: sessionStore.currentUser?.username ?? "未登录")
                }

                Section("工作台") {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("当前桌面端已经固定为恢复会话、登录、工作台三态。")
                        Text("后续主题、快捷键和实验开关会继续收口到这里。")
                            .foregroundStyle(.secondary)
                    }
                }

                Section("当前状态") {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("设置页已从占位提示升级为独立入口。")
                        Text("本轮先解决入口与信息架构，后续再逐项接入真实设置能力。")
                            .foregroundStyle(.secondary)
                    }
                }
            }
            .formStyle(.grouped)
            .navigationTitle("设置")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("完成") {
                        dismiss()
                    }
                }
            }
        }
        .frame(minWidth: 420, minHeight: 320)
    }
}
