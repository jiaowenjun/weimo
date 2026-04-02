import SwiftUI

struct WorkspaceSettingsView: View {
    @Environment(AppSessionStore.self) private var sessionStore
    @Environment(WorkspacePreferences.self) private var preferences
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        @Bindable var preferences = preferences

        NavigationStack {
            Form {
                Section("账户") {
                    LabeledContent("显示名称", value: sessionStore.currentUser?.displayName ?? "未登录")
                    LabeledContent("用户名", value: sessionStore.currentUser?.username ?? "未登录")
                }

                Section("外观") {
                    Picker("主题", selection: $preferences.theme) {
                        ForEach(ThemePreference.allCases) { theme in
                            Text(theme.title).tag(theme)
                        }
                    }

                    Text("主题会立即作用到整个窗口。")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }

                Section("工作台") {
                    Toggle("新建笔记默认带入当前选中标签", isOn: $preferences.composeWithSelectedTag)
                    Toggle("在侧栏显示统计面板", isOn: $preferences.showsStatsPanel)
                }

                Section("快捷键") {
                    LabeledContent("新建笔记", value: "Command-N")
                    LabeledContent("打开设置", value: "Command-,")
                    LabeledContent("表单提交", value: "Return")
                    LabeledContent("取消表单", value: "Esc")
                }

                Section("调试") {
                    Toggle("显示筛选调试信息", isOn: $preferences.showsDebugDetails)
                    VStack(alignment: .leading, spacing: 6) {
                        Text("调试信息会在工作台顶部显示当前 tag / date / search 查询状态。")
                        Text("适合排查筛选是否正确传给 `/memo/search`。")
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
        .frame(minWidth: 460, minHeight: 360)
    }
}
