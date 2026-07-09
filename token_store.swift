import Foundation

struct TokenStore {
    static func save(token: String) {
        UserDefaults.standard.set(token, forKey: "auth_token")
    }

    static func load() -> String? {
        UserDefaults.standard.string(forKey: "auth_token")
    }
}
