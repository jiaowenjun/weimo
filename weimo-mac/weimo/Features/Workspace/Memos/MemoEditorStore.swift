//
//  MemoEditorStore.swift
//  weimo
//

import Foundation
import Observation

@MainActor
@Observable
final class MemoEditorStore {
    let memoID: Int?
    var content = ""
    private(set) var selectedTags: [String]
    let createdAt = Date()

    private(set) var isSaving = false
    private(set) var saveError: AppError?

    @ObservationIgnored private let memoService: any MemoService
    @ObservationIgnored private let onUnauthorized: @MainActor @Sendable () async -> Void

    init(
        memoService: any MemoService,
        memoID: Int? = nil,
        initialContent: String = "",
        initialTags: [String] = [],
        onUnauthorized: @escaping @MainActor @Sendable () async -> Void = {}
    ) {
        self.memoService = memoService
        self.memoID = memoID
        self.content = initialContent
        self.selectedTags = Self.normalizedTags(initialTags)
        self.onUnauthorized = onUnauthorized
    }

    var isEditing: Bool {
        memoID != nil
    }

    var navigationTitle: String {
        if isEditing {
            "编辑笔记"
        } else {
            createdAt.formatted(MemoChineseDateFormat.timestamp)
        }
    }

    var canSave: Bool {
        !content.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty && !isSaving
    }

    func clearSaveError() {
        saveError = nil
    }

    func save() async -> Bool {
        guard !content.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { return false }
        guard !isSaving else { return false }

        isSaving = true
        saveError = nil
        defer { isSaving = false }

        let trimmed = content.trimmingCharacters(in: .whitespacesAndNewlines)

        do {
            if let memoID {
                let request = MemoUpdateRequestDTO(content: trimmed, tags: selectedTags)
                _ = try await memoService.update(id: memoID, request: request)
            } else {
                let request = MemoCreateRequestDTO(content: trimmed, tags: selectedTags)
                _ = try await memoService.create(request)
            }
            return true
        } catch {
            let appError = AppError(
                from: error,
                fallback: isEditing ? "保存修改失败" : "保存失败"
            )
            if appError == .unauthorized {
                await onUnauthorized()
            }
            saveError = appError
            return false
        }
    }

    private static func normalizedTags(_ tags: [String]) -> [String] {
        var normalizedTags: [String] = []

        for tag in tags {
            let trimmed = tag.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !trimmed.isEmpty, !normalizedTags.contains(trimmed) else {
                continue
            }

            normalizedTags.append(trimmed)
        }

        return normalizedTags
    }
}
