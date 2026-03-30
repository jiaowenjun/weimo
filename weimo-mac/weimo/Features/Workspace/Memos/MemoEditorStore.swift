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
    let createdAt = Date()

    private(set) var isSaving = false
    private(set) var saveError: AppError?

    @ObservationIgnored private let memoService: any MemoService

    init(memoService: any MemoService) {
        self.memoService = memoService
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
        let request = MemoCreateRequestDTO(content: trimmed, tags: ["无"])

        do {
            _ = try await memoService.create(request)
            return true
        } catch {
            saveError = AppError(from: error, fallback: "保存失败")
            return false
        }
    }
}
