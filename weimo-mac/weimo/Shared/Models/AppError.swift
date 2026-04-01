import Foundation

nonisolated enum AppError: Error, Equatable, Sendable {
    case unauthorized
    case forbidden
    case notFound
    case conflict
    case validationFailed(message: String)
    case serverError
    case networkUnavailable
    case apiMessage(String)
    case unknown(String)

    var userMessage: String {
        switch self {
        case .unauthorized: "未授权，请重新登录"
        case .forbidden: "没有权限执行此操作"
        case .notFound: "请求的资源不存在"
        case .conflict: "与现有数据冲突"
        case .validationFailed(let message): message
        case .serverError: "服务器异常，请稍后重试"
        case .networkUnavailable: "网络不可用，请检查连接"
        case .apiMessage(let message): message
        case .unknown(let message): message
        }
    }

    init(from error: Error, fallback: String = "操作失败，请稍后重试") {
        if let appError = error as? AppError {
            self = appError
            return
        }

        if let httpError = error as? AuthHTTPError {
            if let message = Self.extractAPIMessage(from: httpError.data) {
                self = .apiMessage(message)
                return
            }

            switch httpError.statusCode {
            case 401: self = .unauthorized
            case 403: self = .forbidden
            case 404: self = .notFound
            case 409: self = .conflict
            case 422: self = .validationFailed(message: "提交的数据无效")
            case 500...: self = .serverError
            default: self = .unknown(fallback)
            }
            return
        }

        if let urlError = error as? URLError {
            switch urlError.code {
            case .notConnectedToInternet, .networkConnectionLost, .cannotConnectToHost,
                 .cannotFindHost, .dnsLookupFailed, .timedOut:
                self = .networkUnavailable
                return
            default:
                break
            }
        }

        self = .unknown(fallback)
    }

    private static func extractAPIMessage(from data: Data) -> String? {
        guard let response = try? JSONDecoder().decode(APIErrorResponse.self, from: data) else {
            return nil
        }

        if let message = normalizedMessage(response.error) {
            return message
        }

        return normalizedMessage(response.message)
    }

    private static func normalizedMessage(_ candidate: String?) -> String? {
        guard let candidate else {
            return nil
        }

        let trimmed = candidate.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? nil : trimmed
    }
}
