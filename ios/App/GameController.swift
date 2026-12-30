import AVFoundation
import BeagleEngine
import MetalKit

/// The screen of the game: runs it 60 times a second and tells it about the fingers.
final class GameController: UIViewController, MTKViewDelegate {
    static let plum = UIColor(red: 75 / 255, green: 63 / 255, blue: 99 / 255, alpha: 1)
    static weak var current: GameController?
    private let screen = GameView(frame: .zero, device: MTLCreateSystemDefaultDevice())
    private let wait = UIActivityIndicatorView(style: .large)
    private var started = false
    private var resting = false

    override var prefersStatusBarHidden: Bool { true }
    override var prefersHomeIndicatorAutoHidden: Bool { true }
    // a finger near the edge plays, it does not leave the game at the first try
    override var preferredScreenEdgesDeferringSystemGestures: UIRectEdge { .all }
    override var supportedInterfaceOrientations: UIInterfaceOrientationMask { UIDevice.current.userInterfaceIdiom == .pad ? .all : .allButUpsideDown }

    override func viewDidLoad() {
        super.viewDidLoad()
        Self.current = self
        view.backgroundColor = Self.plum
        screen.delegate = self
        screen.colorPixelFormat = .bgra8Unorm
        screen.depthStencilPixelFormat = .invalid
        screen.sampleCount = 4
        screen.preferredFramesPerSecond = 60
        screen.isPaused = true
        screen.isMultipleTouchEnabled = true
        screen.isAccessibilityElement = true
        screen.accessibilityLabel = "The Beagle Game"
        screen.accessibilityTraits = .allowsDirectInteraction
        screen.alpha = 0
        view.addSubview(screen)
        wait.color = UIColor(red: 1, green: 210 / 255, blue: 63 / 255, alpha: 1)
        view.addSubview(wait)
        NotificationCenter.default.addObserver(self, selector: #selector(interrupted), name: AVAudioSession.interruptionNotification, object: nil)
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        // upright: between the camera and the home line; sideways the game keeps to the middle by itself
        let b = view.bounds, i = view.safeAreaInsets
        screen.frame = b.height > b.width ? b.inset(by: UIEdgeInsets(top: i.top, left: 0, bottom: i.bottom, right: 0)) : b
        wait.center = CGPoint(x: b.midX, y: b.midY)
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        guard !started else { return }
        started = true
        wait.startAnimating()
        // the music is made while the wheel turns
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.15) { [self] in
            let s = screen.drawableSize
            quad_prepare(Unmanaged.passUnretained(screen).toOpaque(), Int32(s.width), Int32(s.height), Float(screen.contentScaleFactor))
            beagle_main()
            screen.ready = true
            if resting { snd_pause(true) }
            screen.isPaused = resting
        }
    }

    // MARK: drawing

    func mtkView(_ v: MTKView, drawableSizeWillChange size: CGSize) {}
    func draw(in v: MTKView) {
        guard screen.ready, v.drawableSize.width >= 1, v.drawableSize.height >= 1, let d = v.currentDrawable, v.currentRenderPassDescriptor != nil else { return }
        screen.deliver()
        quad_frame(Int32(d.texture.width), Int32(d.texture.height))
        if v.alpha == 0 {
            wait.stopAnimating()
            v.accessibilityIdentifier = "ready"
            UIView.animate(withDuration: 0.4) { v.alpha = 1 }
            NSLog("GAME READY %@ %dx%d saved %@", Store.locale, d.texture.width, d.texture.height, Store.lang ?? "-")
        }
    }

    // MARK: background, phone calls, privacy page

    func rest(_ on: Bool) {
        resting = on
        guard screen.ready else { return }
        screen.letGo()
        quad_pause(on)
        if !on { try? AVAudioSession.sharedInstance().setActive(true) }
        snd_pause(on)
        screen.isPaused = on
    }
    @objc private func interrupted(_ n: Notification) {
        guard let t = n.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt, t == AVAudioSession.InterruptionType.ended.rawValue else { return }
        DispatchQueue.main.async { [self] in
            guard screen.ready, !resting else { return }
            try? AVAudioSession.sharedInstance().setActive(true)
            snd_pause(false)
        }
    }
    func showPrivacy() {
        guard presentedViewController == nil else { return }
        NSLog("GAME PRIVACY")
        let n = UINavigationController(rootViewController: PrivacyController())
        n.modalPresentationStyle = .formSheet
        present(n, animated: true)
    }
}

/// The Metal view, with the fingers.
final class GameView: MTKView {
    var ready = false
    private struct Event { var phase: Int32, id: UInt64, at: CGPoint }
    private var events: [Event] = []
    private var ids: [ObjectIdentifier: UInt64] = [:]
    private var last: UInt64 = 0

    private func add(_ phase: Int32, _ touches: Set<UITouch>) {
        for t in touches {
            let o = ObjectIdentifier(t)
            if phase == 0 {
                last += 1
                ids[o] = last
            }
            guard let id = ids[o] else { continue }
            if phase >= 2 { ids[o] = nil }
            let p = t.location(in: self), s = contentScaleFactor
            events.append(Event(phase: phase, id: id, at: CGPoint(x: p.x * s, y: p.y * s)))
        }
    }
    override func touchesBegan(_ t: Set<UITouch>, with e: UIEvent?) { add(0, t) }
    override func touchesMoved(_ t: Set<UITouch>, with e: UIEvent?) { add(1, t) }
    override func touchesEnded(_ t: Set<UITouch>, with e: UIEvent?) { add(2, t) }
    override func touchesCancelled(_ t: Set<UITouch>, with e: UIEvent?) { add(3, t) }

    /// Before each picture. A very quick tap is spread over two pictures, so the game always sees it.
    func deliver() {
        var down = Set<UInt64>(), later: [Event] = []
        for e in events {
            if e.phase == 0 { down.insert(e.id) }
            if e.phase >= 2, down.contains(e.id) {
                later.append(e)
            } else {
                quad_touch(e.phase, e.id, Float(e.at.x), Float(e.at.y))
            }
        }
        events = later
    }
    /// All fingers are gone (the app leaves the front).
    func letGo() {
        for e in events where e.phase >= 2 { quad_touch(e.phase, e.id, Float(e.at.x), Float(e.at.y)) }
        for id in ids.values { quad_touch(3, id, 0, 0) }
        events = []
        ids = [:]
    }
}
