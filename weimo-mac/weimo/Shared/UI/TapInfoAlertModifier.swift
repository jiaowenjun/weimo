//
//  TapInfoAlertModifier.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import SwiftUI

private struct TapInfoAlertModifier<Actions: View>: ViewModifier {
    @Binding var message: String?
    let actions: () -> Actions

    private var isPresented: Binding<Bool> {
        Binding(
            get: { message != nil },
            set: { isPresented in
                if !isPresented {
                    message = nil
                }
            }
        )
    }

    func body(content: Content) -> some View {
        content.alert("点击信息", isPresented: isPresented) {
            actions()
        } message: {
            Text(message ?? "")
        }
    }
}

extension View {
    func tapInfoAlert(message: Binding<String?>) -> some View {
        modifier(TapInfoAlertModifier(message: message) { EmptyView() })
    }

    func tapInfoAlert<Actions: View>(
        message: Binding<String?>,
        @ViewBuilder actions: @escaping () -> Actions
    ) -> some View {
        modifier(TapInfoAlertModifier(message: message, actions: actions))
    }
}
