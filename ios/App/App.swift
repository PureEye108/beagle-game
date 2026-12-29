import UIKit
import WebKit

/// Shows the game from the app's own files (folder "game"). The app never uses the internet and collects nothing.
@main
final class AppDelegate: UIResponder, UIApplicationDelegate {
    func application(_ a: UIApplication, configurationForConnecting s: UISceneSession, options: UIScene.ConnectionOptions) -> UISceneConfiguration {
        let c = UISceneConfiguration(name: "Main", sessionRole: s.role)
        c.delegateClass = SceneDelegate.self
        return c
    }
}

final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options: UIScene.ConnectionOptions) {
        guard let s = scene as? UIWindowScene else { return }
        let w = UIWindow(windowScene: s)
        w.rootViewController = GameController()
        w.makeKeyAndVisible()
        window = w
    }
    // the screen stays on while the game is in front
    func sceneDidBecomeActive(_ scene: UIScene) { UIApplication.shared.isIdleTimerDisabled = true }
    func sceneWillResignActive(_ scene: UIScene) { UIApplication.shared.isIdleTimerDisabled = false }
}

final class GameController: UIViewController, WKScriptMessageHandler, WKNavigationDelegate {
    static let plum = UIColor(red: 75 / 255, green: 63 / 255, blue: 99 / 255, alpha: 1)
    private let files = GameFiles()
    private var web: WKWebView!

    override var prefersStatusBarHidden: Bool { true }
    override var prefersHomeIndicatorAutoHidden: Bool { true }
    // a finger near the edge plays, it does not leave the game at the first try
    override var preferredScreenEdgesDeferringSystemGestures: UIRectEdge { .all }
    override var supportedInterfaceOrientations: UIInterfaceOrientationMask { UIDevice.current.userInterfaceIdiom == .pad ? .all : .allButUpsideDown }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = Self.plum
        let c = WKWebViewConfiguration()
        c.setURLSchemeHandler(files, forURLScheme: GameFiles.scheme)
        c.mediaTypesRequiringUserActionForPlayback = []
        c.allowsInlineMediaPlayback = true
        c.userContentController.add(self, name: "store")
        c.userContentController.addUserScript(WKUserScript(source: savedScript(), injectionTime: .atDocumentStart, forMainFrameOnly: true))
        web = WKWebView(frame: view.bounds, configuration: c)
        web.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        web.isOpaque = false
        web.backgroundColor = Self.plum
        web.scrollView.backgroundColor = Self.plum
        web.scrollView.isScrollEnabled = false
        web.scrollView.bounces = false
        web.scrollView.contentInsetAdjustmentBehavior = .never
        web.allowsLinkPreview = false
        web.navigationDelegate = self
        view.addSubview(web)
        web.load(URLRequest(url: GameFiles.home))
    }

    // MARK: progress (stars, chosen language, sound), kept only on this device

    private func savedScript() -> String {
        let all = UserDefaults.standard.dictionary(forKey: "save") as? [String: String] ?? [:]
        let data = (try? JSONSerialization.data(withJSONObject: all)) ?? Data("{}".utf8)
        return "window.saved = \(String(decoding: data, as: UTF8.self));"
    }
    func userContentController(_ u: WKUserContentController, didReceive m: WKScriptMessage) {
        guard let b = m.body as? [String: String] else { return }
        if let k = b["key"], let v = b["value"] {
            var all = UserDefaults.standard.dictionary(forKey: "save") as? [String: String] ?? [:]
            all[k] = v
            UserDefaults.standard.set(all, forKey: "save")
        } else if let t = b["log"] {
            NSLog("GAME %@", t)
        }
    }

    // MARK: only the app's own pages open

    func webView(_ w: WKWebView, decidePolicyFor a: WKNavigationAction, decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        decisionHandler(a.request.url?.scheme == GameFiles.scheme ? .allow : .cancel)
    }
    // if the system stopped the page to get memory, start it again with the saved progress
    func webViewWebContentProcessDidTerminate(_ w: WKWebView) {
        let c = w.configuration.userContentController
        c.removeAllUserScripts()
        c.addUserScript(WKUserScript(source: savedScript(), injectionTime: .atDocumentStart, forMainFrameOnly: true))
        w.load(URLRequest(url: GameFiles.home))
    }
}

/// Gives the files of the folder "game" to the page.
final class GameFiles: NSObject, WKURLSchemeHandler {
    static let scheme = "beagle"
    static let home = URL(string: "beagle://game/index.html")!
    private let root = Bundle.main.resourceURL!.appendingPathComponent("game", isDirectory: true).standardizedFileURL
    private let types = ["html": "text/html; charset=utf-8", "js": "text/javascript; charset=utf-8", "css": "text/css; charset=utf-8", "wasm": "application/wasm", "woff2": "font/woff2", "png": "image/png"]

    func webView(_ w: WKWebView, start t: WKURLSchemeTask) {
        guard let u = t.request.url else { return }
        let f = root.appendingPathComponent(u.path).standardizedFileURL
        guard f.path.hasPrefix(root.path + "/"), let d = try? Data(contentsOf: f) else {
            t.didFailWithError(URLError(.fileDoesNotExist))
            return
        }
        let head = ["Content-Type": types[f.pathExtension] ?? "application/octet-stream", "Content-Length": "\(d.count)", "Cache-Control": "no-store"]
        t.didReceive(HTTPURLResponse(url: u, statusCode: 200, httpVersion: "HTTP/1.1", headerFields: head)!)
        t.didReceive(d)
        t.didFinish()
    }
    func webView(_ w: WKWebView, stop t: WKURLSchemeTask) {}
}
