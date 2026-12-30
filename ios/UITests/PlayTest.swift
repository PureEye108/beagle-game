import XCTest

/// Real touches in the simulator: language, play, turn, leave and come back, privacy page. Pictures go to /tmp/play of the Mac.
final class PlayTest: XCTestCase {
    let app = XCUIApplication()
    let pad = UIDevice.current.userInterfaceIdiom == .pad
    var n = 0
    func shot(_ name: String) {
        n += 1
        let f = URL(fileURLWithPath: String(format: "/tmp/play/%@-%02d-%@.png", pad ? "iPad" : "iPhone", n, name))
        try? XCUIScreen.main.screenshot().pngRepresentation.write(to: f)
    }
    func at(_ x: Double, _ y: Double) -> XCUICoordinate { app.coordinate(withNormalizedOffset: CGVector(dx: x, dy: y)) }
    func start() {
        app.launch()
        XCTAssertTrue(app.descendants(matching: .any)["ready"].waitForExistence(timeout: 180), "the game does not start")
        sleep(4)
    }
    func testPlay() {
        start(); shot("home")
        at(pad ? 0.6 : 0.636, 0.936).tap(); sleep(4); shot("languages")
        at(pad ? 0.7 : 0.74, 0.388).tap(); sleep(4)                     // iPhone: Tiếng Việt, iPad: Français
        app.terminate(); start(); shot("language-stays")
        at(pad ? 0.3 : 0.257, 0.46).tap(); sleep(4); shot("list")       // Winnie
        at(pad ? 0.2 : 0.14, 0.22).tap(); sleep(5); shot("level")       // level 1
        at(0.5, 0.855).press(forDuration: 0.1, thenDragTo: at(0.75, 0.855), withVelocity: .fast, thenHoldForDuration: 2.5); shot("walked")
        XCUIDevice.shared.orientation = .landscapeLeft; sleep(4); shot("sideways")
        XCUIDevice.shared.press(.home); sleep(3)
        app.activate(); sleep(4); shot("back-again")
        XCUIDevice.shared.orientation = .portrait; sleep(4); shot("upright")
        app.terminate(); start()
        at(pad ? 0.2 : 0.136, 0.936).tap(); sleep(4); shot("privacy")
        XCTAssertEqual(app.state, .runningForeground)
    }
}
