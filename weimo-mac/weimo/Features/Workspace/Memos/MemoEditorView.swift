//
//  MemoEditorView.swift
//  weimo
//

import AppKit
import SwiftUI

struct MemoEditorView: View {
    @Bindable var store: MemoEditorStore
    var onCancel: () -> Void
    var onSaved: () async -> Void

    @State private var bridge = MarkdownEditorBridge()

    private var formattedCreatedAt: String {
        store.createdAt.formatted(MemoChineseDateFormat.timestamp)
    }

    private var saveErrorPresented: Binding<Bool> {
        Binding(
            get: { store.saveError != nil },
            set: { newValue in
                if !newValue {
                    store.clearSaveError()
                }
            }
        )
    }

    var body: some View {
        VStack(spacing: 0) {
            editorToolbar
            Divider()
            MarkdownTextEditor(text: $store.content, bridge: bridge)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .background(Color(nsColor: .textBackgroundColor))
        .alert("保存失败", isPresented: saveErrorPresented) {
            Button("好", role: .cancel) {}
        } message: {
            Text(store.saveError?.userMessage ?? "")
        }
    }

    private var editorToolbar: some View {
        HStack(spacing: 12) {
            Button(action: onCancel) {
                Label("取消", systemImage: "chevron.left")
            }
            .buttonStyle(.borderless)

            Text(verbatim: formattedCreatedAt)
                .font(.subheadline)
                .foregroundStyle(.secondary)
                .lineLimit(1)

            Spacer(minLength: 8)

            HStack(spacing: 6) {
                Button(action: { bridge.toggleBold() }) {
                    Text(verbatim: "B")
                        .font(.body.weight(.bold))
                }
                .buttonStyle(.bordered)
                .help("加粗")

                Button(action: { bridge.toggleItalic() }) {
                    Text(verbatim: "I")
                        .italic()
                }
                .buttonStyle(.bordered)
                .help("斜体")
            }

            Spacer(minLength: 8)

            Button("保存") {
                Task {
                    let ok = await store.save()
                    guard ok else { return }
                    await onSaved()
                }
            }
            .keyboardShortcut(.return, modifiers: [.command])
            .disabled(!store.canSave)
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 12)
    }
}

#Preview {
    let composition = AppComposition.mock()
    MemoEditorView(
        store: MemoEditorStore(memoService: composition.memoService),
        onCancel: {},
        onSaved: {}
    )
    .frame(width: 640, height: 480)
}
