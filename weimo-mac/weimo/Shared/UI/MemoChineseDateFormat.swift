import Foundation

/// 与笔记卡片一致的中文日期时间展示（年、月宽格式、日、时、分）。
enum MemoChineseDateFormat {
    static let timestamp: Date.FormatStyle = Date.FormatStyle()
        .year()
        .month(.wide)
        .day()
        .hour()
        .minute()
        .locale(Locale(identifier: "zh_Hans_CN"))
}
