import UIKit

/// What the game asks from the app (called by BeagleEngine): saved stars, language, privacy page.
/// Everything stays on this device.
enum Store {
    static var text: String {
        get { UserDefaults.standard.string(forKey: "save") ?? "" }
        set { UserDefaults.standard.set(newValue, forKey: "save") }
    }
    /// the language of the device, like "de-DE"
    static var locale: String { Locale.preferredLanguages.first ?? "en" }
    /// the language chosen in the game
    static var lang: String? { text.split(separator: "\n").first { $0.hasPrefix("lang=") }.map { String($0.dropFirst(5)) } }
    static var vietnamese: Bool { (lang ?? locale).hasPrefix("vi") }

    static func give(_ s: String, _ p: UnsafeMutablePointer<UInt8>, _ max: UInt32) -> UInt32 {
        let b = Array(s.utf8)
        guard b.count <= Int(max) else { return 0 }
        p.update(from: b, count: b.count)
        return UInt32(b.count)
    }
}

@_cdecl("cart_load") public func cartLoad(_ p: UnsafeMutablePointer<UInt8>, _ max: UInt32) -> UInt32 { Store.give(Store.text, p, max) }
@_cdecl("cart_save") public func cartSave(_ p: UnsafePointer<UInt8>, _ n: UInt32) {
    Store.text = String(decoding: UnsafeBufferPointer(start: p, count: Int(n)), as: UTF8.self)
}
@_cdecl("cart_vi") public func cartVi() -> Int32 { Store.vietnamese ? 1 : 0 }
@_cdecl("cart_locale") public func cartLocale(_ p: UnsafeMutablePointer<UInt8>, _ max: UInt32) -> UInt32 { Store.give(Store.locale, p, max) }
@_cdecl("cart_lang") public func cartLang(_ i: Int32) {}
@_cdecl("cart_ready") public func cartReady() {}
/// the button "Privacy"
@_cdecl("cart_quit") public func cartQuit() {
    DispatchQueue.main.async { GameController.current?.showPrivacy() }
}
