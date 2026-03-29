//
//  SidebarFilterRow.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import SwiftUI

struct SidebarFilterRow: View {
    let title: String
    let isSelected: Bool

    var body: some View {
        HStack(spacing: 0) {
            Text(title)
                .font(.body.weight(isSelected ? .semibold : .regular))
                .foregroundStyle(.primary)

            Spacer(minLength: 0)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, 12)
        .padding(.vertical, 8)
        .background {
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .fill(isSelected ? Color.accentColor.opacity(0.18) : .clear)
        }
        .contentShape(Rectangle())
    }
}
