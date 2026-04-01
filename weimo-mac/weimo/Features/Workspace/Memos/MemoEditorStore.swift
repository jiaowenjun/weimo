//
//  MemoEditorStore.swift
//  weimo
//

import Foundation
import Observation

@MainActor
@Observable
final class MemoEditorStore {
    var content = ""
    private(set) var selectedTags: [String]
    let createdAt = Date()

    private(set) var isSaving = false
    private(set) var saveError: AppError?

    @ObservationIgnored private let memoService: any MemoService

    init(memoService: any MemoService, initialTags: [String] = []) {
        self.memoService = memoService
        self.selectedTags = Self.normalizedTags(initialTags)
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
        let request = MemoCreateRequestDTO(content: trimmed, tags: selectedTags)

        do {
            _ = try await memoService.create(request)
            return true
        } catch {
            saveError = AppError(from: error, fallback: "保存失败")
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
