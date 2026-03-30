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
        MarkdownTextEditor(text: $store.content, bridge: bridge)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Color(nsColor: .textBackgroundColor))
            .navigationTitle(formattedCreatedAt)
            .toolbar {
                ToolbarItem(placement: .navigation) {
                    Button(action: onCancel) {
                        Label("取消", systemImage: "chevron.left")
                    }
                }
                ToolbarItem {
                    ControlGroup {
                        Button(action: toggleBold) {
                            Text(verbatim: "B")
                                .font(.body.weight(.bold))
                        }
                        .help("加粗")

                        Button(action: toggleItalic) {
                            Text(verbatim: "I")
                                .italic()
                        }
                        .help("斜体")
                    }
                }
                ToolbarItem(placement: .primaryAction) {
                    Button("保存", systemImage: "checkmark", action: saveMemo)
                        .labelStyle(.iconOnly)
                        .keyboardShortcut(.return, modifiers: [.command])
                        .disabled(!store.canSave)
                }
            }
            .alert("保存失败", isPresented: saveErrorPresented) {
                Button("好", role: .cancel) {}
            } message: {
                Text(store.saveError?.userMessage ?? "")
            }
    }

    private func saveMemo() {
        Task {
            let ok = await store.save()
            guard ok else { return }
            await onSaved()
        }
    }

    private func toggleBold() {
        bridge.toggleBold()
    }

    private func toggleItalic() {
        bridge.toggleItalic()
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
