import Foundation
import CoreLocation

/// 收藏地点模型
struct FavoritePlace: Identifiable, Codable, Equatable {
    var id: UUID = UUID()
    var name: String
    var subtitle: String = ""
    var latitude: Double
    var longitude: Double
    var createdAt: Date = Date()

    var coordinate: CLLocationCoordinate2D {
        CLLocationCoordinate2D(latitude: latitude, longitude: longitude)
    }
}

/// 收藏地点持久化管理器
@MainActor
final class FavoriteStore: ObservableObject {
    static let shared = FavoriteStore()

    @Published private(set) var places: [FavoritePlace] = []

    private let storageKey = "vloc.favorite_places.v1"

    init() {
        load()
    }

    func add(name: String, subtitle: String = "", coordinate: CLLocationCoordinate2D) {
        let trimmed = name.trimmingCharacters(in: .whitespacesAndNewlines)
        let finalName = trimmed.isEmpty ? "未命名地点" : trimmed
        let item = FavoritePlace(
            name: finalName,
            subtitle: subtitle,
            latitude: coordinate.latitude,
            longitude: coordinate.longitude
        )
        places.insert(item, at: 0)
        save()
    }

    func rename(id: UUID, to newName: String) {
        let trimmed = newName.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, let idx = places.firstIndex(where: { $0.id == id }) else { return }
        places[idx].name = trimmed
        save()
    }

    func remove(at offsets: IndexSet) {
        places.remove(atOffsets: offsets)
        save()
    }

    func remove(id: UUID) {
        places.removeAll { $0.id == id }
        save()
    }

    /// 查找距离当前坐标约 15 米以内的收藏点
    func match(coordinate: CLLocationCoordinate2D) -> FavoritePlace? {
        places.first {
            abs($0.latitude - coordinate.latitude) < 0.00015 &&
            abs($0.longitude - coordinate.longitude) < 0.00015
        }
    }

    private func load() {
        guard let data = UserDefaults.standard.data(forKey: storageKey),
              let decoded = try? JSONDecoder().decode([FavoritePlace].self, from: data)
        else { return }
        places = decoded
    }

    private func save() {
        guard let data = try? JSONEncoder().encode(places) else { return }
        UserDefaults.standard.set(data, forKey: storageKey)
    }
}
