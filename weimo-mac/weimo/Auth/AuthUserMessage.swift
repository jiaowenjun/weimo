//
//  AuthUserMessage.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation

func authUserMessage(from error: Error, fallback: String = "操作失败，请稍后重试") -> String {
    if let httpError = error as? AuthHTTPError {
        if let response = try? JSONDecoder().decode(APIErrorResponse.self, from: httpError.data) {
            if let errorMessage = response.error?.trimmingCharacters(in: .whitespacesAndNewlines), !errorMessage.isEmpty {
                return errorMessage
            }

            if let message = response.message?.trimmingCharacters(in: .whitespacesAndNewlines), !message.isEmpty {
                return message
            }
        }

        switch httpError.statusCode {
        case 401:
            return "未授权，请重新登录"
        case 403:
            return "没有权限执行此操作"
        case 404:
            return "请求的资源不存在"
        case 409:
            return "与现有数据冲突"
        case 422:
            return "提交的数据无效"
        case 500...:
            return "服务器异常，请稍后重试"
        default:
            break
        }
    }

    if let urlError = error as? URLError {
        switch urlError.code {
        case .notConnectedToInternet, .networkConnectionLost, .cannotConnectToHost, .cannotFindHost, .dnsLookupFailed, .timedOut:
            return "网络不可用，请检查连接"
        default:
            break
        }
    }

    return fallback
}
