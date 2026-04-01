nonisolated enum Loadable<Value> {
    case idle
    case loading
    case loaded(Value)
    case failed(AppError)
}

extension Loadable: Equatable where Value: Equatable {}
extension Loadable: Sendable where Value: Sendable {}
